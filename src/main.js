import { getCurrentWindow } from "@tauri-apps/api/window";
import { api } from "./ipc";
import { store } from "./state";
import { mountControlPanel } from "./components/control-panel";
const win = getCurrentWindow();
let mode = "edit";
let pending = false;
store.subscribe(() => {
    if (pending)
        return;
    pending = true;
    requestAnimationFrame(async () => {
        pending = false;
        try {
            await api.setParams(store.get());
        }
        catch (e) {
            console.error("上传参数失败", e);
        }
    });
});
async function setMode(next) {
    mode = next;
    document.body.dataset.mode = next;
    try {
        await api.setWindowMode(next);
    }
    catch (e) {
        console.error("切换模式失败", e);
    }
}
win.listen("mode-changed", (e) => {
    mode = e.payload;
    document.body.dataset.mode = e.payload;
});
function setupSelection() {
    const sel = document.getElementById("selection");
    let dragging = false, sx = 0, sy = 0, ox = 0, oy = 0;
    sel.addEventListener("pointerdown", (e) => {
        if (e.target.classList.contains("handle"))
            return;
        if (mode !== "edit")
            return;
        dragging = true;
        sx = e.clientX;
        sy = e.clientY;
        ox = sel.offsetLeft;
        oy = sel.offsetTop;
        sel.setPointerCapture(e.pointerId);
    });
    sel.addEventListener("pointermove", (e) => {
        if (!dragging)
            return;
        const vw = window.innerWidth, vh = window.innerHeight;
        const sw = sel.offsetWidth, sh = sel.offsetHeight;
        const l = Math.max(0, Math.min(ox + e.clientX - sx, vw - sw));
        const t = Math.max(0, Math.min(oy + e.clientY - sy, vh - sh));
        sel.style.left = `${l}px`;
        sel.style.top = `${t}px`;
    });
    sel.addEventListener("pointerup", () => (dragging = false));
    sel.querySelectorAll(".handle").forEach((h) => {
        let rs = false, rx = 0, ry = 0, rw = 0, rh = 0, rl = 0, rt = 0;
        const dir = h.dataset.dir;
        h.addEventListener("pointerdown", (e) => {
            if (mode !== "edit")
                return;
            e.stopPropagation();
            rs = true;
            rx = e.clientX;
            ry = e.clientY;
            rw = sel.offsetWidth;
            rh = sel.offsetHeight;
            rl = sel.offsetLeft;
            rt = sel.offsetTop;
            h.setPointerCapture(e.pointerId);
        });
        h.addEventListener("pointermove", (e) => {
            if (!rs)
                return;
            const vw = window.innerWidth, vh = window.innerHeight;
            let w = rw, hh = rh, l = rl, t = rt;
            const dx = e.clientX - rx, dy = e.clientY - ry;
            const min = 80;
            if (dir.includes("e")) {
                w = Math.max(min, rw + dx);
            }
            if (dir.includes("w")) {
                const nw = Math.max(min, rw - dx);
                l = rl + rw - nw;
                w = nw;
            }
            if (dir.includes("s")) {
                hh = Math.max(min, rh + dy);
            }
            if (dir.includes("n")) {
                const nh = Math.max(min, rh - dy);
                t = rt + rh - nh;
                hh = nh;
            }
            l = Math.max(0, Math.min(l, vw - min));
            t = Math.max(0, Math.min(t, vh - min));
            w = Math.min(w, vw - l);
            hh = Math.min(hh, vh - t);
            sel.style.left = `${l}px`;
            sel.style.top = `${t}px`;
            sel.style.width = `${Math.max(min, w)}px`;
            sel.style.height = `${Math.max(min, hh)}px`;
        });
        h.addEventListener("pointerup", () => (rs = false));
    });
}
function main() {
    document.body.dataset.mode = "edit";
    setupSelection();
    mountControlPanel(document.getElementById("panel"), { onSetMode: setMode });
}
main();
