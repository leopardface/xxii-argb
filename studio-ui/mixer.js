import { isShow } from "./showcase.js";
// Runtime envelopes are kept outside the project so undo and autosave contain settings only.
export const audioDefaults = {
  gain: 100,
  bassGain: 110,
  trebleGain: 135,
  smoothing: 48,
  backdrop: 3,
  floor: 18,
  flashMode: "palette",
  impact: 55,
  sensitivity: 55,
  fadeMs: 280,
  hitA: "#ff264e",
  hitB: "#26ebff",
  hitC: "#b94bff",
};
const clamp01 = (x) => Math.max(0, Math.min(1, x));
const colours = ["hitA", "hitB", "hitC"];
const states = new WeakMap();
export function settings(layer) {
  const a = { ...audioDefaults };
  for (const [key, def] of Object.entries(a)) {
    const v = layer[key];
    if (typeof def === "number" && Number.isFinite(+v)) {
      const limit =
        key === "fadeMs"
          ? 1500
          : key.endsWith("Gain") || key === "gain"
            ? 400
            : 100;
      a[key] = Math.max(key === "fadeMs" ? 80 : 0, Math.min(limit, +v));
    } else if (colours.includes(key) && /^#[0-9a-f]{6}$/i.test(v)) a[key] = v;
  }
  if (
    !Number.isInteger(a.backdrop) ||
    (a.backdrop > 33 && a.backdrop !== 40 && !isShow(a.backdrop))
  )
    a.backdrop = 3;
  if (layer.backdrop === "none") {
    a.backdrop = 0;
    a.floor = 0;
  }
  if (
    [
      "off",
      "palette",
      "fixed",
      "random",
      "white",
      "complement",
      "rainbow",
      "alternate",
    ].includes(layer.flashMode)
  )
    a.flashMode = layer.flashMode;
  return a;
}
export function routing(d) {
  return ["treble", "bass", "background"].includes(d?.audioRoute)
    ? d.audioRoute
    : ["ram", "keyboard"].includes(d?.kind)
      ? "treble"
      : "bass";
}
// Work in local LED coordinates. Rotating the physical device on the canvas
// must not change which key is at the bottom of an EQ column.
export function eqPoint(d, p, ramIndex, ramCount) {
  if (d.kind === "ram") {
    return {
      lo: Math.min(15, Math.floor((ramIndex * 16) / ramCount)),
      hi: Math.ceil(((ramIndex + 1) * 16) / ramCount),
      height: (d.n - 1 - p.i) / d.n,
      steps: d.n,
    };
  }
  if (d.kind === "keyboard") {
    const col = Math.min(15, Math.floor(16 * clamp01(p.x / d.w + 0.5)));
    const y = (p.y / d.h + 0.5) * 342;
    return {
      lo: col,
      hi: col + 1,
      height: Math.min(5 / 6, Math.max(0, (187 - y) / 182)),
      steps: 6,
    };
  }
  return {
    lo: 0,
    hi: 16,
    height: p.i / Math.max(1, d.n),
    steps: Math.max(1, d.n),
  };
}
export function updateAudio(layer, time, input) {
  const cfg = settings(layer);
  let st = states.get(layer);
  if (!st || time - st.time > 0.5) {
    st = {
      time: time - 0.04,
      bars: Array(17).fill(0),
      last: -10,
      beat: -1,
      avg: 0,
      prev: 0,
      random: 0,
    };
    states.set(layer, st);
  }
  const dt = Math.max(0, time - st.time);
  st.time = time;
  const gain = cfg.gain / 100;
  // Compress RMS for low playback levels. Detect the attack before compression.
  const low = ((input?.[0] || 0) * gain * cfg.bassGain) / 100;
  const sense = cfg.sensitivity / 100;
  if (
    time - st.last >= 0.36 &&
    low > 0.065 * (1 - sense) + 0.004 &&
    low > st.avg * (1.95 - 0.76 * sense) &&
    low > st.prev * 1.06
  ) {
    st.last = time;
    st.beat++;
    st.random = (st.random + 0.2 + Math.random() * 0.6) % 1;
  }
  st.avg += (low - st.avg) * (1 - Math.exp(-dt / 0.24));
  st.prev = low;
  for (let i = 0; i < 17; i++) {
    const rms = i ? ((input?.[i] || 0) * gain * cfg.trebleGain) / 100 : low;
    const target = clamp01(
      Math.sqrt(Math.max(0, rms - 0.00022) * (i ? 18 : 5.2)),
    );
    const tau =
      (target > st.bars[i] ? 0.006 : 0.028) +
      cfg.smoothing * (target > st.bars[i] ? 0.00038 : 0.0026);
    st.bars[i] += (target - st.bars[i]) * (1 - Math.exp(-dt / tau));
    if (!gain || !(i ? cfg.trebleGain : cfg.bassGain) || st.bars[i] < 0.0001)
      st.bars[i] = 0;
  }
  const mix =
    cfg.flashMode === "off" || !gain || !cfg.bassGain
      ? 0
      : (cfg.impact / 100) *
        clamp01(1 - ((time - st.last) * 1000) / cfg.fadeMs) ** 1.5;
  return { cfg, mix, bars: st.bars, beat: st.beat, random: st.random };
}
export function eqLevel(bars, point) {
  if (!point) return 0;
  let peak = 0;
  for (let i = point.lo; i < point.hi; i++) peak = Math.max(peak, bars[i + 1]);
  return clamp01((peak - point.height) * point.steps);
}
