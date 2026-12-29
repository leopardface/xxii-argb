import {
  classicColours,
  makeMap,
  sample,
  compileMap,
  rgbToHex,
  hasAccent,
} from "./ramp.js";
import { isShow, swatches, palettes, paletteOptions } from "./showcase.js";

function builtIn(l, mode) {
  if (mode === 34 && l.flashMode === "white") return ["#ffffff"];
  if (mode === 42 && (!l.motionPalette || l.motionPalette === "auto"))
    return swatches(mode).slice(0, 2);
  if (mode >= 47 && isShow(mode)) return swatches(mode);
  if (!isShow(mode)) return classicColours(l, mode);
  if (l.motionPalette === "custom") return [l.a, l.b];
  if (Object.hasOwn(palettes, l.motionPalette))
    return palettes[l.motionPalette];
  return swatches(mode);
}
export function layerBand(l, mode) {
  const map = l.colourMaps?.[mode];
  const colours = map ? map.stops.map((s) => s[1]) : builtIn(l, mode);
  return colours.length === 1 ? [colours[0], colours[0]] : colours;
}
export function editorBox(mode, title = "Effect colours") {
  return (
    '<div class="paintBox" data-paint="' +
    mode +
    '"><div class="row"><b class="grow">' +
    title +
    '</b><button type="button" class="paintReset" data-p="reset">Reset</button></div>' +
    '<div class="row"><select aria-label="Palette preset" data-p="preset">' +
    [...paletteOptions, ["single", "One colour"], ["edited", "Edited"]]
      .map(
        ([v, t]) =>
          '<option value="' +
          v +
          '" ' +
          (v === "edited" ? "disabled" : "") +
          ">" +
          t +
          "</option>",
      )
      .join("") +
    '</select><select aria-label="Gradient blending" data-p="blend"><option value="linear">Gradient</option><option value="smooth">Smooth</option><option value="steps">' +
    (mode === 41 ? "Per lap" : "Steps") +
    "</option></select></div>" +
    '<div class="paintRail" title="Click to add a colour or drag a stop"><div class="paintPreview"></div><div class="paintStops"></div></div>' +
    '<div class="row paintEdit"><input type="color" aria-label="Selected colour" data-p="colour"><input type="text" aria-label="Hex colour" spellcheck="false" maxlength="7" data-p="hex"><input type="number" aria-label="Stop position in percent" min="0" max="100" data-p="position"><small>%</small></div>' +
    '<div class="row paintActions"><button type="button" data-p="add">+ Stop</button><button type="button" data-p="delete">Remove</button><button type="button" data-p="flip" title="Reverse colours">Reverse</button></div>' +
    (hasAccent(mode)
      ? '<label class="row"><small class="grow">Highlight colour</small><input type="color" aria-label="Highlight colour" data-p="accent"></label>'
      : "") +
    '<small class="paintHelp"></small></div>'
  );
}
// Undo restores cloned layers. Retain the selected colour without serialising UI state.
const selections = new Map();
export function connectEditor(root, l, before, changed) {
  const mode = +root.dataset.paint;
  const get = (k) => root.querySelector('[data-p="' + k + '"]');
  const rail = root.querySelector(".paintRail"),
    markers = root.querySelector(".paintStops"),
    preview = root.querySelector(".paintPreview");
  const defaults = () => makeMap(builtIn(l, mode), mode, "auto");
  let map = l.colourMaps?.[mode] || defaults();
  const key = l.id ?? l;
  let memo = selections.get(key);
  if (!memo) {
    if (selections.size >= 128)
      selections.delete(selections.keys().next().value);
    selections.set(key, (memo = {}));
  }
  let selected = Math.min(memo[mode] || 0, map.stops.length - 1);
  const bounds = () => [
    selected ? map.stops[selected - 1][0] + 1 : 0,
    selected + 1 < map.stops.length ? map.stops[selected + 1][0] - 1 : 100,
  ];
  function gradientCSS() {
    const lut = compileMap(map);
    if (map.stops.length === 1) return map.stops[0][1];
    if (map.blend === "steps") {
      const bands = map.stops.map(([at, c], i, a) => {
        const lo = i ? (at + a[i - 1][0]) / 2 : 0,
          hi = i + 1 < a.length ? (at + a[i + 1][0]) / 2 : 100;
        return c + " " + lo + "% " + hi + "%";
      });
      return "linear-gradient(90deg," + bands.join(",") + ")";
    }
    return (
      "linear-gradient(90deg," +
      (map.blend === "linear"
        ? map.stops.map(([x, c]) => c + " " + x + "%")
        : Array.from({ length: 101 }, (_, i) => rgbToHex(sample(lut, i / 100)))
      ).join(",") +
      ")"
    );
  }
  function render(skip) {
    memo[mode] = selected;
    const [at, hex] = map.stops[selected];
    get("preset").value = map.source;
    get("blend").value = map.blend;
    if (skip !== "colour") get("colour").value = hex;
    if (skip !== "hex") get("hex").value = hex.toUpperCase();
    if (get("accent") && skip !== "accent") get("accent").value = map.accent;
    if (skip !== "position") get("position").value = at;
    const [min, max] = bounds();
    get("position").min = min;
    get("position").max = max;
    get("delete").disabled = map.stops.length === 1;
    get("add").disabled = map.stops.length >= 12;
    get("flip").disabled = map.stops.length === 1;
    preview.style.background = gradientCSS();
    if (markers.children.length !== map.stops.length)
      markers.innerHTML = map.stops
        .map(
          (s, i) =>
            '<button type="button" class="paintMark" data-stop="' +
            i +
            '"></button>',
        )
        .join("");
    map.stops.forEach(([n, c], i) => {
      const b = markers.children[i];
      b.style.left = n + "%";
      b.style.background = c;
      b.setAttribute("aria-pressed", String(i === selected));
      b.setAttribute(
        "aria-label",
        "Colour stop " + (i + 1) + " at " + n + " percent",
      );
      b.title = c.toUpperCase() + " · " + n + "%";
    });
    root.querySelector(".paintHelp").textContent =
      mode === 41
        ? map.blend === "steps"
          ? "One colour per lap. Choose Gradient to paint a full blend each pass."
          : "Each lap paints a shifted gradient over the previous one."
        : mode === 39
          ? "Custom colours follow screen brightness. Reset restores live screen colour."
          : "Click the bar to add a stop. Drag a dot to move it.";
  }
  function save(skip, edit = true) {
    if (edit) map.source = "edited";
    (l.colourMaps ??= {})[mode] = map;
    render(skip);
    changed();
  }
  function reset() {
    before();
    if (l.colourMaps) delete l.colourMaps[mode];
    map = defaults();
    selected = 0;
    render();
    changed();
  }
  get("reset").onclick = reset;
  get("preset").onchange = (e) => {
    const v = e.target.value;
    if (v === "auto") return reset();
    const colours =
      v === "custom"
        ? [l.a, l.b]
        : v === "single"
          ? [map.stops[selected][1]]
          : palettes[v];
    if (!colours) return;
    before();
    const accent = map.accent,
      blend = map.blend;
    map = makeMap(colours, mode, v);
    map.accent = accent;
    map.blend = blend;
    selected = 0;
    save(null, false);
  };
  get("blend").onchange = (e) => {
    before();
    map.blend = e.target.value;
    save(null, false);
  };
  get("flip").onclick = () => {
    before();
    map.stops = map.stops.map(([p, c]) => [100 - p, c]).reverse();
    selected = map.stops.length - 1 - selected;
    save();
  };
  get("delete").onclick = () => {
    if (map.stops.length <= 1) return;
    before();
    map.stops.splice(selected, 1);
    selected = Math.max(0, selected - 1);
    save();
  };
  function move(value, skip) {
    const [min, max] = bounds();
    const pos = Math.max(min, Math.min(max, Math.round(value)));
    if (map.stops[selected][0] === pos) return;
    map.stops[selected][0] = pos;
    save(skip);
  }
  function add(pos) {
    if (map.stops.length >= 12) return;
    const found = map.stops.findIndex((s) => s[0] === pos);
    if (found >= 0) {
      selected = found;
      render();
      return;
    }
    before();
    const hex = rgbToHex(sample(compileMap(map), pos / 100));
    map.stops.push([pos, hex]);
    map.stops.sort((a, b) => a[0] - b[0]);
    selected = map.stops.findIndex((s) => s[0] === pos);
    save();
  }
  get("add").onclick = () => {
    const a = [0, ...map.stops.map((s) => s[0]), 100];
    let i = 1;
    for (let j = 2; j < a.length; j++)
      if (a[j] - a[j - 1] > a[i] - a[i - 1]) i = j;
    add(
      a[i] === 100 && map.stops.at(-1)[0] !== 100
        ? 100
        : a[i - 1] === 0 && map.stops[0][0] !== 0
          ? 0
          : Math.round((a[i] + a[i - 1]) / 2),
    );
  };
  const pos = (e) => {
    const r = rail.getBoundingClientRect();
    return Math.max(
      0,
      Math.min(100, Math.round(((e.clientX - r.left) * 100) / r.width)),
    );
  };
  let drag = null;
  rail.onpointerdown = (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const mark = e.target.closest("[data-stop]");
    if (!mark) return add(pos(e));
    selected = +mark.dataset.stop;
    render();
    mark.focus({ preventScroll: true });
    drag = {
      id: e.pointerId,
      x: e.clientX,
      start: map.stops[selected][0],
      moved: false,
    };
    rail.setPointerCapture(e.pointerId);
  };
  rail.onpointermove = (e) => {
    if (!drag || drag.id !== e.pointerId) return;
    if (!drag.moved) {
      if (Math.abs(e.clientX - drag.x) < 2) return;
      before();
      drag.moved = true;
    }
    move(
      drag.start +
        (100 * (e.clientX - drag.x)) / rail.getBoundingClientRect().width,
    );
  };
  rail.onlostpointercapture =
    rail.onpointercancel =
    rail.onpointerup =
      () => {
        drag = null;
      };
  markers.onclick = (e) => {
    if (e.detail === 0 && e.target.dataset.stop != null) {
      selected = +e.target.dataset.stop;
      render();
    }
  };
  markers.onkeydown = (e) => {
    e.stopPropagation();
    if (!["ArrowLeft", "ArrowRight", "Backspace", "Delete"].includes(e.key))
      return;
    e.preventDefault();
    selected = +e.target.dataset.stop;
    if (e.key === "Backspace" || e.key === "Delete") {
      get("delete").click();
      return;
    }
    if (!e.repeat) before();
    move(
      map.stops[selected][0] +
        (e.key === "ArrowLeft" ? -1 : 1) * (e.shiftKey ? 5 : 1),
    );
  };
  for (const key of ["colour", "hex", "position", "accent"]) {
    const el = get(key);
    if (!el) continue;
    let editing = false;
    el.oninput = () => {
      let val = el.value;
      if (key === "hex" && /^[a-f0-9]{6}$/i.test(val)) val = "#" + val;
      if (
        key === "position"
          ? !val || !Number.isFinite(+val)
          : !/^#[0-9a-f]{6}$/i.test(val)
      )
        return;
      if (!editing) {
        before();
        editing = true;
      }
      if (key === "position") return move(+val, key);
      if (key === "accent") map.accent = val;
      else map.stops[selected][1] = val;
      save(key);
    };
    el.onchange = el.onblur = () => {
      editing = false;
      render();
    };
  }
  render();
}
