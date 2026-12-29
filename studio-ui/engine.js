import {processPixel} from "./creative.js";
import {motionPixel} from "./motion.js";
import { envelope } from "./envelope.js";
import { sample } from "./ramp.js";
import { shows, isShow, showPixel } from "./showcase.js";
import { routing, eqLevel } from "./mixer.js";
export const names =
  "Solid|Breathe|Cycle|Rainbow|Comet|Ripple|Aurora|Wildfire|Ocean|Plasma|Neon rain|Starlight|Lava|Ice cave|Sunset|Radar|Pinwheel|Heartbeat|Candy|Toxic fog|Eclipse|Vortex|Twin tails|Glacier|Galaxy Wave|Firestorm|Ice Flow|Red Pulse|Neon Circuit|Lightning|Gradient|Fan spin|Sparks|3D sphere|Audio meter|Key pulse|Mouse pulse|CPU heat|GPU heat|Screen sync|Custom wave"
    .split("|")
    .concat(shows.map((item) => item[0]),["Lightning Storm","Liquid Metal","Black Hole","Electric Current","Northern Lights","Particle Physics","Soundwave Impact","Meteor Shower · Trails","Fire and Ice","Neon Circuit · Path","Matrix Digital Rain","Plasma Ball","Ocean Simulation","Portal","Chain Reaction","Lava Lamp","DNA Helix","Fireworks","Equaliser Tunnel","Cyberpunk City","Heartbeat Synchronisation","Gravity Well"]);
export const types = {
  fan: [118, 118, 22],
  pump: [94, 94, 16],
  ram: [20, 138, 10],
  gpu: [342, 63, 16],
  strip: [320, 16, 32],
  panel: [146, 104, 36],
  keyboard: [644, 342, 0],
  mouse: [121, 190, 13],
  mat: [272, 232, 15],
  ring: [118, 118, 20],
};
export const id = () => Math.random().toString(36).slice(2, 11);
export const clamp = (n, a = 0, b = 1) => Math.max(a, Math.min(b, n));
export function part(kind, name, x, y, z = 0, extra = {}) {
  let [w, h, n] = types[kind];
  return {
    kind,
    id: id(),
    name,
    x,
    y,
    z,
    w,
    h,
    n,
    rx: 0,
    ry: 0,
    rz: 0,
    lock: false,
    off: false,
    out: "",
    start: 0,
    reverse: false,
    remap: {},
    ...extra,
  };
}
export function layer(mode = 24, name = names[mode], target = null) {
  return {
    id: id(),
    name,
    mode,
    target,
    on: true,
    alpha: 100,
    blend: "Normal",
    a: "#ff2548",
    b: "#6535ff",
    angle: 0,
    origin: 50,
    speed: 26,
    brightness: 85,
    reverse: false,
    density: 100,
  };
}
export function mouseMat(devices) {
  const mouse = devices.find((d) => d.kind === "mouse");
  return part(
    "mat",
    "Mouse mat",
    (mouse?.x ?? 323) + 50,
    mouse?.y ?? 385,
    (mouse?.z ?? 50) - 30,
  );
}
// Screen-space outline, clockwise from the upper left. LED addresses can be remapped.
export function matPoint(w, h, r) {
  const inset = Math.min(5, w / 6, h / 6);
  const x = r < 1 ? r - 0.5 : r < 2 ? 0.5 : r < 3 ? 2.5 - r : -0.5;
  const y = r < 1 ? -0.5 : r < 2 ? r - 1.5 : r < 3 ? 0.5 : 3.5 - r;
  return [x * (w - 2 * inset), y * (h - 2 * inset)];
}
export function defaults() {
  const devices = [
    ...[0, 1, 2].map((i) =>
      part("fan", "Front " + (i + 1), 216, -148 + i * 128, 0),
    ),
    part("fan", "Top 1", -100, -164),
    part("fan", "Top 2", 28, -164),
    part("fan", "Rear intake", -199, -26),
    part("pump", "CPU pump", -63, -21, 18),
    ...[0, 1, 2, 3].map((i) =>
      part("ram", "DIMM " + (i + 1), 20 + i * 29, -21, 12),
    ),
    part("gpu", "ROG Strix 4070 Ti", -54, 103, 45),
    part("keyboard", "Huntsman V2", -95, 422, 50),
    part("mouse", "Basilisk V3 Pro", 323, 385, 50),
  ];
  devices.push(mouseMat(devices));
  let profiles = ["Galaxy Wave", "Crimson", "Ice Flow"].map((name, i) => ({
    name,
    layers: [layer([24, 27, 26][i])],
    exe: "",
  }));
  return {
    schema: 1,
    matAdded: true,
    devices,
    groups: {},
    zones: [],
    profiles,
    slot: 0,
    on: true,
    presets: [],
    settings: {
      snap: true,
      grid: 8,
      gap: 10,
      transition: 400,
      fps: 20,
      case: true,
      glass: false,
      extended: true,
      autoModel: true,
      keyboard: "Analog",
      vendors: [false, false, false],
      usb: false,
      counts: Array(6).fill(null),
      retry: true,
      hotkey: false,
      minTray: true,
      closeTray: true,
      startMin: false,
      auto: false,
      startup: false,
      updates: false,
      channel: "stable",
    },
  };
}
// Screen positions are in schematic units, addresses are row-major SDK offsets.
export function keys(extended, raw = false) {
  let out = [],
    u = 26.7;
  const add = (name, x, y, w, h, idx) =>
    out.push({ name, x: x - 322, y: y - 171, w, h, idx });
  function row(r, x, y, labels, cols, widths = [], heights = []) {
    labels.split(" ").forEach((name, j) => {
      let w = widths[j] || 1,
        h = heights[j] || 1,
        c = Array.isArray(cols) ? cols[j] : cols + j;
      add(
        name,
        x + (w * u) / 2,
        y + (h * u) / 2,
        w * u - 2.2,
        h * u - 2.2,
        extended ? (r + 1) * 24 + c + 1 : r * 22 + c,
      );
      x += w * u;
    });
  }
  row(0, 19, 22, "Esc", 1);
  for (let i = 0; i < 3; i++)
    row(
      0,
      72 + i * 119,
      22,
      [1, 2, 3, 4].map((n) => "F" + (n + 4 * i)).join(" "),
      3 + 4 * i,
    );
  row(0, 426, 22, "Prt Scr Pse", 15);
  row(0, 515, 22, "◀ Ⅱ ▶ Vol", 18);
  row(1, 19, 57, "~ 1 2 3 4 5 6 7 8 9 0 - = ⌫", 1, [...Array(13).fill(1), 2]);
  row(2, 19, 84, "Tab Q W E R T Y U I O P [ ] \\", 1, [
    1.5,
    ...Array(12).fill(1),
    1.5,
  ]);
  row(
    3,
    19,
    111,
    "Caps A S D F G H J K L ; ' Enter",
    [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14],
    [1.75, ...Array(11).fill(1), 2.25],
  );
  row(
    4,
    19,
    138,
    "Shift Z X C V B N M , . / Shift",
    [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14],
    [2.25, ...Array(10).fill(1), 2.75],
  );
  row(
    5,
    19,
    165,
    "Ctrl Win Alt Space Alt Fn ≡ Ctrl",
    [1, 2, 3, 7, 11, 12, 13, 14],
    [1.25, 1.25, 1.25, 6.25, 1.25, 1.25, 1.25, 1.25],
  );
  row(1, 426, 57, "Ins Home Pg↑", 15);
  row(2, 426, 84, "Del End Pg↓", 15);
  row(4, 426 + u, 138, "↑", 16);
  row(5, 426, 165, "← ↓ →", 15);
  row(1, 515, 57, "Num / * -", 18);
  row(2, 515, 84, "7 8 9 +", 18, [], [1, 1, 1, 2]);
  row(3, 515, 111, "4 5 6", 18);
  row(4, 515, 138, "1 2 3 Ent", 18, [], [1, 1, 1, 2]);
  row(5, 515, 165, "0 .", [19, 20], [2, 1]);
  if (extended && !raw) {
    // Group virtual perimeter cells by the segment divisions visible in the supplied photo.
    // The address grouping is a starting point, editable in raw grid mode.
    const edge = (name, x, y, w, h, addresses) => {
      add(name, x, y, w, h, addresses[0]);
      out.at(-1).extra = addresses.slice(1);
    };
    const cells = (a, b) => Array.from({ length: b - a }, (_, i) => a + i);
    edge("Top left", 37, 3, 70, 5, cells(0, 12));
    edge("Top right", 607, 3, 70, 5, cells(12, 24));
    const sides = [5, 55, 91, 126, 161, 210, 261, 289, 337];
    for (let j = 0; j < 8; j++)
      for (let side of [0, 1]) {
        let addr =
          j < 6
            ? (j + 1) * 24 + (side ? 23 : 0)
            : side
              ? 191 - (j - 6)
              : 168 + (j - 6);
        edge(
          (j < 5 ? "Edge " : "Rest ") +
            (side ? "R" : "L") +
            (j < 5 ? j + 1 : j - 4),
          side ? 641 : 3,
          (sides[j] + sides[j + 1]) / 2,
          5,
          sides[j + 1] - sides[j] - 2,
          [addr],
        );
      }
    const breaks = [
      2, 72, 112, 154, 195, 237, 279, 322, 364, 406, 448, 490, 532, 572, 642,
    ];
    for (let j = 0; j < 14; j++)
      edge(
        "Wrist " + (j + 1),
        (breaks[j + 1] + breaks[j]) / 2,
        339,
        breaks[j + 1] - breaks[j] - 2,
        5,
        cells(
          170 + Math.round((j * 20) / 14),
          170 + Math.round(((j + 1) * 20) / 14),
        ),
      );
  } else if (extended) {
    for (let j = 0; j < 24; j++) {
      add("Top " + (j + 1), 11 + j * 27, 3, 25, 5, j);
      add("Wrist " + (j + 1), 11 + j * 27, 339, 25, 5, 168 + j);
    }
    for (let j = 1; j <= 6; j++) {
      for (let k of [0, 23])
        add(
          (j <= 4 ? "Edge " : "Rest ") + (k ? "R" : "L") + j,
          k ? 641 : 3,
          [0, 29, 80, 131, 182, 239, 303][j],
          5,
          j <= 4 ? 48 : 60,
          j * 24 + k,
        );
    }
  }
  return out;
}
export function points(d, ext, raw = false) {
  let { kind: k, w, h, n } = d;
  let arr;
  if (k === "keyboard")
    arr = keys(ext, raw).map((p) => ({
      ...p,
      x: (p.x * w) / 644,
      y: (p.y * h) / 342,
      w: (p.w * w) / 644,
      h: (p.h * h) / 342,
    }));
  else if (k === "mouse")
    arr = [
      [0, -51, 17, "Wheel"],
      [5, 58, 52, "Logo"],
      [-49, -40, 14],
      [-55, -12, 21],
      [-55, 15, 28],
      [-48, 44, 35],
      [-32, 73, 42],
      [0, 89, 59],
      [34, 73, 48],
      [51, 44, 41],
      [55, 15, 34],
      [55, -13, 27],
      [50, -42, 20],
    ].map(([x, y, idx, label], i) => ({
      x: (x * w) / 121,
      y: (y * h) / 190,
      idx,
      w: i === 1 ? 29 : 9,
      h: i === 1 ? 29 : i === 0 ? 34 : 14,
      name: label || "Edge " + (i - 1),
    }));
  else
    arr = Array.from({ length: n }, (_, i) => {
      const f = i / n,
        a = Math.PI * 2 * f,
        t = i / Math.max(1, n - 1) - 0.5,
        cols = Math.ceil(Math.sqrt((n * w) / h)),
        r = (4 * (i + 0.5)) / n;
      let x = 0,
        y = 0;
      if (k === "ram") y = t * 0.89;
      else if (k === "strip" || k === "gpu") {
        x = t * 0.94;
        y = k === "gpu" ? 0.34 : 0;
      } else if (k === "panel") {
        x = ((i % cols) + 0.5) / cols - 0.5;
        y = (Math.floor(i / cols) + 0.5) / Math.ceil(n / cols) - 0.5;
      } else if (k === "mat") {
        const [mx, my] = matPoint(w, h, r);
        x = mx / w;
        y = my / h;
      } else {
        x = 0.425 * Math.sin(a);
        y = -0.425 * Math.cos(a);
      }
      let size =
        k === "gpu"
          ? (w * 0.86) / n
          : k === "strip"
            ? Math.min(12, (w * 0.88) / n)
            : k === "ram"
              ? w * 0.62
              : Math.min(10, (w * 2.35) / n);
      return {
        x: x * w,
        y: y * h,
        w: Math.max(2, size),
        h:
          k === "gpu"
            ? 5
            : k === "ram"
              ? Math.max(2, (h * 0.76) / n)
              : Math.min(11, Math.max(3, size)),
        idx: i,
        name: "LED " + (i + 1),
      };
    });
  return arr.map((p, i) => ({
    ...p,
    x: p.x + (d.offsets?.[i]?.[0] || 0),
    y: p.y + (d.offsets?.[i]?.[1] || 0),
    extra: (d.reverse ? arr[arr.length - 1 - i] : p).extra,
    idx: d.remap[i] ?? (d.reverse ? arr[arr.length - 1 - i].idx : p.idx),
    i,
    key: d.id + ":" + i,
  }));
}
export function snap(ds, ids, dx, dy, opt, zoom) {
  const moving = ds.filter((d) => ids.has(d.id)),
    others = ds.filter((d) => !ids.has(d.id)),
    guides = [];
  function axis(k, delta) {
    const size = (d) =>
      d[(k === "x") !== (Math.abs(d.rz % 180) === 90) ? "w" : "h"];
    let best = 9 / zoom,
      fix = 0,
      guide;
    for (let d of moving)
      for (let o of others) {
        const a = size(d) / 2,
          b = size(o) / 2;
        function check(target, g) {
          let e = target - d[k] - delta;
          if (Math.abs(e) < best) {
            best = Math.abs(e);
            fix = e;
            guide = g;
          }
        }
        check(o[k], o[k]);
        for (let sign of [-1, 1]) {
          check(o[k] + sign * (b - a), o[k] + sign * b);
          check(o[k] + sign * (b + a + opt.gap), o[k] + sign * b);
        }
        if (d.kind === "fan" && o.kind === "fan")
          for (let other of others) {
            const j = k === "x" ? "y" : "x";
            if (
              other.kind === "fan" &&
              other !== o &&
              Math.abs(o[j] - other[j]) < 4 &&
              Math.abs(o[k] - other[k]) >= a + b - 2
            ) {
              let to = 2 * o[k] - other[k];
              check(to, to);
            }
          }
      }
    if (guide !== undefined) guides.push([k, guide]);
    else if (opt.grid) {
      let a = moving[0][k] + delta;
      fix = Math.round(a / opt.grid) * opt.grid - a;
    }
    return delta + fix;
  }
  return [axis("x", dx), axis("y", dy), guides];
}
const wave = (a) => 0.5 + 0.5 * Math.cos(2 * Math.PI * a),
  trail = (a) => (1 - (a - Math.floor(a))) ** 6;
const hue = (h) =>
  [0, 4, 2].map(
    (x) => 255 * clamp(Math.abs((((h - Math.floor(h)) * 6 + x) % 6) - 3) - 1),
  );
export const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
// Legacy origin 50% corresponded to (0,180,0) in layout coordinates.
export function layerCentre(l) {
  return l.centre ?? [(l.origin - 50) * 8.5, 180, 0];
}
const fract = (x) => x - Math.floor(x);
// Follow each effect's original motion or intensity independently of its colour.
// Existing projects retain the original renderer until a colour is edited.
function tone(mode, p, x, y, z, r, a, cloud, seed, v, m, b) {
  switch (mode) {
    case 0:
    case 30:
      return clamp(x);
    case 1:
    case 17:
    case 20:
    case 32:
    case 35:
    case 36:
      return b;
    case 2:
      return fract(p);
    case 3:
    case 4:
      return fract(p - x);
    case 5:
      return fract(p - 2 * x);
    case 6:
    case 7:
    case 12:
    case 13:
    case 19:
    case 25:
      return cloud;
    case 8:
      return wave(x + p);
    case 9:
      return fract(cloud + wave(r * 3 - p) + p * 0.3);
    case 10:
      return fract(p - y + Math.sin(Math.floor(x * 35)));
    case 11:
      return wave(seed + p * 0.7);
    case 14:
      return clamp(y + 0.18 * wave(p + x));
    case 15:
      return fract(p - a);
    case 16:
      return fract(a * 4 - p);
    case 18:
      return wave(6 * (x + y) - p);
    case 21:
      return fract(a + 3 * r - p);
    case 22:
      return Math.min(fract(p - x), fract(p + x));
    case 23:
      return wave(p + y);
    case 24:
      return fract(x * 0.85 + y * 0.45 + z - p);
    case 26:
      return wave(x + y - p);
    case 27:
      return fract(p - x * 0.7);
    case 28:
      return wave(x * 2 - p);
    case 29:
      return wave(p * 2 - x * 0.3 - y * 0.2) ** 12;
    case 31:
      return fract(p - v.local);
    case 33:
      return fract(r - p);
    case 37:
    case 38:
      return clamp(((m.temp?.[mode === 37 ? "cpu" : "gpu"] ?? 30) - 30) / 60);
    case 39:
      return Math.max(...(m.screen || [0])) / 255;
    case 40:
      return wave(x + y * 0.2 + z - p);
    default:
      return 0;
  }
}
export function fx(l, t, v, m) {
  if (isShow(l.mode)) return showPixel(l, t, v);
  let p = t * (0.05 + l.speed * 0.007) * (l.reverse ? -1 : 1),
    ang = (l.angle * Math.PI) / 180,
    dx = v.x - (l.centre ? 0.5 + l.centre[0] / 850 : l.origin / 100),
    dy = l.centre ? (v.y * 840 - 240 - l.centre[1]) / 850 : v.y - 0.5;
  let x = 0.5 + ((dx * Math.cos(ang) + dy * Math.sin(ang)) * l.density) / 100,
    y = 0.5 + ((-dx * Math.sin(ang) + dy * Math.cos(ang)) * l.density) / 100,
    z = l.centre
      ? ((((v.z - l.centre[2] / 500) * 5) / 8.5) * l.density) / 100
      : v.z / 3;
  if(l.mode>=56)return motionPixel(l,t,v,m,x,y,z);
  let r = Math.hypot(x - 0.5, y - 0.5, z),
    a = Math.atan2(y - 0.5, x - 0.5) / (Math.PI * 2);
  if (l.radial && ![15, 16, 20, 21, 33].includes(l.mode)) {
    // Concentric versions of directional patterns, including audio backdrops.
    x = 0.5 + r;
    y = 0.5 + r;
    z = 0;
  }
  let seed =
      Math.sin(Math.floor(x * 73) * 13.7 + Math.floor(y * 42) * 23.1) * 19,
    cloud = wave(x * 1.5 + p + 0.42 * wave(y + p * 0.7)),
    b = 1,
    c = l.c1;
  switch (l.mode) {
    case 1:
      b = 0.05 + 0.95 * wave(p);
      break;
    case 2:
      c = hue(p);
      break;
    case 3:
      c = hue(p - x);
      break;
    case 4:
      b = 0.04 + 0.96 * trail(p - x);
      break;
    case 5:
      b = 0.06 + 0.94 * wave(p - 2 * x);
      break;
    case 6:
      c = hue(0.38 + 0.39 * cloud);
      b = 0.32 + 0.68 * wave(y + cloud - p);
      break;
    case 7:
      c = hue(0.012 + 0.12 * cloud);
      b = 0.18 + 0.82 * wave(2 * y + p * 2 + seed * 0.024);
      break;
    case 8:
      c = hue(0.48 + 0.17 * wave(x + p));
      b = 0.3 + 0.7 * wave(y * 3 + cloud - p);
      break;
    case 9:
      c = hue(cloud + wave(r * 3 - p) + p * 0.3);
      b = 0.86;
      break;
    case 10:
      c = [25, 255, 115];
      b = 0.035 + 0.965 * trail(p - y + Math.sin(Math.floor(x * 35)));
      break;
    case 11:
      c = [180, 211, 255];
      b = 0.04 + 0.96 * wave(seed + p * 0.7) ** 16;
      break;
    case 12:
      c = [255, cloud * 60, 12];
      b = 0.1 + 0.9 * cloud ** 3;
      break;
    case 13:
      c = [120 + 135 * cloud, 220, 255];
      b = 0.2 + 0.8 * wave(seed + p);
      break;
    case 14:
      c = hue(0.78 + 0.32 * y + 0.06 * wave(p + x));
      b = 0.96;
      break;
    case 15:
      c = [35, 255, 138];
      b = 0.055 + 0.945 * trail(p - a);
      break;
    case 16:
      c = hue(a * 4 - p);
      b = 0.36 + 0.64 * wave(a * 4 + 6 * r - 2 * p);
      break;
    case 17:
      b = 0.08 + 0.92 * Math.max(wave(p) ** 24, 0.7 * wave(p - 0.18) ** 30);
      break;
    case 18:
      c = [
        255,
        48 + 180 * wave(6 * (x + y) - p),
        125 + 124 * wave(6 * (x + y) - p),
      ];
      break;
    case 19:
      c = hue(0.21 + 0.14 * cloud);
      b = 0.14 + 0.86 * wave(x - cloud + y - p);
      break;
    case 20:
      b = 0.04 + 0.96 * wave(r * 2 - p) ** 7;
      break;
    case 21:
      c = hue(a + 3 * r - p);
      b = 0.3 + 0.7 * wave(a * 2 + 6 * r - 2 * p);
      break;
    case 22:
      b = 0.05 + 0.95 * Math.max(trail(p - x), trail(p + x));
      break;
    case 23:
      c = hue(0.52 + 0.13 * wave(p + y));
      b = 0.18 + 0.82 * wave(5 * x - y + p) ** 4;
      break;
    case 24:
      c = hue(x * 0.85 + y * 0.45 + z - p);
      b = 0.75 + 0.25 * wave(x + y - p);
      break;
    case 25:
      c = hue(0.015 + 0.1 * cloud);
      b = 0.22 + 0.78 * wave(y * 2 - p * 2 + cloud) ** 2;
      break;
    case 26:
      c = hue(0.49 + 0.13 * wave(x + y - p));
      b = 0.4 + 0.6 * wave(x * 2 + y - p);
      break;
    case 27:
      c = [255, 12, 35];
      b = 0.12 + 0.88 * wave(p - x * 0.7 - y * 0.3);
      break;
    case 28:
      c = hue(wave(x * 2 - p) > 0.5 ? 0.48 : 0.78);
      b = 0.18 + 0.82 * trail(p - x - y * 0.6);
      break;
    case 29: {
      let q = wave(p * 2 - x * 0.3 - y * 0.2) ** 12;
      c = [35 + 220 * q, 45 + 210 * q, 130 + 125 * q];
      b = 0.25 + 0.75 * q;
      break;
    }
    case 30:
    case 40: {
      let f = l.mode === 30 ? clamp(x) : wave(x + y * 0.2 + z - p);
      c = c.map((v, i) => v + (l.c2[i] - v) * f);
      break;
    }
    case 31:
      b = 0.08 + 0.92 * trail(p - v.local);
      break;
    case 32:
      b = 0.02 + 0.98 * wave(seed + p * (1 + v.local)) ** 30;
      break;
    case 33:
      c = hue(r - p);
      b = 0.08 + 0.92 * wave(2 * r - p) ** 5;
      break;
    case 34: {
      if (!l.audio) return [0, 0, 0];
      const { cfg, bars, mix, beat, random } = l.audio;
      const route = routing(v.d);
      const background = fx(l.base, t, v, m);
      const floor = cfg.floor / 100;
      const amount =
        route === "treble"
          ? eqLevel(bars, v.eq)
          : route === "bass"
            ? bars[0]
            : 0;
      const lit = background.map(
        (n) => (n * (floor + (1 - floor) * amount) * l.brightness) / 100,
      );
      if (route !== "bass" || mix === 0) return lit;
      let impact;
      switch (cfg.flashMode) {
        case "random":
          impact = l.ramp ? sample(l.ramp, random) : hue(random);
          break;
        case "white":
          impact = l.ramp ? sample(l.ramp, 1) : [255, 255, 255];
          break;
        case "rainbow":
          impact = l.ramp
            ? sample(l.ramp, fract(v.local + beat * 0.18))
            : hue(v.local + beat * 0.18);
          break;
        case "complement":
          impact = background.map((n) => 255 - n);
          break;
        default: {
          const count =
            cfg.flashMode === "palette"
              ? 3
              : cfg.flashMode === "alternate"
                ? 2
                : 1;
          impact = rgb(cfg[["hitA", "hitB", "hitC"][beat % count]]);
        }
      }
      return lit.map(
        (n, i) => n * (1 - mix) + (impact[i] * mix * l.brightness) / 100,
      );
    }
    case 35:
    case 36:
      b = clamp(
        1 - (t - (l.mode === 35 ? m.keyT : m.mouseT)) * (0.7 + l.speed / 40),
      );
      break;
    case 37:
    case 38: {
      let temp = m.temp?.[l.mode === 37 ? "cpu" : "gpu"];
      if (temp == null) b = 0;
      else c = hue(0.58 * (1 - clamp((temp - 30) / 60)));
      break;
    }
    case 39:
      c = m.screen || [0, 0, 0];
      break;
  }
  if (l.ramp) {
    const u = tone(l.mode, p, x, y, z, r, a, cloud, seed, v, m, b);
    c = sample(l.ramp, u);
    if (l.mode === 39 && !u) b = 0;
  }
  b = envelope(l, b);
  return c.map((n) => (n * b * l.brightness) / 100);
}
export function compose(ls, t, pt, m) {
  let result = [0, 0, 0];
  for (const l of ls) {
    if (!l.on || (l.mask && !l.mask.has(pt.key))) continue;
    let c = fx(l, t*(l.rate??1), pt, m);
    if(l.nodes?.length||l.bitmap)c=processPixel(l,pt,c,t,m);
    const softness=l.soft?Math.min(1,Math.max(...c)/100):1;
    // Ignore only pixels that round to black in the 8-bit LED frame.
    if (l.transparentBlack !== false && c[0] < 0.5 && c[1] < 0.5 && c[2] < 0.5) continue;
    for (let j = 0; j < 3; j++) {
      let a = result[j],
        b = c[j];
      if (l.blend === "Add") b = Math.min(255, a + b);
      if (l.blend === "Multiply") b = (a * b) / 255;
      if (l.blend === "Screen") b = 255 - ((255 - a) * (255 - b)) / 255;
      result[j] = a + ((b - a) * l.alpha * softness) / 100;
    }
  }
  return result;
}
