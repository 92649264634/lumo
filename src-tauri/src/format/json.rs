use serde_json::Value;

use super::model::{indent_unit, FormatConfig};

#[derive(Default)]
struct FixCounts {
    comments: usize,
    single_quotes: usize,
    unquoted_keys: usize,
    trailing_commas: usize,
}

impl FixCounts {
    fn notes(self) -> Vec<String> {
        let mut out = Vec::new();
        if self.comments > 0 {
            out.push(format!("注释 ×{}", self.comments));
        }
        if self.single_quotes > 0 {
            out.push(format!("单引号 ×{}", self.single_quotes));
        }
        if self.unquoted_keys > 0 {
            out.push(format!("无引号键 ×{}", self.unquoted_keys));
        }
        if self.trailing_commas > 0 {
            out.push(format!("尾逗号 ×{}", self.trailing_commas));
        }
        out
    }
}

fn is_bare_key_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '_' | '$' | '-') || !ch.is_ascii()
}

fn flush_key(key: &mut String, out: &mut Vec<char>) {
    if !key.is_empty() {
        out.extend(key.chars());
        key.clear();
    }
}

/// 宽容补齐 JSON 语法：注释、单引号、无引号键、尾逗号。仅做语法补齐，不改变语义。
pub fn repair(input: &str) -> (String, Vec<String>) {
    let chars: Vec<char> = input.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut counts = FixCounts::default();
    let mut key_buf = String::new();
    let mut in_string = false;
    let mut quote = '"';
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if in_string {
            if ch == '\\' {
                out.push(ch);
                if i + 1 < chars.len() {
                    i += 1;
                    match (quote, chars[i]) {
                        ('\'', '"') => {
                            out.push('\\');
                            out.push('"');
                        }
                        ('"', '\'') => out.push('\''),
                        (_, next) => out.push(next),
                    }
                }
                i += 1;
                continue;
            }
            if ch == quote {
                out.push('"');
                in_string = false;
                i += 1;
                continue;
            }
            match (quote, ch) {
                ('\'', '"') => {
                    out.push('\\');
                    out.push('"');
                }
                ('"', '\'') => out.push('\''),
                (_, c) => out.push(c),
            }
            i += 1;
            continue;
        }

        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            counts.comments += 1;
            flush_key(&mut key_buf, &mut out);
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            counts.comments += 1;
            flush_key(&mut key_buf, &mut out);
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        if ch == '\'' || ch == '"' {
            flush_key(&mut key_buf, &mut out);
            if ch == '\'' {
                counts.single_quotes += 1;
            }
            quote = ch;
            in_string = true;
            out.push('"');
            i += 1;
            continue;
        }
        if ch == ':' && !key_buf.is_empty() {
            out.push('"');
            out.extend(key_buf.chars());
            out.push('"');
            key_buf.clear();
            counts.unquoted_keys += 1;
            out.push(':');
            i += 1;
            continue;
        }
        if is_bare_key_char(ch) {
            key_buf.push(ch);
            i += 1;
            continue;
        }
        flush_key(&mut key_buf, &mut out);
        if ch == '}' || ch == ']' {
            let mut k = out.len();
            while k > 0 && out[k - 1].is_whitespace() {
                k -= 1;
            }
            if k > 0 && out[k - 1] == ',' {
                out.remove(k - 1);
                counts.trailing_commas += 1;
            }
        }
        out.push(ch);
        i += 1;
    }
    flush_key(&mut key_buf, &mut out);
    (out.into_iter().collect(), counts.notes())
}

fn object_entries<'a>(
    map: &'a serde_json::Map<String, Value>,
    sort_keys: bool,
) -> Vec<(&'a String, &'a Value)> {
    let mut entries: Vec<(&'a String, &'a Value)> = map.iter().collect();
    if sort_keys {
        entries.sort_by(|a, b| a.0.cmp(b.0));
    }
    entries
}

fn write_compact(value: &Value, sort_keys: bool, out: &mut String) {
    match value {
        Value::Object(map) => {
            out.push('{');
            for (i, (k, v)) in object_entries(map, sort_keys).into_iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&serde_json::to_string(k).unwrap_or_else(|_| "\"\"".into()));
                out.push_str(": ");
                write_compact(v, sort_keys, out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_compact(v, sort_keys, out);
            }
            out.push(']');
        }
        other => out.push_str(&serde_json::to_string(other).unwrap_or_else(|_| "null".into())),
    }
}

fn write_pretty(value: &Value, config: &FormatConfig, level: usize, out: &mut String) {
    let unit = indent_unit(&config.indent);
    let pad = unit.repeat(level);
    let child_pad = unit.repeat(level + 1);
    match value {
        Value::Object(map) => {
            let entries = object_entries(map, config.sort_keys);
            if entries.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (i, (k, v)) in entries.into_iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&child_pad);
                out.push_str(&serde_json::to_string(k).unwrap_or_else(|_| "\"\"".into()));
                out.push_str(": ");
                write_pretty(v, config, level + 1, out);
            }
            out.push('\n');
            out.push_str(&pad);
            out.push('}');
        }
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            let single_line = match config.array_layout.as_str() {
                "single" => true,
                "auto" => {
                    items
                        .iter()
                        .all(|v| !matches!(v, Value::Object(_) | Value::Array(_)))
                        && {
                            let mut probe = String::from("[");
                            for (i, v) in items.iter().enumerate() {
                                if i > 0 {
                                    probe.push_str(", ");
                                }
                                probe.push_str(&serde_json::to_string(v).unwrap_or_default());
                            }
                            probe.push(']');
                            probe.chars().count() <= 80
                        }
                }
                _ => false,
            };
            if single_line {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_compact(v, config.sort_keys, out);
                }
                out.push(']');
                return;
            }
            out.push_str("[\n");
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&child_pad);
                write_pretty(v, config, level + 1, out);
            }
            out.push('\n');
            out.push_str(&pad);
            out.push(']');
        }
        other => out.push_str(&serde_json::to_string(other).unwrap_or_else(|_| "null".into())),
    }
}

pub fn stringify(value: &Value, config: &FormatConfig, minify: bool) -> String {
    if minify {
        return serde_json::to_string(value).unwrap_or_else(|_| "null".into());
    }
    let mut out = String::new();
    write_pretty(value, config, 0, &mut out);
    if config.trailing_newline && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// 将任意文本转成标准 JSON 字符串字面量（含外层引号，中文不转成 \uXXXX）。
pub fn escape(input: &str) -> String {
    serde_json::to_string(input).unwrap_or_else(|_| "\"\"".into())
}

/// 还原 JSON 转义序列：支持带外层引号的字符串字面量，以及无外层引号的转义片段。
pub fn unescape(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        if let Ok(value) = serde_json::from_str::<String>(trimmed) {
            return value;
        }
    }
    // 保留已有转义序列，仅对裸引号与控制字符补转义，再交给 serde_json 统一处理 \n、\uXXXX、代理对
    let mut literal = String::with_capacity(trimmed.len() + 2);
    literal.push('"');
    let mut chars = trimmed.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                literal.push('\\');
                if let Some(next) = chars.next() {
                    literal.push(next);
                }
            }
            '"' => literal.push_str("\\\""),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            c if c.is_control() => literal.push_str(&format!("\\u{:04x}", c as u32)),
            c => literal.push(c),
        }
    }
    literal.push('"');
    serde_json::from_str::<String>(&literal).unwrap_or_else(|_| trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_handles_comments_single_quotes_unquoted_keys_and_trailing_commas() {
        let src = r#"{
            // 注释
            name: 'Lumo', /* 块注释 */
            tags: ['a', 'b',],
        }"#;
        let (fixed, notes) = repair(src);
        let parsed: Value = serde_json::from_str(&fixed).unwrap();
        assert_eq!(parsed["name"], "Lumo");
        assert_eq!(parsed["tags"][1], "b");
        assert!(notes.iter().any(|n| n.starts_with("尾逗号")));
        assert!(notes.iter().any(|n| n.starts_with("无引号键")));
        assert!(notes.iter().any(|n| n.starts_with("单引号")));
        assert!(notes.iter().any(|n| n.starts_with("注释")));
    }

    #[test]
    fn array_layout_controls_single_and_multiline() {
        let value: Value =
            serde_json::from_str(r#"{"tags":["a","b"],"nested":[{"x":1}]}"#).unwrap();
        let mut cfg = FormatConfig {
            array_layout: "multiline".into(),
            ..Default::default()
        };
        assert!(stringify(&value, &cfg, false).contains("\"tags\": [\n"));
        cfg.array_layout = "single".into();
        assert!(stringify(&value, &cfg, false).contains("\"tags\": [\"a\", \"b\"]"));
        assert!(stringify(&value, &cfg, false).contains("\"nested\": [{\"x\": 1}]"));
        cfg.array_layout = "auto".into();
        assert!(stringify(&value, &cfg, false).contains("\"tags\": [\"a\", \"b\"]"));
        assert!(stringify(&value, &cfg, false).contains("\"nested\": [\n"));
    }

    #[test]
    fn sort_keys_and_indent_options() {
        let value: Value = serde_json::from_str(r#"{"z":1,"a":{"d":2,"b":3}}"#).unwrap();
        let plain = FormatConfig::default();
        assert_eq!(
            stringify(&value, &plain, false),
            "{\n  \"z\": 1,\n  \"a\": {\n    \"d\": 2,\n    \"b\": 3\n  }\n}"
        );
        let sorted = FormatConfig {
            sort_keys: true,
            indent: "4".into(),
            trailing_newline: true,
            ..Default::default()
        };
        assert_eq!(
            stringify(&value, &sorted, false),
            "{\n    \"a\": {\n        \"b\": 3,\n        \"d\": 2\n    },\n    \"z\": 1\n}\n"
        );
    }

    #[test]
    fn escape_and_unescape_round_trip() {
        let src = "{\"name\":\"中文\"}\n第二行\t😀";
        let escaped = escape(src);
        assert_eq!(escaped, "\"{\\\"name\\\":\\\"中文\\\"}\\n第二行\\t😀\"");
        assert_eq!(unescape(&escaped), src);
    }

    #[test]
    fn unescape_handles_unquoted_fragment_and_surrogate_pair() {
        assert_eq!(unescape(r#"{\"a\": 1}\n"#), "{\"a\": 1}\n");
        assert_eq!(unescape(r"\ud83d\ude00"), "😀");
    }
}
