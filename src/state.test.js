import { describe, it, expect } from "vitest";
import { store, DEFAULT_PARAMS } from "./state";
describe("store", () => {
    it("returns a copy, not a reference", () => {
        const a = store.get();
        a.brightness = 999;
        expect(store.get().brightness).not.toBe(999);
    });
    it("notifies subscribers on set", () => {
        let called = 0;
        const unsub = store.subscribe(() => called++);
        store.set("contrast", 1.5);
        expect(called).toBe(1);
        expect(store.get().contrast).toBe(1.5);
        unsub();
    });
    it("replace overwrites all params", () => {
        store.replace({ ...DEFAULT_PARAMS, saturation: 0.2 });
        expect(store.get().saturation).toBe(0.2);
        expect(store.get().brightness).toBe(1);
    });
});
