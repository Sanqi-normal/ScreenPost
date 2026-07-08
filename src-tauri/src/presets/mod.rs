use crate::config::Preset;
use crate::error::AppResult;
use std::path::PathBuf;
use tracing::info;

pub fn presets_dir(app: &tauri::AppHandle) -> AppResult<PathBuf> {
    use tauri::Manager;
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| crate::error::AppError::Other(e.to_string()))?
        .join("presets");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn save_preset(app: &tauri::AppHandle, preset: &Preset) -> AppResult<()> {
    let path = presets_dir(app)?.join(format!("{}.json", sanitize(&preset.name)));
    let json = serde_json::to_string_pretty(preset)?;
    std::fs::write(&path, json)?;
    info!("已保存预设：{}", path.display());
    Ok(())
}

pub fn load_presets(app: &tauri::AppHandle) -> AppResult<Vec<Preset>> {
    let dir = presets_dir(app)?;
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            match std::fs::read_to_string(&path).and_then(|s| {
                serde_json::from_str::<Preset>(&s)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
            }) {
                Ok(p) => out.push(p),
                Err(e) => tracing::warn!("跳过损坏预设 {}: {e}", path.display()),
            }
        }
    }
    Ok(out)
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}
