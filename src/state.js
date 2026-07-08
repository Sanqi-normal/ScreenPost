export const DEFAULT_PARAMS = {
    brightness: 1, contrast: 1, saturation: 1, hue_shift: 0, gamma: 1,
    exposure: 0, tonemap: 0, pixelate: 1, posterize: 0, vignette: 0,
    grain: 0, chromatic: 0, scanline: 0, blur: 0, sharpen: 0,
    opacity: 1, tint_r: 1, tint_g: 1, tint_b: 1, tint_strength: 0,
};
class Store {
    params = { ...DEFAULT_PARAMS };
    listeners = new Set();
    get() { return { ...this.params }; }
    set(key, value) {
        this.params[key] = value;
        this.emit();
    }
    replace(p) { this.params = { ...p }; this.emit(); }
    subscribe(fn) {
        this.listeners.add(fn);
        return () => this.listeners.delete(fn);
    }
    emit() {
        const snap = this.get();
        for (const fn of this.listeners)
            fn(snap);
    }
}
export const store = new Store();
