use crate::config::EffectParams;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct GpuUniforms {
    pub window_size: [f32; 2],
    pub time: f32,
    pub _pad0: f32,

    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub hue_shift: f32,

    pub gamma: f32,
    pub exposure: f32,
    pub tonemap: u32,
    pub pixelate: f32,

    pub posterize: f32,
    pub vignette: f32,
    pub grain: f32,
    pub chromatic: f32,

    pub scanline: f32,
    pub blur: f32,
    pub sharpen: f32,
    pub opacity: f32,

    pub tint: [f32; 4],

    pub window_pos: [f32; 2],
    pub capture_size: [f32; 2],
}

impl GpuUniforms {
    pub fn from_params(
        p: &EffectParams,
        window_size: [f32; 2],
        window_pos: [f32; 2],
        time: f32,
        capture_size: [f32; 2],
    ) -> Self {
        Self {
            window_size,
            time,
            _pad0: 0.0,
            brightness: p.brightness,
            contrast: p.contrast,
            saturation: p.saturation,
            hue_shift: p.hue_shift.to_radians(),
            gamma: p.gamma.max(0.001),
            exposure: p.exposure,
            tonemap: p.tonemap,
            pixelate: p.pixelate.max(1.0),
            posterize: p.posterize,
            vignette: p.vignette,
            grain: p.grain,
            chromatic: p.chromatic,
            scanline: p.scanline,
            blur: p.blur,
            sharpen: p.sharpen,
            opacity: p.opacity,
            tint: [p.tint_r, p.tint_g, p.tint_b, p.tint_strength],
            window_pos,
            capture_size,
        }
    }
}

const _: () = assert!(std::mem::size_of::<GpuUniforms>() % 16 == 0);
