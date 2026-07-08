import { store } from "../state";
import type { EffectParams } from "../ipc";
import { makeSlider } from "./param-slider";
import { mountPresetManager } from "./preset-manager";
import { api } from "../ipc";
import { open } from "@tauri-apps/plugin-dialog";
import { readTextFile } from "@tauri-apps/plugin-fs";

interface Def { key: keyof EffectParams; label: string; min: number; max: number; step: number; }

const SLIDERS: Def[] = [
  { key: "brightness", label: "亮度", min: 0, max: 2, step: 0.01 },
  { key: "contrast", label: "对比度", min: 0, max: 2, step: 0.01 },
  { key: "saturation", label: "饱和度", min: 0, max: 2, step: 0.01 },
  { key: "hue_shift", label: "色相", min: -180, max: 180, step: 1 },
  { key: "gamma", label: "Gamma", min: 0.1, max: 3, step: 0.01 },
  { key: "exposure", label: "曝光", min: -3, max: 3, step: 0.01 },
  { key: "pixelate", label: "像素化", min: 1, max: 64, step: 1 },
  { key: "posterize", label: "色阶", min: 0, max: 16, step: 1 },
  { key: "vignette", label: "暗角", min: 0, max: 1, step: 0.01 },
  { key: "grain", label: "颗粒", min: 0, max: 1, step: 0.01 },
  { key: "chromatic", label: "色散", min: 0, max: 0.02, step: 0.0005 },
  { key: "scanline", label: "扫描线", min: 0, max: 1, step: 0.01 },
  { key: "blur", label: "模糊", min: 0, max: 8, step: 0.1 },
  { key: "opacity", label: "不透明度", min: 0, max: 1, step: 0.01 },
];

export function mountControlPanel(
  root: HTMLElement,
  opts: { onSetMode: (m: "edit" | "passthrough") => void },
) {
  root.className = "panel";
  root.innerHTML = `
    <div class="panel-header">
      <span class="title">GlassFX<span class="mode-badge">穿透中</span></span>
      <button id="mode-toggle" class="btn">编辑模式</button>
    </div>
    <div class="section" id="sliders"></div>
    <div class="section" id="tonemap-row">
      <label>色调映射</label>
      <select id="tonemap">
        <option value="0">None</option>
        <option value="1">Reinhard</option>
        <option value="2">ACES</option>
      </select>
    </div>
    <div class="section" id="presets"></div>
    <div class="section">
      <button id="load-shader" class="btn">上传自定义 WGSL</button>
      <button id="reset-shader" class="btn btn-ghost">恢复内置</button>
      <div id="shader-status" class="status"></div>
    </div>
  `;

  const slidersEl = root.querySelector<HTMLElement>("#sliders")!;
  for (const d of SLIDERS) {
    slidersEl.appendChild(
      makeSlider(d.label, d.min, d.max, d.step, store.get()[d.key] as number, (v) =>
        store.set(d.key, v as EffectParams[typeof d.key]),
      ),
    );
  }

  root.querySelector<HTMLSelectElement>("#tonemap")!.addEventListener("change", (e) => {
    store.set("tonemap", Number((e.target as HTMLSelectElement).value));
  });

  const modeBtn = root.querySelector<HTMLButtonElement>("#mode-toggle")!;
  const syncMode = () => {
    const isPass = document.body.dataset.mode === "passthrough";
    modeBtn.textContent = isPass ? "编辑模式" : "穿透模式";
  };
  const mo = new MutationObserver(() => syncMode());
  mo.observe(document.body, { attributes: true, attributeFilter: ["data-mode"] });
  syncMode();
  modeBtn.addEventListener("click", () => {
    const next = document.body.dataset.mode === "passthrough" ? "edit" : "passthrough";
    opts.onSetMode(next);
  });

  mountPresetManager(root.querySelector<HTMLElement>("#presets")!);

  const status = root.querySelector<HTMLElement>("#shader-status")!;
  root.querySelector<HTMLButtonElement>("#load-shader")!.addEventListener("click", async () => {
    const path = await open({ filters: [{ name: "WGSL", extensions: ["wgsl"] }] });
    if (!path || typeof path !== "string") return;
    try {
      const src = await readTextFile(path);
      await api.validateShader(src);
      await api.setCustomShader(src);
      status.textContent = "✓ 已应用自定义着色器";
      status.className = "status ok";
    } catch (e) {
      status.textContent = `✗ ${e}`;
      status.className = "status err";
    }
  });
  root.querySelector<HTMLButtonElement>("#reset-shader")!.addEventListener("click", async () => {
    await api.setCustomShader(null);
    status.textContent = "已恢复内置着色器";
    status.className = "status ok";
  });
}
