export function makeSlider(label, min, max, step, initial, onChange) {
    const row = document.createElement("div");
    row.className = "slider-row";
    row.innerHTML = `
    <label>${label}</label>
    <input type="range" min="${min}" max="${max}" step="${step}" value="${initial}" />
    <span class="val">${initial}</span>
  `;
    const input = row.querySelector("input");
    const val = row.querySelector(".val");
    input.addEventListener("input", () => {
        const v = parseFloat(input.value);
        val.textContent = String(v);
        onChange(v);
    });
    return row;
}
