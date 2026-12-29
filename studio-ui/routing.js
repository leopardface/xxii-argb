import { part, mouseMat } from "./engine.js";

export function portOf(o) {
  const m = o.vendor === 0 && /^usb-0f1f-([0-5])-(\d+)$/.exec(o.key);
  return m && +m[2] === o.n && o.n >= 1 && o.n <= 80 ? +m[1] + 1 : 0;
}
export function isGpu(o) {
  return (
    o.vendor === 1 &&
    (o.kind === 0x20000 ||
      (!o.kind && /\b(?:geforce|rtx|vga|gpu|4070)\b/i.test(o.name)))
  );
}
export function title(o) {
  return portOf(o)
    ? "Razer ARGB · Port " + portOf(o)
    : isGpu(o)
      ? "GPU · " + o.name
      : o.name;
}
// Keep logical LED groups meaningful when Aura publishes a different physical zone count.
export function fitCount(s, d, n) {
  if (d.n === n) return;
  const old = d.n,
    prefix = d.id + ":";
  function resize(keys) {
    if (!keys) return keys;
    const local = keys.filter((k) => k.startsWith(prefix));
    if (!local.length) return keys;
    const next = keys.filter((k) => !k.startsWith(prefix)),
      ids = new Set();
    for (const k of local) {
      const i = Number(k.slice(prefix.length));
      if (!Number.isInteger(i) || i < 0 || i >= old) continue;
      const end = Math.max(
        Math.floor((i * n) / old) + 1,
        Math.floor(((i + 1) * n) / old),
      );
      for (let j = Math.floor((i * n) / old); j < end; j++) ids.add(prefix + j);
    }
    return next.concat([...ids]);
  }
  for (const p of s.profiles)
    for (const l of p.layers) l.target = resize(l.target);
  for (const group of s.zones || []) group.keys = resize(group.keys);
  d.n = n;
  d.remap = {};
  d.offsets = {};
}
export function linkPC(s, outputs) {
  const ds = s.devices;
  let changed = false;
  const gpus = outputs.filter(isGpu);
  const matches = gpus.filter((o) => /4070[\s_-]*ti/i.test(o.name));
  const gpu =
    matches.length === 1 ? matches[0] : gpus.length === 1 ? gpus[0] : null;
  for (const o of outputs) {
    const port = portOf(o);
    if (!port && o !== gpu) continue;
    if (!Number.isInteger(o.n) || o.n < 1 || o.n > 2048) continue;
    const slot = port ? "hub" + port : "auraGpu";
    const assigned = ds.filter((d) => d.out === o.key);
    // Never replace an existing split or attach a second component to an occupied address.
    if (assigned.length > 1) continue;
    let d = assigned[0] || ds.find((d) => d.pcSlot === slot && !d.manual);
    if (!d && !port) {
      const candidates = ds.filter(
        (p) => p.kind === "gpu" && !p.out && !p.manual,
      );
      if (candidates.length === 1) d = candidates[0];
    }
    if (!d && port) {
      const candidates = ds.filter(
        (p) =>
          p.kind === "strip" && !p.out && !p.manual && p.n === o.n && !p.obj,
      );
      if (
        candidates.length === 1 &&
        outputs.filter((v) => portOf(v) && v.n === o.n).length === 1
      )
        d = candidates[0];
      else if (!ds.some((p) => p.pcSlot === slot) && ds.length < 180) {
        d = part(
          "strip",
          "Razer ARGB · Port " + port,
          -325 - 28 * (port - 1),
          0,
          8,
          { n: o.n, rz: 90 },
        );
        ds.push(d);
      }
    }
    if (
      !d ||
      d.start !== 0 ||
      Object.keys(d.remap).length ||
      Object.keys(d.offsets || {}).length
    )
      continue;
    if (d.manual && !(o === gpu && d.out === o.key && d.n > o.n)) continue;
    if (port ? d.kind !== "strip" : d.kind !== "gpu") continue;
    if (d.out === o.key && d.n === o.n && d.pcSlot === slot) continue;
    if (d.out && d.out !== o.key) {
      for (const p of s.profiles)
        for (const layer of p.layers)
          if (layer.outputKey === d.out) layer.outputKey = o.key;
    }
    fitCount(s, d, o.n);
    d.out = o.key;
    d.pcSlot = slot;
    changed = true;
  }
  return changed;
}

export const matOutput = (o) =>
  o.vendor === 0 && o.index === 2 && !o.key.startsWith("usb-") && o.n === 15;
export function ensureMat(s, restore = false) {
  let d = s.devices.find((d) => d.kind === "mat");
  if (!restore && s.matAdded) return d;
  s.matAdded = true;
  if (
    !d &&
    s.devices.length < 180 &&
    s.devices.reduce((n, d) => n + d.n, 0) <= 23985
  ) {
    d = mouseMat(s.devices);
    s.devices.push(d);
  }
  if (d && restore) d.hidden = false;
  return d;
}
export function linkMat(s, outputs) {
  const o = outputs.find(matOutput);
  if (!o || s.devices.some((d) => d.out === o.key)) return false;
  const free = s.devices.filter(
    (d) => d.kind === "mat" && !d.manual && !d.out && !d.start,
  );
  if (free.length !== 1) return false;
  const d = free[0];
  if (s.devices.reduce((n, p) => n + p.n, 0) - d.n + o.n > 24000) return false;
  fitCount(s, d, o.n);
  d.out = o.key;
  return true;
}
