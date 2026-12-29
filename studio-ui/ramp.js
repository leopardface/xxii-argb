// Effect IDs are persisted on disk and addressed by Stream Deck. Only regroup the menu.
export const categories = [
  ["Creative Studio",[66,67,68,69,70,71,72,73,74,75,76,77]],
  ["Spatial effects",[56,57,58,59,60,61,62,63,64,65]],
  [
    "ARGB showcase",
    [48, 49, 50, 51, 52, 53, 54, 55, 41, 47, 44, 42, 43, 45, 46],
  ],
  ["Basics & gradients", [0, 1, 2, 30, 40]],
  ["Waves & motion", [3, 4, 5, 15, 16, 20, 21, 22, 24, 31, 33]],
  ["Nature & atmosphere", [6, 7, 8, 11, 12, 13, 14, 19, 23, 25, 26, 29]],
  ["Neon & pulses", [9, 10, 17, 18, 27, 28, 32]],
  ["Audio & input", [34, 35, 36]],
  ["PC sensors & screen", [37, 38, 39]],
];
export const rainbow = [
  "#ff0000",
  "#ffff00",
  "#00ff00",
  "#00ffff",
  "#0000ff",
  "#ff00ff",
  "#ff0000",
];
const autoColours = {
66:["#003b0e","#13ff4c","#ebfff5"],67:["#7b00fd","#ff34ad","#fffaff"],68:["#001363","#0072cf","#06ffdf","#ffffff"],
69:rainbow,70:["#1afeff","#ff0060"],71:["#370054","#e70857","#ffa902"],72:["#ff1679","#06fff6"],73:rainbow,74:rainbow,75:["#3928ff","#ff0082","#42e5ff"],76:["#ff0050","#fc3742"],77:["#4400ee","#fc32c3","#ffe9ff"],

  56:["#542cff","#5caaff","#ffffff"],57:["#162835","#9dabb9","#e0eeff","#ffffff"],
  58:["#6615d9","#ff4c16","#ffd09c","#880dff"],59:["#0f12ff","#00faff","#ffffff"],
  60:["#00ea90","#12ffc5","#00aaff","#974fff"],61:rainbow,62:["#ffffff","#ff127a","#6c0aff"],
  63:["#49faff","#6054ff","#ff3da4"],64:["#ff1900","#ff9700","#ffffff","#26cfff","#124aff"],65:rainbow,

  2: rainbow,
  3: rainbow,
  6: ["#00ff47", "#0040ff", "#9e00ff"],
  7: ["#ff1200", "#ffca00"],
  8: ["#00ffe0", "#001aff"],
  9: rainbow,
  10: ["#19ff73"],
  11: ["#b4d3ff"],
  12: ["#ff000c", "#ff3c0c"],
  13: ["#78dcff", "#ffdcff"],
  14: ["#ad00ff", "#ff0066", "#ff9900"],
  15: ["#23ff8a"],
  16: rainbow,
  18: ["#ff307d", "#ffe4f9"],
  19: ["#bdff00", "#00ff1a"],
  21: rainbow,
  23: ["#00e0ff", "#2400ff"],
  24: rainbow,
  25: ["#ff1700", "#ffb000"],
  26: ["#00fff0", "#0a00ff"],
  27: ["#ff0c23"],
  28: ["#ad00ff", "#00ffe0"],
  29: ["#232d82", "#ffffff"],
  33: rainbow,
  34: rainbow,
  37: ["#0085ff", "#00ff43", "#ffff00", "#ff0000"],
  38: ["#0085ff", "#00ff43", "#ffff00", "#ff0000"],
  39: ["#000000", "#ffffff"],
};
export function classicColours(l, mode) {
  return autoColours[mode] || ([30, 40].includes(mode) ? [l.a, l.b] : [l.a]);
}
export const hasAccent = (m) =>
  [41, 42, 44, 46, 47].includes(m) || (m >= 48 && m <= 55);
export const hexToRGB = (s) =>
  [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16));
export const rgbToHex = (c) =>
  "#" + c.map((n) => Math.round(n).toString(16).padStart(2, "0")).join("");
export function makeMap(colours, mode, source = "edited") {
  return {
    source,
    blend: mode === 41 ? "steps" : "linear",
    accent: "#ffffff",
    stops: colours.map((hex, i) => [
      Math.round((100 * i) / Math.max(1, colours.length - 1)),
      hex,
    ]),
  };
}
const validHex = (s) => typeof s === "string" && /^#[0-9a-f]{6}$/i.test(s);
export function validMaps(maps) {
  return (
    maps === undefined ||
    (!!maps &&
      typeof maps === "object" &&
      !Array.isArray(maps) &&
      Object.entries(maps).every(
        ([key, m]) =>
          /^(?:[0-9]|[1-3][0-9]|4[0-9]|5[0-9]|6[0-9]|7[0-7])$/.test(key) &&
          m &&
          typeof m.source === "string" &&
          /^[a-z]{1,20}$/.test(m.source) &&
          validHex(m.accent) &&
          ["steps", "linear", "smooth"].includes(m.blend) &&
          Array.isArray(m.stops) &&
          m.stops.length >= 1 &&
          m.stops.length <= 12 &&
          m.stops.every(
            (s, i) =>
              Array.isArray(s) &&
              s.length === 2 &&
              Number.isInteger(s[0]) &&
              s[0] >= 0 &&
              s[0] <= 100 &&
              (!i || s[0] > m.stops[i - 1][0]) &&
              validHex(s[1]),
          ),
      ))
  );
}
// Compile once per layer per frame, including when used as an audio backdrop.
export function compileMap(m) {
  if (!m) return null;
  return {
    colours: m.stops.map((s) => hexToRGB(s[1])),
    pos: m.stops.map((s) => s[0] / 100),
    blend: m.blend,
    accent: hexToRGB(m.accent),
  };
}
export function sample(r, x) {
  const { pos, colours, blend } = r;
  if (x <= pos[0]) return colours[0];
  for (let j = 1; j < pos.length; j++) {
    if (x > pos[j]) continue;
    let u = (x - pos[j - 1]) / (pos[j] - pos[j - 1]);
    if (blend === "steps") return colours[u < 0.5 ? j - 1 : j];
    if (blend === "smooth") u = u * u * (3 - 2 * u);
    const a = colours[j - 1],
      b = colours[j];
    return [
      a[0] + (b[0] - a[0]) * u,
      a[1] + (b[1] - a[1]) * u,
      a[2] + (b[2] - a[2]) * u,
    ];
  }
  return colours.at(-1);
}
