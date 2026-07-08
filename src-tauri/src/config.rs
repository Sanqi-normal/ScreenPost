use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct EffectParams {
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
    pub tint_r: f32,
    pub tint_g: f32,
    pub tint_b: f32,
    pub tint_strength: f32,
}

impl Default for EffectParams {
    fn default() -> Self {
        Self {
            brightness: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            hue_shift: 0.0,
            gamma: 1.0,
            exposure: 0.0,
            tonemap: 0,
            pixelate: 1.0,
            posterize: 0.0,
            vignette: 0.0,
            grain: 0.0,
            chromatic: 0.0,
            scanline: 0.0,
            blur: 0.0,
            sharpen: 0.0,
            opacity: 1.0,
            tint_r: 1.0,
            tint_g: 1.0,
            tint_b: 1.0,
            tint_strength: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub params: EffectParams,
    pub custom_shader: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_params_are_neutral() {
        let p = EffectParams::default();
        assert_eq!(p.brightness, 1.0);
        assert_eq!(p.contrast, 1.0);
        assert_eq!(p.opacity, 1.0);
        assert_eq!(p.tonemap, 0);
    }

    #[test]
    fn params_roundtrip_json() {
        let mut p = EffectParams::default();
        p.saturation = 1.5;
        p.hue_shift = 90.0;
        let json = serde_json::to_string(&p).unwrap();
        let back: EffectParams = serde_json::from_str(&json).unwrap();
        assert_eq!(p, back);
    }

    #[test]
    fn missing_fields_fall_back_to_default() {
        let partial = r#"{"brightness": 1.2}"#;
        let p: EffectParams = serde_json::from_str(partial).unwrap();
        assert_eq!(p.brightness, 1.2);
        assert_eq!(p.contrast, 1.0);
    }
}
