use shiki::{Highlighter, HighlighterBuilder, HighlighterEngine, HtmlOptions, Result};

pub fn highlighter() -> HighlighterBuilder {
    Highlighter::builder().bundle(&shiki_langs::all())
}

pub fn highlight(engine: &HighlighterEngine, code: &str, language: &str) -> Result<String> {
    let mut options = HtmlOptions::clean();
    options.include_line_wrapper = false;
    options
        .pre_attributes
        .insert("data-lang".to_string(), language.to_string());

    engine
        .highlighter()
        .code_to_html_with_options(code, language, &options)
}
