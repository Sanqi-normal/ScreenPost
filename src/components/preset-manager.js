import { api } from "../ipc";
import { store } from "../state";
export function mountPresetManager(root) {
    root.innerHTML = `
    <div class="preset-bar">
      <select id="preset-select"><option value="">— 预设 —</option></select>
      <input id="preset-name" placeholder="预设名称" />
      <button id="preset-save" class="btn">保存</button>
    </div>
  `;
    const select = root.querySelector("#preset-select");
    const nameInput = root.querySelector("#preset-name");
    async function refresh() {
        const presets = await api.loadPresets();
        select.innerHTML = `<option value="">— 预设 —</option>`;
        for (const p of presets) {
            const o = document.createElement("option");
            o.value = p.name;
            o.textContent = p.name;
            select.appendChild(o);
        }
        select._data = presets;
    }
    select.addEventListener("change", () => {
        const presets = select._data ?? [];
        const p = presets.find((x) => x.name === select.value);
        if (p)
            store.replace(p.params);
    });
    root.querySelector("#preset-save").addEventListener("click", async () => {
        const name = nameInput.value.trim();
        if (!name)
            return;
        await api.savePreset({ name, params: store.get(), custom_shader: null });
        await refresh();
    });
    refresh().catch(console.error);
}
