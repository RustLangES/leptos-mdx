use leptos::attr::any_attribute::IntoAnyAttribute;
use leptos::attr::custom::custom_attribute;
use leptos::tachys::html::InertElement;
use leptos::{component, prelude::*, IntoView};
use regex::Regex;
use shiki::HighlighterEngine;
use std::collections::HashMap;
use std::sync::LazyLock;
use tl::{HTMLTag, Node};

use crate::highlight::highlight;
use crate::markdown::parse;

static NEW_LINE_BETWEEN_TEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(.+)\n(.+)").unwrap());

#[component]
/// Renders a markdown source into a Leptos component.
/// Custom components can be used in the markdown source.
pub fn Mdx(source: String, components: Components) -> impl IntoView {
    let (_fm, html) = parse(&source).expect("invalid mdx");
    // TODO: we could expose frontmatter in the context so components can use its value

    let dom = tl::parse(&html, tl::ParserOptions::default()).expect("invalid html");

    let mut root_views = vec![];
    for node_handle in dom.children() {
        let node = node_handle.get(dom.parser()).expect("not a node");
        root_views.push(process_element(node, dom.parser(), &components, true));
    }

    AnyView::from(Fragment::new(root_views))
}

/// Props passed to a custom component.
pub struct MdxComponentProps {
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attributes: HashMap<String, Option<String>>,
    pub children: Children,
}

/// A collection of custom components.
pub struct Components {
    components: HashMap<String, Box<dyn Fn(MdxComponentProps) -> AnyView>>,
    highlighter: Option<&'static HighlighterEngine>,
}

impl Components {
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
            highlighter: None,
        }
    }

    pub fn set_highlighter(&mut self, highlighter: &'static HighlighterEngine) {
        self.highlighter = Some(highlighter);
    }

    /// Register a new custom component that won't receive any props.
    pub fn add<F, IV>(&mut self, name: String, component: F)
    where
        F: Fn() -> IV + 'static,
        IV: IntoView + 'static,
    {
        self.components
            .insert(name, Box::new(move |_| component().into_any()));
    }

    /// Register a new custom component that will receive props. The standardized
    /// MdxComponentsProps are converted to the props type of the component using the provided
    /// adapter.
    pub fn add_props<F, IV, Props, PropsFn>(
        &mut self,
        name: String,
        component: F,
        props_adapter: PropsFn,
    ) where
        F: Fn(Props) -> IV + 'static,
        IV: IntoView + 'static,
        PropsFn: Fn(MdxComponentProps) -> Props + 'static,
    {
        self.components.insert(
            name,
            Box::new(move |props| component(props_adapter(props)).into_any()),
        );
    }

    fn get(&self, name: &str) -> Option<&Box<dyn Fn(MdxComponentProps) -> AnyView>> {
        self.components.get(name)
    }

    fn highlight(&self, tag: &HTMLTag, parser: &tl::Parser) -> Option<String> {
        let highlighter = self.highlighter?;
        let language = tag.attributes().get("data-lang")??.as_utf8_str();
        if language.is_empty() {
            return None;
        }

        let code = unescape(&tag.inner_text(parser));
        match highlight(highlighter, code.trim_end(), &language) {
            Ok(html) => Some(html),
            Err(error) => {
                eprintln!("can't highlight a `{language}` code block: {error}");
                None
            }
        }
    }
}

pub fn process_element(
    el: &Node,
    parser: &tl::Parser,
    components: &Components,
    parse_new_lines: bool,
) -> AnyView {
    match el {
        Node::Comment(_comment) => return ().into_any(),
        Node::Raw(raw) => {
            let mut text = raw.as_utf8_str().to_string();

            if parse_new_lines {
                text = NEW_LINE_BETWEEN_TEXT
                    .replace_all(&text, "$1 <br /> $2")
                    .to_string();
            }

            InertElement::new(text).into_any()
        }
        Node::Tag(tag) => {
            let name = tag.name().as_utf8_str();

            if name == "pre" {
                if let Some(html) = components.highlight(tag, parser) {
                    return InertElement::new(html).into_any();
                }
            }

            // we keep the line breaks into code and pre blocks
            let parse_new_lines = parse_new_lines && name != "code" && name != "pre";

            let mut child_views = vec![];
            for node_handle in tag.children().top().iter() {
                let node = node_handle.get(parser).expect("not a node");
                child_views.push(process_element(node, parser, components, parse_new_lines));
            }
            // Custom elements
            if let Some(component) = components.get(&name) {
                let attributes = tag.attributes();

                let classes = attributes.class_iter().map_or(Vec::new(), |class_list| {
                    class_list.map(|c| c.to_string()).collect()
                });

                let attributes_map = attributes
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.map(|v| v.to_string())))
                    .collect();

                return component(MdxComponentProps {
                    id: attributes.id().map(|id| id.as_utf8_str().to_string()),
                    classes,
                    attributes: attributes_map,
                    children: Box::new(move || AnyView::from(Fragment::new(child_views))),
                });
            }

            if child_views.is_empty() {
                return InertElement::new(tag.raw().as_utf8_str().to_string()).into_any();
            }

            html_element(tag, child_views)
        }
    }
}

/// revert escaping of pulldown-cmark because when we use this with Leptos
/// Leptos try escape again the content
fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn html_element(element: &HTMLTag, children: Vec<AnyView>) -> AnyView {
    let mut attrs = Vec::new();
    for (key, value) in element.attributes().iter() {
        let key = key.to_string();
        // leptos escapes the values when rendering, so they are unescaped first
        match value {
            Some(value) => attrs.push(custom_attribute(key, unescape(&value)).into_any_attr()),
            Option::None => attrs.push(custom_attribute(key, true).into_any_attr()),
        }
    }

    let tag_name = element.name().as_utf8_str().to_string();
    let fragment = AnyView::from(Fragment::new(children));

    leptos::html::custom(tag_name)
        .add_any_attr(attrs)
        .child(fragment)
        .into_any()
}
