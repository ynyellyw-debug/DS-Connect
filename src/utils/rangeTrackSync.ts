export function computeRangePct(value: number, min: number, max: number): string {
  if (!Number.isFinite(value) || !Number.isFinite(min) || !Number.isFinite(max) || max <= min) {
    return "0%";
  }
  const pct = ((value - min) / (max - min)) * 100;
  const clamped = Math.max(0, Math.min(100, pct));
  return `${Math.round(clamped * 100) / 100}%`;
}

export function syncRangeInputFill(input: HTMLInputElement): void {
  const min = input.min !== "" ? Number(input.min) : 0;
  const max = input.max !== "" ? Number(input.max) : 100;
  const val = input.value !== "" ? Number(input.value) : min;
  const pct = computeRangePct(val, min, max);
  if (input.dataset.sliderPct !== pct) {
    input.dataset.sliderPct = pct;
    input.style.setProperty("--slider-pct", pct);
  }
}

export function syncAllRangeInputs(root: ParentNode | null | undefined): void {
  if (!root || typeof root.querySelectorAll !== "function") return;
  const inputs = root.querySelectorAll<HTMLInputElement>('input[type="range"]');
  for (const el of inputs) {
    syncRangeInputFill(el);
  }
}

let listenerInstalled = false;

export function installGlobalRangeTrackSync(): void {
  if (listenerInstalled || typeof document === "undefined") return;
  listenerInstalled = true;
  const onRangeEvent = (ev: Event) => {
    const t = ev.target;
    if (t instanceof HTMLInputElement && t.type === "range") {
      syncRangeInputFill(t);
    }
  };
  document.addEventListener("input", onRangeEvent, true);
  document.addEventListener("change", onRangeEvent, true);
}
