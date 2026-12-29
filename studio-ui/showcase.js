import { envelope } from "./envelope.js";
import { sample, rainbow } from "./ramp.js";
// IDs 0–40 are persisted in profiles and Stream Deck assignments.
export const firstShow = 41;
export const shows = [
  [
    "Spin & Rain",
    "Each lap paints over the last colour. Drops leave the same trail on RAM and keys.",
    "neon",
  ],
  [
    "Twin Collision",
    "Two trails race in opposite directions. Their colours mix into a bright spark where they meet.",
    "icefire",
  ],
  [
    "Prism Blades",
    "Three rotating blades split the colour wheel. Neighbouring fans spin in opposite directions.",
    "prism",
  ],
  [
    "Reactor Charge",
    "Rings and memory fill one LED at a time, then release a wave of light.",
    "ember",
  ],
  [
    "Aurora Silk",
    "Two flowing bands of colour fold around each ring and drift across the keys.",
    "lagoon",
  ],
  [
    "Pulse Relay",
    "A pulse runs from one fan to the next, through the pump and out across the rest of the setup.",
    "synth",
  ],
  [
    "Rainbow Reactor Charge",
    "A full spectrum fills each ring and memory stick, then a bright pulse sweeps back.",
    "rainbow",
  ],
  [
    "Solar Flare",
    "Waves radiate from the first pump in your 3D layout. Without a pump they start at the case centre.",
    "solar",
  ],
  [
    "Liquid Neon",
    "A crest of light rises and falls inside each fan. The RAM sticks and keys fill with it.",
    "reef",
  ],
  [
    "Meteor Shower",
    "Twin streaks slide down each fan. Smaller trails fall through the keyboard and RAM.",
    "cosmos",
  ],
  [
    "Double Helix",
    "Two coloured strands twist around each other and cross in a bright highlight.",
    "helix",
  ],
  [
    "Pixel Stack",
    "Blocks drop into place around the rings and pile up on RAM before draining away.",
    "prism",
  ],
  [
    "Laser Grid",
    "Two beams sweep across the fans and keys, tracing a bright point wherever they cross.",
    "laser",
  ],
  [
    "Fireflies",
    "Individual LEDs glow and fade on their own rhythms, with gold and mint highlights.",
    "grove",
  ],
  [
    "Kaleidoscope",
    "Mirrored colours unfold into petals around the fans and concentric bands on the keyboard.",
    "jewel",
  ],
];
export const isShow = (mode) =>
  Number.isInteger(mode) &&
  mode >= firstShow &&
  mode < firstShow + shows.length;
export const palettes = {
  solar: ["#ff173d", "#ff9224", "#ffda52", "#ff2b70", "#7630ff"],
  reef: ["#2011ae", "#1168ff", "#00f8ff", "#19ffad"],
  cosmos: ["#18eaff", "#8c44ff", "#ff1680", "#ff9f56"],
  helix: ["#ff006c", "#ff429b", "#7c37ff", "#00f5ff"],
  laser: ["#ff1941", "#ff6700", "#25fbb1", "#00bfff"],
  grove: ["#05cc76", "#82ff46", "#ffdd22", "#ff7807"],
  jewel: ["#ac19ff", "#ff1975", "#ff9e2d", "#00efe6", "#3755ff", "#ab22ff"],
  rainbow,
  neon: [
    "#00f5ff",
    "#ff147f",
    "#9aff22",
    "#9740ff",
    "#ff920d",
    "#008dff",
    "#ff2538",
    "#00ff9e",
  ],
  icefire: ["#0adfff", "#ff4112", "#396bff", "#ffae22"],
  prism: ["#ff1763", "#ffbe11", "#26ff85", "#00caff", "#6b37ff", "#ff1cce"],
  ember: ["#ff2a11", "#ffad13", "#fd1458", "#ff6823"],
  lagoon: ["#1264ff", "#02ffc4", "#1edaff", "#953bff", "#ff52b2", "#364aff"],
  synth: ["#ff1587", "#16eaff", "#8942ff", "#ff633b"],
};
export const paletteOptions = [
  ["auto", "Effect default"],
  ["rainbow", "Rainbow"],
  ["neon", "Electric"],
  ["icefire", "Ice & fire"],
  ["prism", "Spectrum"],
  ["ember", "Ember"],
  ["lagoon", "Lagoon"],
  ["synth", "Synthwave"],
  ["solar", "Solar"],
  ["reef", "Reef"],
  ["cosmos", "Cosmos"],
  ["helix", "Helix"],
  ["laser", "Laser"],
  ["grove", "Grove"],
  ["jewel", "Jewel"],
  ["custom", "My two colours"],
];
const colours = Object.fromEntries(
  Object.entries(palettes).map(([key, hex]) => [
    key,
    hex.map((s) => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16))),
  ]),
);
const tau = 2 * Math.PI;
function paint(p, r, x) {
  if (r) return sample(r, x);
  const f = x * (p.length - 1),
    i = Math.floor(f);
  return lerp(p[i], p[Math.min(i + 1, p.length - 1)], f - i);
}
const spectrum = colours.rainbow.slice(0, -1);
const wrap = (x) => x - Math.floor(x);
const wave = (x) => 0.5 + 0.5 * Math.cos(2 * Math.PI * x);
const unit = (x) => Math.min(1, Math.max(0, x));
const defaultWhite = [255, 255, 255];
const lerp = (a, b, t) => [
  a[0] + (b[0] - a[0]) * t,
  a[1] + (b[1] - a[1]) * t,
  a[2] + (b[2] - a[2]) * t,
];
const index = (i, n) => ((i % n) + n) % n;
function gradient(p, t) {
  const x = wrap(t) * p.length,
    i = Math.min(p.length - 1, Math.floor(x));
  return lerp(p[i], p[(i + 1) % p.length], x - i);
}
export function swatches(mode) {
  return palettes[shows[mode - firstShow][2]];
}
const circular = (k) => k === "fan" || k === "ring" || k === "pump";
// Recompute only on layout changes. Navigation, camera movement and wiring
// remaps must not change the local paths. Relay follows the component list.
export function showLayout(devices) {
  const order = [...devices].sort((a, b) => rank(a) - rank(b));
  function rank(d) {
    return d.kind === "fan" || d.kind === "ring"
      ? 0
      : d.kind === "pump"
        ? 1
        : 2;
  }
  const ordinal = new Map(),
    counts = new Map();
  for (const d of order) {
    const group = d.kind === "ram" ? "ram" : circular(d.kind) ? "ring" : d.kind;
    const n = counts.get(group) || 0;
    ordinal.set(d, n);
    counts.set(group, n + 1);
  }
  const indices = new Map(order.map((d, i) => [d, i]));
  const origin = devices.find((d) => d.kind === "pump") || { x: 0, y: 0, z: 0 };
  return (d, p, n, wx = d.x + p.x, wy = d.y + p.y, wz = d.z) => {
    const ram = d.kind === "ram",
      matrix = d.kind === "keyboard" || d.kind === "panel";
    const u = unit(0.5 + p.x / d.w),
      y = unit((0.5 + p.y / d.h) * (d.kind === "keyboard" ? 1.7 : 1));
    const lane = matrix ? Math.floor(u * 21) : ram ? ordinal.get(d) : 0;
    return {
      ram,
      matrix,
      slot: ordinal.get(d),
      loop: circular(d.kind) || d.kind === "mat",
      pump: d.kind === "pump",
      u,
      down:
        matrix || circular(d.kind) || d.kind === "mat" || d.kind === "mouse"
          ? y
          : (p.i + 0.5) / n,
      seed: wrap(
        Math.sin((p.i + 1) * 13.17 + (indices.get(d) + 1) * 119.71) * 13752.784,
      ),
      radius: Math.hypot(wx - origin.x, wy - origin.y, wz - origin.z),
      count: n,
      route: indices.get(d) / order.length,
      total: order.length,
      rain: matrix
        ? wrap(Math.sin((lane + 1) * 83.71) * 357.342)
        : ram
          ? wrap(lane * 0.381966)
          : 0,
      track: matrix ? u : p.i / n,
      height: matrix ? y * 0.94 : p.i / n,
    };
  };
}
// A smooth leading edge keeps a moving head visible between physical LEDs.
function comet(age, width, step) {
  const back = unit(1 - age / width);
  const front = unit(1 - (1 - age) / step);
  return Math.max(back * back, front * front);
}
export function showPixel(l, t, v) {
  const g = v.show;
  const n = g?.count || v.d?.n || 16;
  const slot = g?.slot || 0,
    matrix = !!g?.matrix,
    ram = !!g?.ram;
  const track = g?.track ?? v.local ?? 0;
  const cycle = t * (0.16 + 0.016 * l.speed);
  const rate = l.reverse ? -1 : 1;
  const section = l.mode - firstShow;
  const ramp = l.ramp,
    white = ramp?.accent || defaultWhite;
  const palette =
    ramp?.colours ??
    (section >= 7
      ? colours[shows[section][2]]
      : section === 6
        ? colours.rainbow
        : l.motionPalette === "custom"
          ? [l.c1, l.c2]
          : Object.hasOwn(colours, l.motionPalette)
            ? colours[l.motionPalette]
            : colours[shows[section][2]]);
  const step = Math.min(0.25, Math.max(0.023, 1.1 / (matrix ? 12 : n)));
  const length = 0.15 + 0.007 * (l.tailLength ?? 48);
  let c,
    light = 1;
  switch (section) {
    case 0: {
      // One turn is one absolute time interval for every LED in the ring.
      // RAM and keyboard lanes have different drop offsets, never a global scan.
      const falling = ram || matrix;
      const turn = cycle + (falling ? g.rain : l.stagger ? slot * 0.173 : 0);
      const width = Math.max(length, step * 2);
      // Reconstruct the last pass at each LED. Dropped frames and pausing the
      // preview cannot erase the previous lap or leak colours between profiles.
      const depth = matrix ? 0.94 : 1 - 1 / n;
      const distance = l.reverse ? depth - g?.height : g?.height;
      const age = falling
        ? wrap(turn) * (depth + width) - distance
        : wrap(turn - rate * track);
      const head = falling
        ? unit(1 - Math.abs(age) / (age < 0 ? Math.max(step, 0.145) : width)) **
          2
        : comet(age, width, step);
      const path = falling ? distance / (depth + width) : wrap(rate * track);
      const lap = Math.floor(turn - path + 1e-9);
      // Closed gradients repeat the first colour at 100%. Skip that duplicate in lap mode.
      const last = palette.at(-1),
        first = palette[0];
      const count =
        palette.length > 2 &&
        last[0] === first[0] &&
        last[1] === first[1] &&
        last[2] === first[2]
          ? palette.length - 1
          : palette.length;
      c =
        ramp && ramp.blend !== "steps"
          ? sample(ramp, wrap(path + lap * 0.381966))
          : palette[index(lap, count)];
      c = lerp(c, white, 0.42 * head ** 5);
      light = (falling ? 0.32 : 0.58) + (falling ? 0.68 : 0.42) * head;
      break;
    }
    case 1: {
      const pos = rate * (track + (matrix ? 0.14 * g.height : 0));
      const time = cycle * 0.85;
      const a = comet(wrap(time - pos), length, step);
      const b = comet(wrap(time + pos), length, step);
      const burst = wave(time * 2) ** 12 * wave(pos - time) ** 12;
      const mix = ramp
        ? lerp(
            sample(ramp, wrap(time - pos) * 0.5),
            sample(ramp, 1 - wrap(time + pos) * 0.5),
            (b + 0.01) / (a + b + 0.02),
          )
        : lerp(palette[0], palette[1], (b + 0.01) / (a + b + 0.02));
      c = lerp(mix, white, burst * 0.94);
      light = 0.045 + 0.955 * Math.max(a, b, burst);
      break;
    }
    case 2: {
      const blades = matrix || n >= 9 ? 3 : n >= 4 ? 2 : 1;
      const pos = track + (matrix ? g.height * 0.23 : 0);
      const spindle = pos - cycle * 0.58 * rate * (slot % 2 ? -1 : 1);
      const ridge = wave(blades * spindle);
      c = ramp
        ? sample(ramp, wrap(spindle + cycle * 0.13))
        : gradient(palette, spindle + cycle * 0.13);
      light = 0.09 + 0.91 * ridge ** 1.7;
      break;
    }
    case 6:
    case 3: {
      const time = cycle * 0.72,
        phase = wrap(time);
      const pos = matrix
        ? Math.abs(track - 0.5) * 1.92
        : ram
          ? 1 - (track + 0.5 / n)
          : track + 0.5 / n;
      const path = rate === 1 ? pos : 1 - pos;
      const charge = phase / 0.72,
        release = (phase - 0.72) / 0.28;
      const base = palette[index(Math.floor(time), palette.length)];
      const hot = palette[index(Math.floor(time) + 1, palette.length)];
      const edge = unit(1 - Math.abs(charge - path) * 6);
      const huePos = wrap(path + Math.floor(time) / 6);
      if (section === 6)
        c = ramp
          ? sample(ramp, huePos)
          : gradient(palette === colours.rainbow ? spectrum : palette, huePos);
      else
        c = ramp
          ? sample(ramp, Math.floor(time) % 2 ? 1 - path : path)
          : lerp(base, hot, path);
      if (phase < 0.72) {
        light =
          0.04 + 0.96 * unit((charge - path) * n + 1) * (0.43 + 0.57 * edge);
        c = lerp(c, white, 0.51 * edge);
      } else {
        const pulse = unit(1 - Math.abs(release * 1.6 - (1 - path)) / 0.42);
        c = lerp(c, white, 0.64 * pulse);
        light =
          0.04 +
          0.96 *
            unit(1.25 - release * (l.trueBlack === false ? 1.25 : 1.82)) *
            (0.45 + 0.55 * pulse);
      }
      break;
    }
    case 4: {
      const time = cycle * 0.39 * rate;
      const fold = track + 0.08 * slot + (matrix ? 0.25 * g.height : 0);
      const veil = fold + 0.22 * wave(fold * 2 + time) - time;
      c = ramp
        ? sample(ramp, wrap(veil + 0.17 * wave(time + fold)))
        : gradient(palette, veil + 0.17 * wave(time + fold));
      light = 0.24 + 0.76 * wave(2 * veil + time * 0.46) ** 0.8;
      break;
    }
    case 5: {
      // Overlap adjacent components so the rig stays illuminated between handoffs.
      const total = g?.total || 1,
        route = g?.route || 0;
      const time = cycle / Math.max(1, Math.sqrt(total) * 1.45);
      const path = route + (matrix ? g.height : track) / total;
      const age = wrap(time - rate * path);
      const glow = comet(age, Math.max(length * 0.7, (1 / total) * 0.65), 0.04);
      c = lerp(
        ramp
          ? sample(ramp, wrap(route - time * 0.7))
          : gradient(palette, route - time * 0.7),
        white,
        glow ** 6 * 0.55,
      );
      light = 0.1 + 0.9 * glow;
      break;
    }
    case 7: {
      // Arrival time is based on 3D distance, not the controller address.
      const delay = (g?.radius ?? track * 240) / 440;
      const t0 = cycle * 0.72 - rate * delay;
      const age = wrap(t0);
      const front = comet(age, 0.21 + 0.55 * length, 0.065);
      const echo = comet(wrap(t0 - 0.26), 0.18, 0.045);
      const glow = Math.max(front, echo * 0.54);
      c = paint(
        palette,
        ramp,
        wrap(0.15 + Math.floor(t0) * 0.317 + age * 0.66),
      );
      c = lerp(c, white, front ** 3 * 0.65);
      light = 0.06 + 0.94 * Math.sqrt(glow);
      break;
    }
    case 8: {
      // A horizontal surface moves across the LED's local height. The pump
      // leads the other reservoirs while the keyboard spans one wide pool.
      const time = cycle * 0.47 * rate;
      const x = g?.u ?? track,
        y = g?.down ?? track;
      const offset = g?.pump ? 0 : ram ? 0.08 * slot : 0.105 * slot + 0.12;
      const line =
        0.5 +
        0.69 * Math.sin(tau * (time - offset)) +
        0.105 * Math.sin(tau * (1.36 * x - time * 2.2 + offset));
      const depth = y - line;
      const foam = unit(1 - Math.abs(depth) / 0.145);
      c = paint(
        palette,
        ramp,
        unit(0.86 - 0.55 * depth + 0.09 * Math.sin(tau * (x + time))),
      );
      c = lerp(c, white, 0.66 * foam ** 2);
      light =
        0.045 +
        0.955 *
          Math.max(
            foam,
            unit(depth * 13) * (0.62 + 0.28 * wave(time + x * 0.35)),
          );
      break;
    }
    case 9: {
      // Project a pair of descending streaks onto the left/right arcs.
      const x = g?.u ?? track,
        y = g?.down ?? track;
      const lane =
        matrix || ram
          ? g.rain
          : wrap(0.227 * slot + (g?.loop && x > 0.5 ? 0.39 : 0));
      const distance = rate === 1 ? y : 1 - y;
      const time = cycle * (0.83 + lane * 0.38) + lane;
      const flight = 1.3 + length * 0.45;
      const age = wrap(time) * flight - distance;
      const streak =
        unit(1 - Math.abs(age) / (age < 0 ? 0.15 : 0.15 + length * 0.82)) **
        1.6;
      const second = unit(1 - Math.abs(age - 0.42) / 0.1);
      c = paint(
        palette,
        ramp,
        wrap(
          0.19 +
            lane * 0.53 +
            Math.floor(time) * 0.35 +
            Math.max(0, age) * 0.48,
        ),
      );
      c = lerp(c, white, 0.8 * streak ** 3);
      light = 0.055 + 0.945 * Math.max(streak, second * 0.42);
      break;
    }
    case 10: {
      // Adjacent DIMMs sample different columns of a shared pair of helices.
      const time = cycle * 0.67 * rate;
      const bend = wave((matrix ? track : slot * 0.135) + time);
      const u = matrix ? g.height : track;
      const distance = g?.loop ? wrap(u - time * 0.35) : u;
      const width = Math.max(0.1 + length * 0.22, step);
      const a = unit(1 - Math.abs(distance - bend) / width);
      const b = unit(1 - Math.abs(distance - (1 - bend)) / width);
      const twist = wrap(time * 0.23);
      c = lerp(
        paint(palette, ramp, 0.04 + 0.38 * wave(twist)),
        paint(palette, ramp, 0.58 + 0.38 * wave(twist)),
        b / (a + b + 0.0001),
      );
      c = lerp(c, white, Math.min(a, b) ** 2);
      light = 0.055 + 0.945 * Math.sqrt(Math.max(a, b));
      break;
    }
    case 11: {
      // Discrete blocks travel from the free end to the pile. When the
      // last block lands the structure drains, then starts again.
      const bins = matrix ? 6 : Math.max(1, Math.min(8, Math.ceil(n / 2)));
      const raw = ram || matrix ? 1 - (g?.down ?? track) : track;
      const path = rate === 1 ? raw : 1 - raw;
      const cell = Math.min(bins - 1, Math.floor(path * bins));
      const time =
        cycle * 0.33 + (matrix ? 0.14 * wave(track * 2) : slot * 0.052);
      const phase = wrap(time),
        progress = Math.min(1, phase / 0.73) * bins;
      const filled = Math.floor(progress);
      const falling = bins - 1 - (bins - 1 - filled) * wrap(progress) ** 2;
      const block = phase < 0.73 ? unit(1 - Math.abs(falling - cell)) : 0;
      const stacked = cell < filled && phase < 0.81 + 0.16 * (1 - cell / bins);
      c = paint(palette, ramp, unit(((stacked ? cell : filled) + 0.5) / bins));
      c = lerp(c, white, 0.58 * block);
      light = 0.045 + 0.955 * Math.max(stacked ? 0.78 : 0, block);
      break;
    }
    case 12: {
      // Two moving sheets of light trace chords across each ring and
      // intersect on the keyboard. Linear devices use opposing scans.
      const time = cycle * 0.55 * rate + slot * 0.072;
      const u = g?.u ?? track,
        y = g?.down ?? track;
      const hx = ram ? 1 - y : u;
      const width = 0.085 + 0.135 * length;
      const a = unit(
        1 - Math.abs(hx - (0.5 + 0.63 * Math.sin(tau * time))) / width,
      );
      const b = unit(
        1 -
          Math.abs(y - (0.5 + 0.63 * Math.sin(tau * (time * 0.71 + 0.22)))) /
            width,
      );
      c = lerp(
        paint(palette, ramp, 0.08 + 0.3 * wave(time * 0.38)),
        paint(palette, ramp, 0.62 + 0.3 * wave(time * 0.38)),
        b / (a + b + 0.0001),
      );
      c = lerp(c, white, Math.min(a, b));
      light = 0.06 + 0.94 * Math.sqrt(Math.max(a, b));
      break;
    }
    case 13: {
      // Stable per-pixel periods keep a captured frame repeatable in previews.
      const phase = g?.seed ?? wrap(track * 7.13 + 0.21);
      const time = cycle * rate * (0.41 + 0.31 * phase) + phase;
      const bloom = wave(time) ** (3 + phase * 4);
      const glint = wave(time * 2.0 + 0.09) ** 5;
      c = paint(
        palette,
        ramp,
        unit(0.1 + 0.72 * phase + 0.14 * wave(time * 0.27)),
      );
      c = lerp(c, white, bloom * glint * 0.63);
      light = 0.035 + 0.965 * bloom * (0.76 + 0.24 * glint);
      break;
    }
    case 14: {
      const time = cycle * rate * 0.295;
      const axis = matrix
        ? Math.hypot(track - 0.5, (g.height - 0.47) * 0.65)
        : track;
      const petals = n < 7 && !matrix ? 2 : 3;
      const fold = wave(petals * axis - time + slot * 0.08);
      const facet = wave(fold * 0.93 + time * 1.36);
      const split = wave(axis * petals * 2 + time * 0.54);
      c = paint(palette, ramp, unit(0.08 + 0.73 * facet + 0.19 * split));
      c = lerp(c, white, 0.41 * (split * facet) ** 4);
      light = 0.22 + 0.78 * (0.65 * fold + 0.35 * split);
      break;
    }
  }
  const gain = (envelope(l, light) * l.brightness) / 100;
  return [c[0] * gain, c[1] * gain, c[2] * gain];
}
