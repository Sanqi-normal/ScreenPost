use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("GPU 适配器请求失败：找不到兼容的图形设备")]
    NoAdapter,

    #[error("GPU 设备请求失败：{0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),

    #[error("创建 surface 失败：{0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),

    #[error("surface 无法获取当前纹理：{0}")]
    SurfaceTexture(#[from] wgpu::SurfaceError),

    #[error("着色器编译失败：{0}")]
    ShaderCompile(String),

    #[error("IO 错误：{0}")]
    Io(#[from] std::io::Error),

    #[error("序列化/反序列化错误：{0}")]
    Serde(#[from] serde_json::Error),

    #[error("渲染器尚未初始化")]
    RendererNotReady,

    #[error("窗口句柄获取失败：{0}")]
    WindowHandle(String),

    #[error("屏幕捕捉失败：{0}")]
    Capture(String),

    #[error("未知错误：{0}")]
    Other(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
