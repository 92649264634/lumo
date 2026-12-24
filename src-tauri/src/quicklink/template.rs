use crate::quicklink::model::QuicklinkKind;

pub const QUERY_PLACEHOLDER: &str = "{query}";
pub const CLIPBOARD_PLACEHOLDER: &str = "{clipboard}";

pub fn validate_template(template: &str, kind: QuicklinkKind) -> Result<(), String> {
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            return Err("模板中存在未闭合的占位符 {".into());
        };
        let placeholder = format!("{{{}}}", &after[..close]);
        if placeholder != QUERY_PLACEHOLDER && placeholder != CLIPBOARD_PLACEHOLDER {
            return Err(format!(
                "不支持的占位符：{placeholder}（可用 {QUERY_PLACEHOLDER}、{CLIPBOARD_PLACEHOLDER}）"
            ));
        }
        rest = &after[close + 1..];
    }
    if kind == QuicklinkKind::Search && !template.contains(QUERY_PLACEHOLDER) {
        return Err(format!("搜索类型的目标必须包含 {QUERY_PLACEHOLDER} 占位符"));
    }
    Ok(())
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for &byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push_str(&format!("{byte:02X}"));
        }
    }
    out
}

pub fn render_url_template_with(template: &str, query: &str, clipboard: Option<&str>) -> String {
    let rendered = template.replace(QUERY_PLACEHOLDER, &percent_encode(query));
    match clipboard {
        Some(text) => rendered.replace(CLIPBOARD_PLACEHOLDER, &percent_encode(text)),
        None => rendered.replace(CLIPBOARD_PLACEHOLDER, ""),
    }
}

pub fn render_url_template(template: &str, query: &str) -> String {
    render_url_template_with(template, query, None)
}

pub fn shell_quote(arg: &str, windows: bool) -> String {
    if windows {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

pub fn render_command_template_with(
    template: &str,
    query: &str,
    clipboard: Option<&str>,
    windows: bool,
) -> String {
    let rendered = template.replace(QUERY_PLACEHOLDER, &shell_quote(query, windows));
    let empty_quote = if windows { "\"\"" } else { "''" };
    match clipboard {
        Some(text) => rendered.replace(CLIPBOARD_PLACEHOLDER, &shell_quote(text, windows)),
        None => rendered.replace(CLIPBOARD_PLACEHOLDER, empty_quote),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_search_requires_query_placeholder() {
        assert!(validate_template("https://example.com/?q={query}", QuicklinkKind::Search).is_ok());
        assert!(validate_template("https://example.com/", QuicklinkKind::Search).is_err());
    }

    #[test]
    fn validates_placeholders_and_braces() {
        assert!(validate_template(
            "https://example.com/{query}/{clipboard}",
            QuicklinkKind::Search
        )
        .is_ok());
        assert!(validate_template("echo {unknown}", QuicklinkKind::Command).is_err());
        assert!(validate_template("echo {query", QuicklinkKind::Command).is_err());
    }

    #[test]
    fn percent_encodes_reserved_and_unicode() {
        assert_eq!(percent_encode("rust lang"), "rust%20lang");
        assert_eq!(percent_encode("a/b?c=d&e"), "a%2Fb%3Fc%3Dd%26e");
        assert_eq!(percent_encode("中文"), "%E4%B8%AD%E6%96%87");
    }

    #[test]
    fn renders_url_template() {
        let url = render_url_template("https://github.com/search?q={query}", "rust lang");
        assert_eq!(url, "https://github.com/search?q=rust%20lang");
    }

    #[test]
    fn renders_clipboard_placeholder() {
        assert_eq!(
            render_url_template_with("https://x.test/?q={clipboard}", "", Some("a b")),
            "https://x.test/?q=a%20b"
        );
        assert_eq!(
            render_url_template_with("https://x.test/?c={clipboard}&q={query}", "rust", None),
            "https://x.test/?c=&q=rust"
        );
        assert_eq!(
            render_command_template_with("echo {clipboard} {query}", "hi", Some("it's"), false),
            "echo 'it'\\''s' 'hi'"
        );
        assert_eq!(
            render_command_template_with("echo {clipboard}", "", None, true),
            "echo \"\""
        );
    }

    #[test]
    fn quotes_shell_arguments() {
        assert_eq!(shell_quote("hello world", false), "'hello world'");
        assert_eq!(shell_quote("it's", false), "'it'\\''s'");
        assert_eq!(shell_quote("say \"hi\"", true), "\"say \\\"hi\\\"\"");
        assert_eq!(
            render_command_template_with("echo {query}", "a b", None, false),
            "echo 'a b'"
        );
    }
}
