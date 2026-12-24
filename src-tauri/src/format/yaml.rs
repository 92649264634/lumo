use std::collections::HashSet;

use super::model::{indent_unit, FormatConfig};

/// 提取映射行的键名（仅处理冒号后为空格或行尾的情况，保护引号与流集合）。
fn mapping_key(line: &str) -> Option<String> {
    if line.starts_with("- ") || line == "-" || line.starts_with('[') || line.starts_with('{') {
        return None;
    }
    let mut in_single = false;
    let mut in_double = false;
    let mut depth = 0usize;
    for (i, ch) in line.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '[' | '{' if !in_single && !in_double => depth += 1,
            ']' | '}' if !in_single && !in_double => depth = depth.saturating_sub(1),
            ':' if !in_single && !in_double && depth == 0 => {
                let after = line[i + 1..].trim_start();
                if !after.is_empty() && !after.starts_with(' ') && !after.starts_with('\t') {
                    return None;
                }
                let key = line[..i].trim();
                let key = key
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .or_else(|| key.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                    .unwrap_or(key);
                return (!key.is_empty()).then(|| key.to_string());
            }
            _ => {}
        }
    }
    None
}

/// 检测中文全角标点误用（最常见是 `：` 代替 `:`），给出精确行号与替换建议。
pub fn check_fullwidth_punctuation(src: &str) -> Result<(), String> {
    for (idx, line) in src.lines().enumerate() {
        let code = line.trim_start();
        if code.is_empty() || code.starts_with('#') {
            continue;
        }
        for ch in code.chars() {
            let hint = match ch {
                '：' => "中文全角冒号「：」，应为英文半角「:」",
                '，' => "中文全角逗号「，」，应为英文半角「,」",
                '；' => "中文全角分号「；」，应为英文半角「;」",
                '（' | '）' => "中文全角括号，应为英文半角括号",
                '「' | '」' | '『' | '』' => "中文引号，YAML 应使用英文半角单引号或双引号",
                '“' | '”' | '‘' | '’' => "中文弯引号，YAML 应使用英文半角单引号或双引号",
                _ => continue,
            };
            return Err(format!("YAML 语法错误（第 {} 行）：{hint}", idx + 1));
        }
    }
    Ok(())
}

/// 结构性检查：同层级重复键，block scalar 内容豁免。
/// 缩进合法性由 YAML 1.2 解析器负责，避免把合法的多行纯文本续行误判为缩进错误。
pub fn check_structure(src: &str) -> Result<(), String> {
    let mut stack: Vec<(usize, HashSet<String>)> = vec![(0, HashSet::new())];
    let mut block_scalar_indent: Option<usize> = None;
    for (idx, line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let content = line.trim_end();
        if content.trim().is_empty() || content.trim_start().starts_with('#') {
            continue;
        }
        let indent = content
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .count();
        if let Some(block_indent) = block_scalar_indent {
            if indent > block_indent {
                continue;
            }
            block_scalar_indent = None;
        }
        let rest = content.trim_start_matches([' ', '\t']);
        if rest == "---" || rest == "..." {
            stack = vec![(0, HashSet::new())];
            continue;
        }
        while stack.len() > 1 && indent < stack.last().unwrap().0 {
            stack.pop();
        }
        if indent > stack.last().unwrap().0 {
            stack.push((indent, HashSet::new()));
        }
        if let Some((_, value)) = rest.split_once(':') {
            let value = value.trim_start();
            if value.starts_with('|') || value.starts_with('>') {
                block_scalar_indent = Some(indent);
            }
        }
        if let Some(key) = mapping_key(rest) {
            let keys = &mut stack.last_mut().unwrap().1;
            if !keys.insert(key.clone()) {
                return Err(format!("YAML 重复键（第 {line_no} 行）：{key}"));
            }
        }
    }
    Ok(())
}

/// 按 YAML 1.2 规范严格解析校验，返回带行列号的语法错误。
pub fn validate(src: &str) -> Result<(), String> {
    check_fullwidth_punctuation(src)?;
    yaml_rust2::YamlLoader::load_from_str(src)
        .map(|_| ())
        .map_err(|err| {
            let marker = err.marker();
            format!(
                "YAML 语法错误（第 {} 行，第 {} 列）：{}",
                marker.line(),
                marker.col(),
                err.info()
            )
        })?;
    check_structure(src)
}

/// 移除整行注释或行尾注释，保护单/双引号内的 `#`。
fn strip_comment(line: &str) -> String {
    let mut in_single = false;
    let mut in_double = false;
    let mut prev = None;
    for (i, ch) in line.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '#' if !in_single
                && !in_double
                && (i == 0 || prev.is_some_and(char::is_whitespace)) =>
            {
                return line[..i].trim_end().to_string();
            }
            _ => {}
        }
        prev = Some(ch);
    }
    line.to_string()
}

/// 行级缩进规范化：保留注释与键顺序（除非关闭保留注释）。
pub fn format(src: &str, config: &FormatConfig, minify: bool) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let indents: Vec<usize> = lines
        .iter()
        .filter_map(|l| {
            let width: usize = l
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .map(|c| if c == '\t' { 2 } else { 1 })
                .sum();
            (width > 0).then_some(width)
        })
        .collect();
    let unit = indents
        .iter()
        .copied()
        .min()
        .map(|m| if m >= 4 { 4 } else { 2 })
        .unwrap_or(2);
    let target = indent_unit(&config.yaml_indent);

    let mut normalized: Vec<String> = lines
        .into_iter()
        .map(|line| {
            let trimmed = line.trim_end();
            if trimmed.trim().is_empty() {
                return String::new();
            }
            let raw_indent: usize = trimmed
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .map(|c| if c == '\t' { 2 } else { 1 })
                .sum();
            let rest = trimmed.trim_start_matches([' ', '\t']);
            let level = raw_indent / unit;
            format!("{}{}", target.repeat(level), rest)
        })
        .collect();

    if !config.yaml_keep_comments || minify {
        normalized = normalized
            .into_iter()
            .map(|line| strip_comment(&line))
            .filter(|line| !line.trim().is_empty())
            .collect();
    }

    let mut result = normalized.join("\n");
    if minify {
        result = result
            .lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
    }
    if config.trailing_newline && !result.ends_with('\n') {
        result.push('\n');
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# 应用配置\napp:\n  name: Lumo # 应用名\n  tags:\n    - a\n    - b\n";

    #[test]
    fn keeps_comments_and_normalizes_indent_by_default() {
        let cfg = FormatConfig {
            yaml_indent: "4".into(),
            ..Default::default()
        };
        let out = format(SAMPLE, &cfg, false);
        assert!(out.contains("# 应用配置"));
        assert!(out.contains("name: Lumo # 应用名"));
        assert!(out.contains("    name: Lumo"));
        assert!(out.contains("        - a"));
    }

    #[test]
    fn removes_comments_when_switch_off_and_protects_quoted_hash() {
        let cfg = FormatConfig {
            yaml_keep_comments: false,
            ..Default::default()
        };
        let out = format(SAMPLE, &cfg, false);
        assert!(!out.contains('#'));
        assert!(out.contains("name: Lumo"));
        assert!(out.contains("  - a"));
        let quoted = format("name: \"a # b\" # 注释", &cfg, false);
        assert_eq!(quoted, "name: \"a # b\"");
    }

    #[test]
    fn minify_drops_comments_and_blank_lines() {
        let cfg = FormatConfig::default();
        let out = format(SAMPLE, &cfg, true);
        assert!(!out.contains('#'));
        assert!(!out.contains("\n\n"));
    }

    #[test]
    fn validate_accepts_valid_yaml_and_rejects_obvious_syntax_errors() {
        assert!(validate(SAMPLE).is_ok());
        assert!(validate("note: |\n  line1: not a key\n  line2: 1\nname: outside\n").is_ok());
        // 多行纯文本续行只比键多 1 空格，属于合法 YAML，不应被缩进启发式误报
        assert!(validate(
            "app:\n  privateKey: MIIBIjANBgkqhkiG\n   BLr1vzmeAPPWsbn1K\n  appId: 1\n"
        )
        .is_ok());
        for (label, bad) in [
            ("tab 缩进", "app:\n\tname: Lumo\n"),
            ("未闭合引号", "name: \"Lumo\n"),
            ("未闭合方括号", "tags: [a, b\n"),
            ("缩进步进异常", "a:\n  b: 1\n   c: 2\n"),
            ("同层级重复键", "app:\n  name: Lumo\n  name: Lumo2\n"),
            ("中文全角冒号", "app:\n  name: Lumo\n  aaaa：1\n"),
        ] {
            let err = validate(bad).unwrap_err();
            assert!(err.contains("YAML"), "{label} 未被检出：{err}");
            assert!(err.contains("第 "), "{label} 缺少行号：{err}");
        }
    }

    #[test]
    fn fullwidth_colon_reports_exact_line_and_fix_hint() {
        let src = "app:\n  name: Lumo\n  aaaa：1\n";
        let err = validate(src).unwrap_err();
        assert_eq!(
            err,
            "YAML 语法错误（第 3 行）：中文全角冒号「：」，应为英文半角「:」"
        );
    }
}
