export function makeSlider(
  label: string, min: number, max: number, step: number,
  initial: number, onChange: (v: number) => void,
): HTMLElement {
  const row = document.createElement("div");
  row.className = "slider-row";
  row.innerHTML = `
    <label>${label}</label>
    <input type="range" min="${min}" max="${max}" step="${step}" value="${initial}" />
    <span class="val">${initial}</span>
  `;
  const input = row.querySelector<HTMLInputElement>("input")!;
  const val = row.querySelector<HTMLSpanElement>(".val")!;
  input.addEventListener("input", () => {
    const v = parseFloat(input.value);
    val.textContent = String(v);
    onChange(v);
  });
  return row;
}
