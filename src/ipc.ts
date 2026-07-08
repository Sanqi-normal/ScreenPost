import { invoke } from "@tauri-apps/api/core";

export interface EffectParams {
  brightness: number; contrast: number; saturation: number;
  hue_shift: number; gamma: number; exposure: number; tonemap: number;
  pixelate: number; posterize: number; vignette: number; grain: number;
  chromatic: number; scanline: number; blur: number; sharpen: number;
  opacity: number; tint_r: number; tint_g: number; tint_b: number;
  tint_strength: number;
}

export interface Preset {
  name: string;
  params: EffectParams;
  custom_shader: string | null;
}

export type WindowMode = "edit" | "passthrough";

export const api = {
  setParams: (params: EffectParams) => invoke<void>("set_params", { params }),
  setWindowMode: (mode: WindowMode) => invoke<void>("set_window_mode", { mode }),
  validateShader: (source: string) => invoke<void>("validate_shader", { source }),
  setCustomShader: (source: string | null) =>
    invoke<void>("set_custom_shader", { source }),
  savePreset: (preset: Preset) => invoke<void>("save_preset", { preset }),
  loadPresets: () => invoke<Preset[]>("load_presets"),
};
