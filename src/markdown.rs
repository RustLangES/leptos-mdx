use std::error::Error;

use femark::{process_markdown_to_html, HTMLOutput};

/// HTML elements that never have a closing tag.
const VOID_TAGS: &[&str] = &["br", "hr", "img", "input", "source", "wbr"];

/// parse a markdown source into its optional frontmatter and the HTML string.
pub fn parse(source: &str) -> Result<(Option<frontmatter::Yaml>, String), Box<dyn Error>> {
    let (fm, content) = extract_frontmatter(source)?;
    let html = md_to_html(content);
    Ok((fm, html))
}

fn extract_frontmatter(input: &str) -> Result<(Option<frontmatter::Yaml>, &str), Box<dyn Error>> {
    let (fm, content) = frontmatter::parse_and_find_content(input)?;
    Ok((fm, content))
}

fn md_to_html(s: &str) -> String {
    let Ok(HTMLOutput { content, .. }) = process_markdown_to_html(s) else {
        panic!("Error parsing markdown");
    };
    escape_unclosed_tags(&content)
}

// shows as text the tags that are never closed, like the <U> of VecDeque<U> or idk Vec<T>
fn escape_unclosed_tags(html: &str) -> String {
    let mut parts = html.split('<');
    let mut output = parts.next().unwrap_or_default().to_string();

    for part in parts {
        let tag = part.split('>').next().unwrap_or_default();
        let name = tag.split_whitespace().next().unwrap_or_default();
        let has_no_closing_tag = name.starts_with(|c: char| c.is_ascii_alphabetic())
            && !tag.ends_with('/')
            && !VOID_TAGS.contains(&name)
            && !html.contains(&format!("</{name}>"));

        output.push_str(if has_no_closing_tag { "&lt;" } else { "<" });
        output.push_str(part);
    }
    output
}
