use glassfx_lib::config::EffectParams;
use glassfx_lib::gfx::uniforms::GpuUniforms;

#[test]
fn uniform_size_is_16_aligned() {
    assert_eq!(std::mem::size_of::<GpuUniforms>() % 16, 0);
}

#[test]
fn hue_shift_converted_to_radians() {
    let mut p = EffectParams::default();
    p.hue_shift = 180.0;
    let u = GpuUniforms::from_params(&p, [100.0, 100.0], [200.0, 300.0], 0.0, [1920.0, 1080.0]);
    approx::assert_abs_diff_eq!(u.hue_shift, std::f32::consts::PI, epsilon = 1e-5);
}

#[test]
fn gamma_clamped_above_zero() {
    let mut p = EffectParams::default();
    p.gamma = 0.0;
    let u = GpuUniforms::from_params(&p, [1.0, 1.0], [0.0, 0.0], 0.0, [1.0, 1.0]);
    assert!(u.gamma > 0.0);
}

#[test]
fn pixelate_min_is_one() {
    let mut p = EffectParams::default();
    p.pixelate = 0.0;
    let u = GpuUniforms::from_params(&p, [1.0, 1.0], [0.0, 0.0], 0.0, [1.0, 1.0]);
    assert!(u.pixelate >= 1.0);
}
