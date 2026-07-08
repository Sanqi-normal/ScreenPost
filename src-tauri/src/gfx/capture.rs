pub trait CaptureSource: Send {
    fn acquire_frame(&mut self) -> Option<(&[u8], u32, u32)>;
    fn frame_size(&self) -> (u32, u32);
    fn set_monitor_index(&mut self, _index: usize) {}
}

pub fn swizzle_bgra_to_rgba(data: &mut [u8]) {
    for chunk in data.chunks_exact_mut(4) {
        chunk.swap(0, 2);
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::CaptureSource;
    use dxgi_capture_rs::DXGIManager;
    use tracing::warn;

    pub struct DxgiCapture {
        manager: DXGIManager,
        buf: Vec<u8>,
        width: u32,
        height: u32,
    }

    impl DxgiCapture {
        pub fn new() -> Result<Self, String> {
            let manager = DXGIManager::new(16).map_err(|e| format!("{e}"))?;
            let (w, h) = manager.geometry();
            Ok(Self {
                manager,
                buf: Vec::new(),
                width: w as u32,
                height: h as u32,
            })
        }
    }

    impl CaptureSource for DxgiCapture {
        fn acquire_frame(&mut self) -> Option<(&[u8], u32, u32)> {
            match self.manager.capture_frame_components() {
                Ok((data, (w, h))) => {
                    self.buf = data;
                    self.width = w as u32;
                    self.height = h as u32;
                    super::swizzle_bgra_to_rgba(&mut self.buf);
                    Some((&self.buf, self.width, self.height))
                }
                Err(dxgi_capture_rs::CaptureError::Timeout) => None,
                Err(e) => {
                    warn!("DXGI capture error: {:?}", e);
                    None
                }
            }
        }

        fn frame_size(&self) -> (u32, u32) {
            (self.width, self.height)
        }

        fn set_monitor_index(&mut self, index: usize) {
            self.manager.set_capture_source_index(index);
        }
    }

    pub fn exclude_overlay_from_capture(hwnd: isize) {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::WINDOW_DISPLAY_AFFINITY;
            let affinity = WINDOW_DISPLAY_AFFINITY(0x11u32); // WDA_EXCLUDEFROMCAPTURE
            let h = windows::Win32::Foundation::HWND(hwnd as _);
            let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity(h, affinity);
        }
    }

    pub fn restore_overlay_capture(hwnd: isize) {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::WINDOW_DISPLAY_AFFINITY;
            let affinity = WINDOW_DISPLAY_AFFINITY(0x0u32); // WDA_NONE
            let h = windows::Win32::Foundation::HWND(hwnd as _);
            let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity(h, affinity);
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::CaptureSource;

    pub struct NullCapture;

    impl NullCapture {
        pub fn new() -> Result<Self, String> {
            Ok(Self)
        }
    }

    impl CaptureSource for NullCapture {
        fn acquire_frame(&mut self) -> Option<(&[u8], u32, u32)> {
            None
        }
        fn frame_size(&self) -> (u32, u32) {
            (0, 0)
        }
    }

    pub fn exclude_overlay_from_capture(_hwnd: isize) {}
    pub fn restore_overlay_capture(_hwnd: isize) {}
}

#[cfg(target_os = "windows")]
pub use platform::{exclude_overlay_from_capture, restore_overlay_capture, DxgiCapture as DefaultCapture};
#[cfg(not(target_os = "windows"))]
pub use platform::{exclude_overlay_from_capture, restore_overlay_capture, NullCapture as DefaultCapture};
