use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use tauri::WebviewWindow;
use tracing::info;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WindowMode {
    Edit,
    PassThrough,
}

pub fn apply_mode(window: &WebviewWindow, mode: WindowMode) -> AppResult<()> {
    let ignore = matches!(mode, WindowMode::PassThrough);
    window
        .set_ignore_cursor_events(ignore)
        .map_err(|e| AppError::Other(format!("设置穿透失败：{e}")))?;
    info!("切换窗口模式 -> {:?} (ignore_cursor={ignore})", mode);
    Ok(())
}
