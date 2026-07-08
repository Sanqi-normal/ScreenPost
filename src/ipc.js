import { invoke } from "@tauri-apps/api/core";
export const api = {
    setParams: (params) => invoke("set_params", { params }),
    setWindowMode: (mode) => invoke("set_window_mode", { mode }),
    validateShader: (source) => invoke("validate_shader", { source }),
    setCustomShader: (source) => invoke("set_custom_shader", { source }),
    savePreset: (preset) => invoke("save_preset", { preset }),
    loadPresets: () => invoke("load_presets"),
};
