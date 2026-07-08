pub mod config;
pub mod error;
pub mod gfx;
pub mod ipc;
pub mod presets;
pub mod window_mode;

use config::EffectParams;
use gfx::capture::{exclude_overlay_from_capture, restore_overlay_capture, CaptureSource, DefaultCapture};
use gfx::{context::GfxContext, renderer::Renderer};
use raw_window_handle::HasWindowHandle;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tauri::{Emitter, Manager};
use tracing::{error, info};
use window_mode::WindowMode;

pub struct AppState {
    pub params: Mutex<EffectParams>,
    pub custom_shader: Mutex<Option<String>>,
    pub mode: Mutex<WindowMode>,
    pub dirty: AtomicBool,
    pub shader_dirty: AtomicBool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            params: Mutex::new(EffectParams::default()),
            custom_shader: Mutex::new(None),
            mode: Mutex::new(WindowMode::Edit),
            dirty: AtomicBool::new(true),
            shader_dirty: AtomicBool::new(false),
        }
    }
}

fn apply_initial_mode(window: &tauri::WebviewWindow) {
    if let Err(e) = window_mode::apply_mode(window, WindowMode::Edit) {
        error!("初始设置窗口模式失败：{e}");
    }
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "glassfx=info,wgpu=warn".into()),
        )
        .init();

    let state = Arc::new(AppState::default());

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(state.clone())
        .setup(move |app| {
            let window = app
                .get_webview_window("overlay")
                .expect("overlay window不存在");

            apply_initial_mode(&window);
            setup_shortcuts(app.handle(), state.clone())?;

            spawn_render_thread(window, state.clone());

            info!("GlassFX 启动完成");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::set_params,
            ipc::set_window_mode,
            ipc::validate_shader,
            ipc::set_custom_shader,
            ipc::save_preset,
            ipc::load_presets,
        ])
        .run(tauri::generate_context!())
        .expect("运行 tauri 应用失败");
}

fn setup_shortcuts(
    app: &tauri::AppHandle,
    state: Arc<AppState>,
) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

    let toggle = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyE);
    let app_handle = app.clone();

    app.global_shortcut().on_shortcut(toggle, move |_app, _sc, event| {
        if event.state() != tauri_plugin_global_shortcut::ShortcutState::Pressed {
            return;
        }
        let Some(window) = app_handle.get_webview_window("overlay") else { return };
        let mut mode = state.mode.lock();
        let next = match *mode {
            WindowMode::Edit => WindowMode::PassThrough,
            WindowMode::PassThrough => WindowMode::Edit,
        };
        if let Err(e) = window_mode::apply_mode(&window, next) {
            error!("快捷键切换模式失败：{e}");
            return;
        }
        *mode = next;
        let _ = app_handle.emit("mode-changed", next);
    })?;

    Ok(())
}

fn spawn_render_thread(window: tauri::WebviewWindow, state: Arc<AppState>) {
    std::thread::Builder::new()
        .name("glassfx-render".into())
        .spawn(move || {
            let size = window.inner_size().unwrap_or(tauri::PhysicalSize {
                width: 1280,
                height: 800,
            });

            let mut ctx = match GfxContext::new(&window, size.width, size.height) {
                Ok(c) => c,
                Err(e) => {
                    error!("初始化 GPU 上下文失败：{e}");
                    return;
                }
            };

            let mut capture: Option<DefaultCapture> = match DefaultCapture::new() {
                Ok(c) => {
                    info!("屏幕捕捉已启动 ({}x{})", c.frame_size().0, c.frame_size().1);
                    Some(c)
                }
                Err(e) => {
                    error!("启动屏幕捕捉失败：{e}");
                    None
                }
            };

            let hwnd: isize = window
                .window_handle()
                .ok()
                .and_then(|h| {
                    use raw_window_handle::RawWindowHandle;
                    match h.as_raw() {
                        RawWindowHandle::Win32(win) => Some(win.hwnd.get() as isize),
                        _ => None,
                    }
                })
                .unwrap_or(0);

            let mut renderer = match Renderer::new(&ctx, None) {
                Ok(r) => r,
                Err(e) => {
                    error!("初始化渲染器失败：{e}");
                    return;
                }
            };

            let start = Instant::now();
            loop {
                if state.shader_dirty.swap(false, Ordering::Relaxed) {
                    let custom = state.custom_shader.lock().clone();
                    if let Err(e) = renderer.rebuild_shader(&ctx, custom.as_deref()) {
                        error!("热重建 shader 失败：{e}");
                    }
                }

                if let Ok(s) = window.inner_size() {
                    if s.width != ctx.config.width || s.height != ctx.config.height {
                        ctx.resize(s.width, s.height);
                    }
                }

                if let Some(ref mut cap) = capture {
                    exclude_overlay_from_capture(hwnd);
                    if let Some((data, w, h)) = cap.acquire_frame() {
                        restore_overlay_capture(hwnd);
                        renderer.update_capture_frame(&ctx, data, w, h);
                    } else {
                        restore_overlay_capture(hwnd);
                    }
                }

                let params = state.params.lock().clone();
                let t = start.elapsed().as_secs_f32();

                let window_pos = window
                    .inner_position()
                    .ok()
                    .map(|p| [p.x as f32, p.y as f32])
                    .unwrap_or([0.0, 0.0]);
                let cap_size = capture
                    .as_ref()
                    .map(|c| {
                        let (w, h) = c.frame_size();
                        [w as f32, h as f32]
                    })
                    .unwrap_or([1920.0, 1080.0]);

                renderer.update_params(&ctx, &params, t, window_pos, cap_size);

                match renderer.render(&ctx) {
                    Ok(_) => {}
                    Err(error::AppError::SurfaceTexture(wgpu::SurfaceError::Lost)) => {
                        ctx.resize(ctx.config.width, ctx.config.height);
                    }
                    Err(e) => error!("渲染帧失败：{e}"),
                }
            }
        })
        .expect("启动渲染线程失败");
}
