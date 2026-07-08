use crate::error::{AppError, AppResult};
use std::borrow::Cow;
use tracing::{info, warn};

pub const BUILTIN_FRAGMENT: &str = include_str!("../../shaders/super_effect.wgsl");
pub const FULLSCREEN_VS: &str = include_str!("../../shaders/fullscreen.wgsl");

pub struct ShaderManager;

impl ShaderManager {
    pub fn validate(source: &str) -> AppResult<()> {
        let module = naga::front::wgsl::parse_str(source)
            .map_err(|e| AppError::ShaderCompile(e.emit_to_string(source)))?;

        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .map_err(|e| AppError::ShaderCompile(format!("{:?}", e)))?;

        info!("WGSL 校验通过 ({} 字节)", source.len());
        Ok(())
    }

    pub fn resolve_fragment(custom: Option<&str>) -> Cow<'static, str> {
        match custom {
            Some(src) => match Self::validate(src) {
                Ok(_) => Cow::Owned(src.to_string()),
                Err(e) => {
                    warn!("自定义着色器校验失败，回退到内置：{e}");
                    Cow::Borrowed(BUILTIN_FRAGMENT)
                }
            },
            None => Cow::Borrowed(BUILTIN_FRAGMENT),
        }
    }
}
