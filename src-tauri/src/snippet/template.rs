use chrono::Local;

pub const DATE_PLACEHOLDER: &str = "{date}";
pub const TIME_PLACEHOLDER: &str = "{time}";
pub const CLIPBOARD_PLACEHOLDER: &str = "{clipboard}";

/// 替换文本片段中的内置变量；{clipboard} 放在最后替换，避免剪贴板文本里的变量被二次替换。
pub fn render_content_with(
    content: &str,
    date: &str,
    time: &str,
    clipboard: Option<&str>,
) -> String {
    content
        .replace(DATE_PLACEHOLDER, date)
        .replace(TIME_PLACEHOLDER, time)
        .replace(CLIPBOARD_PLACEHOLDER, clipboard.unwrap_or(""))
}

pub fn render_content_now(content: &str, clipboard: Option<&str>) -> String {
    let now = Local::now();
    let date = now.format("%Y-%m-%d").to_string();
    let time = now.format("%H:%M").to_string();
    render_content_with(content, &date, &time, clipboard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_builtin_variables_and_keeps_unknown_braces() {
        let rendered = render_content_with(
            "日期 {date} 时间 {time} 剪贴板 {clipboard} 未定义 {other}",
            "2026-12-26",
            "09:30",
            Some("hello"),
        );
        assert_eq!(
            rendered,
            "日期 2026-12-26 时间 09:30 剪贴板 hello 未定义 {other}"
        );
    }

    #[test]
    fn clipboard_placeholder_last_so_content_is_not_replaced_again() {
        let rendered = render_content_with(
            "{clipboard} | {date}",
            "2026-12-26",
            "09:30",
            Some("{date} / {time}"),
        );
        assert_eq!(rendered, "{date} / {time} | 2026-12-26");
    }

    #[test]
    fn missing_clipboard_becomes_empty() {
        assert_eq!(
            render_content_with("前 {clipboard} 后", "2026-12-26", "09:30", None),
            "前  后"
        );
    }
}
