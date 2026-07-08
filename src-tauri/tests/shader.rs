use glassfx_lib::gfx::shader_manager::{ShaderManager, BUILTIN_FRAGMENT, FULLSCREEN_VS};

#[test]
fn builtin_fragment_is_valid_wgsl() {
    ShaderManager::validate(BUILTIN_FRAGMENT).expect("内置片元着色器应有效");
}

#[test]
fn fullscreen_vertex_is_valid_wgsl() {
    ShaderManager::validate(FULLSCREEN_VS).expect("全屏顶点着色器应有效");
}

#[test]
fn broken_shader_is_rejected() {
    let bad = "this is not wgsl @@@";
    assert!(ShaderManager::validate(bad).is_err());
}
