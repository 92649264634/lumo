pub mod json;
pub mod model;
pub mod yaml;

use crate::error::AppError;
use model::{FormatRequest, FormatResult, FormatToolKind};

pub fn format_text(req: FormatRequest) -> Result<FormatResult, AppError> {
    if req.input.trim().is_empty() {
        return Err(AppError::Validation("输入为空".into()));
    }
    match req.kind {
        FormatToolKind::Json => {
            let (candidate, fix_notes) = if req.config.repair {
                json::repair(&req.input)
            } else {
                (req.input.clone(), Vec::new())
            };
            let parsed: serde_json::Value = serde_json::from_str(&candidate).map_err(|err| {
                AppError::Validation(format!(
                    "解析失败（第 {} 行，第 {} 列）：{}",
                    err.line(),
                    err.column(),
                    err
                ))
            })?;
            let output = json::stringify(&parsed, &req.config, req.minify);
            let message = if req.minify {
                "JSON 已压缩".into()
            } else if fix_notes.is_empty() {
                "JSON 已格式化".into()
            } else {
                format!("JSON 已格式化 · 已修复 {}", fix_notes.join("，"))
            };
            Ok(FormatResult {
                output,
                fix_notes,
                message,
            })
        }
        FormatToolKind::Yaml => {
            yaml::validate(&req.input).map_err(AppError::Validation)?;
            let output = yaml::format(&req.input, &req.config, req.minify);
            yaml::validate(&output).map_err(AppError::Validation)?;
            let message = if req.minify {
                "YAML 已压缩（移除注释行与空行）".into()
            } else if req.config.yaml_keep_comments {
                "YAML 已格式化 · 注释与键顺序完整保留".into()
            } else {
                "YAML 已格式化 · 已移除注释，键顺序完整保留".into()
            };
            Ok(FormatResult {
                output,
                fix_notes: Vec::new(),
                message,
            })
        }
    }
}
