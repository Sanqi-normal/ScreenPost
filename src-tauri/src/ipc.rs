use crate::config::{EffectParams, Preset};
use crate::error::AppResult;
use crate::gfx::shader_manager::ShaderManager;
use crate::window_mode::{apply_mode, WindowMode};
use crate::AppState;
use parking_lot::Mutex;
use std::sync::Arc;
use tauri::{Emitter, Manager, State};

#[tauri::command]
pub fn set_params(state: State<'_, Arc<AppState>>, params: EffectParams) -> AppResult<()> {
    *state.params.lock() = params;
    state.dirty.store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn set_window_mode(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
    mode: WindowMode,
) -> AppResult<()> {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return Err(crate::error::AppError::Other("overlay窗口不存在".into()));
    };
    apply_mode(&overlay, mode)?;
    *state.mode.lock() = mode;
    let _ = app.emit("mode-changed", mode);
    Ok(())
}

#[tauri::command]
pub fn validate_shader(source: String) -> AppResult<()> {
    ShaderManager::validate(&source)
}

#[tauri::command]
pub fn set_custom_shader(
    state: State<'_, Arc<AppState>>,
    source: Option<String>,
) -> AppResult<()> {
    if let Some(ref s) = source {
        ShaderManager::validate(s)?;
    }
    *state.custom_shader.lock() = source;
    state
        .shader_dirty
        .store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn save_preset(app: tauri::AppHandle, preset: Preset) -> AppResult<()> {
    crate::presets::save_preset(&app, &preset)
}

#[tauri::command]
pub fn load_presets(app: tauri::AppHandle) -> AppResult<Vec<Preset>> {
    crate::presets::load_presets(&app)
}

pub fn _marker(_: &Mutex<()>) {}
