import {openDesigner,receiveDesign} from "./designer-view.js";
import {ops,events,timed,flags,prepare,calibrate,limit,keyValue} from "./creative.js";
import {sampleMedia} from "./media.js";
import {detectBass} from "./motion.js";
import { hasFade } from "./envelope.js";
import { categories, compileMap, validMaps } from "./ramp.js";
import { editorBox, connectEditor, layerBand } from "./colour-editor.js";
import {
  shows,
  isShow,
  showLayout,
  firstShow,
  paletteOptions,
  swatches,
} from "./showcase.js";
import { lightingControl } from "./room.js";
import { centroid, pose, rotateAround, editPose } from "./spatial.js";
import { settings, updateAudio, eqPoint } from "./mixer.js";
import {
  ensureMat,
  linkMat,
  matOutput,
  linkPC,
  portOf,
  isGpu,
  title,
  fitCount,
} from "./routing.js";
import {
  names,
  layerCentre,
  id,
  types,
  clamp,
  part,
  layer,
  defaults,
  points,
  snap,
  compose,
  rgb,
} from "./engine";
import { create3D, modelData, body, chassis, shape } from "./render";
import {
  House,
  LayoutGrid,
  SlidersHorizontal,
  Workflow,
  WandSparkles,
  Cpu,
  Layers,
  Grid3X3,
  Settings,
  Power,
  Box,
  Scan,
  Undo2,
  Redo2,
  Magnet,
  Plus,
  Minus,
  MousePointer2,
  Lightbulb,
  Group,
  Ungroup,
  RotateCw,
  Lock,
  LockOpen,
  Trash2,
  ChevronUp,
  ChevronDown,
  Copy,
  Check,
  Eye,
  EyeOff,
  ArrowRight,
  Save,
  Upload,
  Download,
  Radio,
  Focus,
  Move,
  PanelRight,
  Keyboard,
} from "lucide";
const $ = (q) => document.querySelector(q),
  $$ = (q) => [...document.querySelectorAll(q)];
const clone = structuredClone,
  esc = (x) =>
    String(x ?? "").replace(
      /[&<>"']/g,
      (c) =>
        ({
          "&": "&amp;",
          "<": "&lt;",
          ">": "&gt;",
          '"': "&quot;",
          "'": "&#39;",
        })[c],
    );
const native = !!window.ipc;
const send = (cmd, data) =>
  window.ipc?.postMessage(JSON.stringify({ cmd, data }));
const icons = {
  House,
  LayoutGrid,
  SlidersHorizontal,
  Workflow,
  WandSparkles,
  Cpu,
  Layers,
  Grid3X3,
  Settings,
  Power,
  Box,
  Scan,
  Undo2,
  Redo2,
  Magnet,
  Plus,
  Minus,
  MousePointer2,
  Lightbulb,
  Group,
  Ungroup,
  RotateCw,
  Lock,
  LockOpen,
  Trash2,
  ChevronUp,
  ChevronDown,
  Copy,
  Check,
  Eye,
  EyeOff,
  ArrowRight,
  Save,
  Upload,
  Download,
  Radio,
  Focus,
  Move,
  PanelRight,
  Keyboard,
};
const ic = (n) =>
  n
    ? icons[n]
      ? '<svg viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">' +
        icons[n][2]
          .map(
            ([tag, a]) =>
              "<" +
              tag +
              " " +
              Object.entries(a)
                .map(([k, v]) => k + '="' + v + '"')
                .join(" ") +
              "/>",
          )
          .join("") +
        "</svg>"
      : ""
    : "";
const btn = (act, label = "", icon = "", cls = "", tip = "") =>
  `<button type="button" data-a="${esc(act)}" class="${cls}" title="${esc(tip || label || act)}" aria-label="${esc(tip || label || act)}">${ic(icon)}${esc(label)}</button>`;
const opts = (a, v) =>
  a
    .map((it, i) => {
      let [k, n] = Array.isArray(it) ? it : [i, it];
      return `<option value="${esc(k)}" ${String(k) === String(v) ? "selected" : ""}>${esc(n)}</option>`;
    })
    .join("");
const pick = (key, a, v) =>
  `<select data-k="${key}" aria-label="${key}">${opts(a, v)}</select>`;
const inp = (key, v, type = "text", extra = "") =>
  `<input type="${type}" aria-label="${key}" data-k="${key}" value="${esc(v)}" ${extra}>`;
const field = (n, s) =>
  '<label class="field"><small>' + esc(n) + "</small>" + s + "</label>";
const toggle = (k, n, v) =>
  `<label class="toggle"><input type="checkbox" data-k="${k}" ${v ? "checked" : ""}>${esc(n)}</label>`;
const range = (k, n, v, max = 100, min = 0, unit = "%") =>
  `<label class="field"><div class="row"><small>${n}</small><i class="spacer"></i><small data-u="${unit}">${v}${unit}</small></div>${inp(k, v, "range", 'min="' + min + '" max="' + max + '"')}</label>`;
const row = (...a) => '<div class="row">' + a.join("") + "</div>",
  gap = '<i class="spacer"></i>';
let toastT;
function toast(msg) {
  $("#toast").hidden = false;
  $("#toast").textContent = msg;
  clearTimeout(toastT);
  toastT = setTimeout(() => ($("#toast").hidden = true), 3100);
}
document.body.innerHTML = `<div id="app"><nav></nav><main><header></header><div id="page"><div id="work"><div class="bar"></div><div id="surface"><canvas id="three" hidden></canvas><canvas id="flat"></canvas><canvas id="hud"></canvas><div id="spaceTools" class="seg"></div><div class="hint"></div><div class="zoom"></div></div></div><aside></aside><div class="scroll" hidden></div></div><footer></footer></main></div><dialog></dialog><div id="toast" hidden></div><input hidden type="file" id="import">`;
let testingKey = "",
  pulseUntil = 0;
let S = defaults(),
  page = 1,
  room = null,
  live = false,
  offline = true,
  hw = { outputs: [], status: [], counts: null },
  models = [],
  ready = false,
  dirty = true,
  tools = "Device",
  sel = new Set(),
  leds = new Set(),
  active = 0,
  undo = [],
  redo = [],
  copied,
  mode3 = false,
  renderer,
  zoom = 0.8,
  pan = [0, 0],
  cw = 0,
  ch = 0,
  dpr = 1,
  cache = new Map(),
  pos = [],
  lit = new Map(),
  isolate = false,
  testEnd = 0,
  drag = null,
  guides = [],
  hidden = false,
  last = 0,
  prev = {},
  transition = 0,
  metrics = { keyT: -10, mouseT: -10 },
  sent = "",
  sentStatus = "",
  fileMode,
  saveTimer,
  first = true;
const flat = $("#flat"),
  surface = $("#surface"),
  hud = $("#hud"),
  three = $("#three"),
  dialog = $("dialog");
const effectPage = () => page === 2 || page === 8 || page === 9;
const pages = [
    "Home",
    "Layout",
    "Effects",
    "Devices",
    "Profiles",
    "Stream Deck",
    "Settings",
    "PC Backlight",
    "Advanced Effects",
    "Creative Studio",
  ],
  symbols = [
    "House",
    "LayoutGrid",
    "SlidersHorizontal",
    "Cpu",
    "Layers",
    "Grid3X3",
    "Settings",
    "Lightbulb",
    "Workflow",
    "WandSparkles",
  ];
const profile = () => S.profiles[S.slot],
  layerNow = () => profile().layers[active],
  selected = () => S.devices.filter((d) => sel.has(d.id)),
  one = () => selected()[0];
const output = (d) => hw.outputs.find((o) => o.key === d.out);
const targets = () =>
  tools === "LED"
    ? [...leds]
    : selected().flatMap((d) => cache.get(d.id).map((p) => p.key));
const groupOf = (d) => S.groups[d.group],
  enabled = (d) => !d.off && !groupOf(d)?.off;
function snapshot() {
  return JSON.stringify(S);
}
function before() {
  let s = snapshot();
  if (undo.at(-1) !== s) undo.push(s);
  while (
    undo.length > 48 ||
    (undo.length > 1 && undo.reduce((n, s) => n + s.length, 0) > 16000000)
  )
    undo.shift();
  redo = [];
}
function persist() {
  if (!native) {
    try {
      localStorage.xxii = snapshot();
    } catch {
      toast("Browser storage full — export a backup");
    }
    return;
  }
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => send("save", S), 45);
}
const hz = () => S.settings.fps;
let sequence=null,walk=null,estimate=0;
let autoGaming=false, latestStats=null;
let hostVisible = true, previewDirty = true, lastPreview = -Infinity;
const previewVisible = () => hostVisible && !document.hidden;
const previewHz = () => autoGaming || S.settings.gaming ? 15 : Number(S.settings.previewFps || 30);
document.addEventListener("visibilitychange", () => { previewDirty = true; });
function refresh(data = true) {
  const opts=S.settings;
  if(opts.adapterRevision!==1){
    opts.vendors=opts.vendors.slice(0,3);
    opts.adapterRevision=1;
  }
  if(!live||!S.on)sequence=null;
  if(!offline)for(let j=3;j<opts.vendors.length;j++)if(addons[j-3]!=="installed")opts.vendors[j]=false;
  ensureMat(S);
  labelMat();

  if (typeof S.settings.closeTray !== "boolean") {
    S.settings.minTray = true;
    S.settings.closeTray = true;
  }
  live = !offline && S.settings.live !== false;
  active = clamp(active, 0, profile().layers.length - 1);
  sel = new Set(selected().map((d) => d.id));
  geometry();
  leds = new Set(pos.filter((p) => leds.has(p.key)).map((p) => p.key));
  if (data) persist();
  config();
  ui();
  dirty = true;
}
function config(scan = false) {
  const a = profile()
      .layers.filter((l) => l.on)
      .map((l) => l.mode),
    s = S.settings;
  const {audio,input,temp,screen,battery}=flags(S.on?profile().layers:[]);
  const v = {
    ...s,
    fps: hz(),
    live,
    scan,
    audio,
    input,
    temp,
    screen,
    battery,sensors: audio || input || temp || screen || battery,
  };
  let key = JSON.stringify(v);
  if (scan || key !== sent) {
    sent = key;
    send("config", v);
  }
}
function geometry() {
  cache.clear();
  pos = [];
  const shapeAt = showLayout(S.devices);
  const sticks = S.devices
    .filter((d) => d.kind === "ram")
    .sort((a, b) => a.x - b.x);
  for (let d of S.devices) {
    let ps = points(d, S.settings.extended, S.settings.rawGrid);
    cache.set(d.id, ps);
    for (let p of ps) {
      let [x, y, z] = world(d, p, true);
      pos.push({
        ...p,
        d,
        x: 0.5 + x / 850,
        y: (y + 240) / 840,
        z: z / 500,
        local: p.i / ps.length,
        show: shapeAt(d, p, ps.length, x, y, z),
        eq: eqPoint(d, p, sticks.indexOf(d), sticks.length),
      });
    }
  }
  pos.forEach((p,i)=>p.route=i/pos.length);
  if (mode3)
    renderer.sync(
      S.devices.filter((d) => !d.hidden),
      S.settings,
    );
}
function world(d, p, spatial = false) {
  let x = p.x,
    y = p.y,
    z = 0;
  const cos = (n) => Math.cos((n * Math.PI) / 180),
    sin = (n) => Math.sin((n * Math.PI) / 180);
  if (spatial) {
    z = -y * sin(d.rx);
    y *= cos(d.rx);
    [x, z] = [x * cos(d.ry) + z * sin(d.ry), z * cos(d.ry) - x * sin(d.ry)];
  }
  return [
    x * cos(d.rz) - y * sin(d.rz) + d.x,
    y * cos(d.rz) + x * sin(d.rz) + d.y,
    z + d.z,
  ];
}
let mappingPreview = null;
function boundFrame() {
  let out = {},
    conflicts = [],
    seen = new Set(),
    invalid = new Set();
  for (let p of pos) {
    const d = p.d,
      o = output(d);
    if (!o) continue;
    const j = d.start + p.idx,
      k = o.key + "/" + j;
    if (j < 0 || j >= o.n || seen.has(k)) {
      invalid.add(o.key);
      if (!conflicts.includes(d.name)) conflicts.push(d.name);
      continue;
    }
    seen.add(k);
    (out[o.key] ??= Array(o.n).fill(0))[j] = calibrate(d,parseInt(
      (lit.get(p.key) || "#000000").slice(1),
      16,
    ));
  }
  // Expand a visible segment across spare SDK cells. Explicit mappings win.
  for (let p of pos)
    if (p.extra) {
      let d = p.d,
        o = output(d);
      if (!o) continue;
      for (let idx of p.extra) {
        let j = d.start + idx;
        if (out[o.key] && j < o.n && !seen.has(o.key + "/" + j))
          out[o.key][j] = out[o.key][d.start + p.idx] || 0;
      }
    }
  // Never leave a stale frame on an assigned output with conflicting addresses.
  for (const o of hw.outputs)
    if (invalid.has(o.key)) out[o.key] = Array(o.n).fill(0);
  applyCaps(out);
  estimate=limit(out,S.settings.watts);
  return { out, conflicts, invalid };
}
function applyCaps(out){
 for(const p of pos){
  const cap=p.d.caps?.[p.i];if(!Number.isFinite(cap))continue;
  const a=out[p.d.out];if(!a)continue;
  const max=Math.round(clamp(cap,0,100)*255/100);
  for(const j of [p.idx,...(p.extra||[])]){
   const k=p.d.start+j,c=a[k];if(!c)continue;
   const r=c>>16,g=c>>8&255,b=c&255,peak=Math.max(r,g,b);
   if(peak>max)a[k]=Math.round(r*max/peak)*65536+Math.round(g*max/peak)*256+Math.round(b*max/peak);
  }
 }
}
let fpsAt = 0,
  frames = 0,
  fpsLast = 0;
setInterval(() => {
  const now = performance.now();
  fpsLast = Math.round((frames * 1000) / (now - fpsAt));
  fpsAt = now;
  frames = 0;
  const el = $("#lightingFps");
  if (el) el.textContent = fpsLast + " lighting FPS";
}, 1000);
function tick() {
  if (!ready) return;
  const t = performance.now() / 1000,
    frameRate = live ? hz() : S.settings.gaming ? 15 : 24;
  if (t - last < 0.97 / frameRate) return;
  if (
    !sequence && !walk && !dirty && !(previewDirty && previewVisible() && !$("#work").hidden) &&
    ((!live || !S.settings.vendors.some(Boolean)) || ((!S.on || profile().layers.every(l=>!l.on||(!timed(l)&&[0,30].includes(l.mode)))) && !mappingPreview && !tick.pulsing && performance.now()>=pulseUntil)) &&
    !tick.test &&
    t >= testEnd &&
    performance.now() > transition + S.settings.transition + 100 &&
    (!previewVisible() ||
      $("#work").hidden ||
      !S.on ||
      !profile().layers.some((l) => l.on && (timed(l)||![0, 30].includes(l.mode))))
  )
    return;
  last = t;
  frames++;
  const ls = profile().layers.map((l) => ({
    ...l,...prepare(l,S,t,metrics),
    c1: rgb(l.a),
    c2: rgb(l.b),
    ramp: compileMap(l.colourMaps?.[l.mode]),
    mask: l.target ? new Set(l.target) : null,
  }));
  for (const [i, l] of ls.entries()) {
    if (l.mode !== 34 || !l.on) continue;
    const audio = updateAudio(
      profile().layers[i],
      t,
      t - (metrics.received ?? -1) > 0.3 ? null : metrics.bands,
    );
    l.base = {
      ...l,
      mode: audio.cfg.backdrop,
      ramp: compileMap(l.colourMaps?.[audio.cfg.backdrop]),
      brightness: 100,
    };
    l.audio = audio;
  }
  if (previewVisible() && t - lastPreview >= 0.97 / previewHz() && ls[active]?.mode === 34) showAudio(ls[active]);
  const testing = t < testEnd,
    mask = testing || isolate ? new Set(targets()) : null;
  const fade = clamp(
    (performance.now() - transition) / Math.max(1, S.settings.transition),
  );
  const at=walk?Math.floor((performance.now()-walk.start)/500):-1;
  if(walk&&(at>=walk.n||page!==1)){walk=null;dirty=true}
  for (let p of pos) {
    let col = compose(ls, t, p, metrics);
    if (fade < 1 && prev[p.key])
      col = col.map((v, i) => v * fade + prev[p.key][i] * (1 - fade));
    if (mask) {
      if (!mask.has(p.key)) col = [0, 0, 0];
      else if (testing) col = [150, 150, 150];
    }
    if(walk){col=p.d.id===walk.id&&p.i===at?[130,130,130]:[0,0,0];dirty=true}
    if (!S.on || !enabled(p.d)) col = [0, 0, 0];
    lit.set(
      p.key,
      "#" +
        col
          .map((n) =>
            clamp(Math.round(n), 0, 255).toString(16).padStart(2, "0"),
          )
          .join(""),
    );
  }
  if (live && S.settings.vendors.some(Boolean)) {
    const { out, conflicts, invalid } = boundFrame();
    let msg = conflicts.join(", ");
    if (msg !== tick.lastConflict) {
      tick.lastConflict = msg;
      if (msg)
        toast(
          "Cleared overlapping or invalid outputs for " +
            msg +
            ". Other devices remain active.",
        );
    }
    if (
      S.on &&
      !invalid.has(testingKey) &&
      performance.now() < pulseUntil &&
      out[testingKey]
    )
      out[testingKey].fill(0x605030);
    if (mappingPreview && S.on) {
      for (const o of hw.outputs) if(o.vendor<3||out[o.key])out[o.key] = Array(o.n).fill(0);
      const o = hw.outputs.find((o) => o.key === mappingPreview.key);
      if (o)
        for (
          let i = mappingPreview.start;
          i < Math.min(o.n, mappingPreview.end);
          i++
        )
          out[o.key][i] = 0x807050;
    }
    if(sequence){
      const index=Math.floor((performance.now()-sequence.start)/1300);
      if(page!==3||!S.on||index>=sequence.list.length){sequence=null;if(page===3)pagesUI()}
      else{
        const current=sequence.list[index];
        for(const key in out)out[key].fill(key===current.key&&!invalid.has(key)?0x504030:0);
        if(sequence.index!==index){sequence.index=index;toast((index+1)+" / "+sequence.list.length+" · "+current.name)}
      }
    }
    if(sequence||mappingPreview||performance.now()<pulseUntil){applyCaps(out);limit(out,S.settings.watts)}
    send("frame", out);
  }
  previewDirty ||= dirty;
  if (
    previewVisible() && t - lastPreview >= 0.97 / previewHz() &&
    !$("#work").hidden &&
    cw > 0 &&
    (previewDirty ||
      (S.on && ls.some((l) => l.on && (timed(l)||![0, 30].includes(l.mode)))) ||
      testing ||
      tick.test ||
      fade < 1)
  ) {
    draw();
    lastPreview = t;
    previewDirty = false;
  }
  tick.pulsing=performance.now()<pulseUntil;
  tick.test = testing;
  dirty = false;
}
function size() {
  if ($("#work").hidden) return;
  // Keep the camera and zoom when only the effect controls were rebuilt.
  if (
    !first &&
    cw === surface.clientWidth &&
    ch === surface.clientHeight &&
    dpr === Math.min(devicePixelRatio, 2)
  )
    return;
  let old = cw;
  cw = surface.clientWidth;
  ch = surface.clientHeight;
  dpr = Math.min(devicePixelRatio, 2);
  for (let canvas of [flat, hud]) {
    canvas.width = Math.round(cw * dpr);
    canvas.height = Math.round(ch * dpr);
  }
  if (mode3) renderer.resize();
  if (!old || first || (!drag && size.fitted)) fit();
  dirty = true;
}
new ResizeObserver(size).observe(surface);
function fit() {
  if (!cw || !ch) return;
  if (mode3) {
    first = false;
    size.fitted = true;
    renderer.fit(
      S.devices.filter((d) => !d.hidden),
      S.settings.case,
    );
    dirty = true;
    return;
  }
  let xs = [],
    ys = [];
  if (S.settings.case) {
    xs.push(-287, 287);
    ys.push(-239, 248);
  }
  for (let d of S.devices.filter((d) => !d.hidden))
    for (let x of [-d.w / 2, d.w / 2])
      for (let y of [-d.h / 2, d.h / 2]) {
        let [u, v] = world(d, { x, y });
        xs.push(u);
        ys.push(v);
      }
  if (!xs.length) {
    zoom = 1;
    pan = [0, 0];
    return;
  }
  let x = Math.min(...xs),
    y = Math.min(...ys),
    w = Math.max(...xs) - x,
    h = Math.max(...ys) - y;
  zoom = clamp(Math.min((cw - 65) / w, (ch - 78) / h), 0.1, 4);
  pan = [-(x + w / 2) * zoom, -(y + h / 2) * zoom - 8];
  size.fitted = true;
  first = false;
  dirty = true;
  zoomUI();
}
function changeZoom(f, x = cw / 2, y = ch / 2) {
  if (mode3) {
    size.fitted = false;
    renderer.controls.object.position
      .sub(renderer.controls.target)
      .multiplyScalar(1 / f)
      .add(renderer.controls.target);
    renderer.controls.update();
    dirty = true;
    return;
  }
  size.fitted = false;
  let z = clamp(zoom * f, 0.1, 4),
    m = z / zoom;
  pan = [
    pan[0] * m + (x - cw / 2) * (1 - m),
    pan[1] * m + (y - ch / 2) * (1 - m),
  ];
  zoom = z;
  dirty = true;
  zoomUI();
}
let handleMode = "translate",
  placing = false;
function handleTarget() {
  if (placing) return layerCentre(layerNow());
  if (page !== 1) return null;
  const ds = selected();
  return tools === "Device" && ds.length && !ds.some((d) => d.lock || d.hidden)
    ? centroid(ds)
    : null;
}
function syncHandles() {
  if (mode3)
    renderer.handles(placing ? "translate" : handleMode, handleTarget());
}
function spatialBar() {
  const ready = one() && tools === "Device";
  const body =
    page === 1 && mode3
      ? btn(
          "axis:translate",
          "Move",
          "Move",
          !placing && handleMode === "translate" ? "active" : "",
          "Move in 3D (W)",
        ) +
        btn(
          "axis:rotate",
          "Rotate",
          "RotateCw",
          !placing && handleMode === "rotate" ? "active" : "",
          "Rotate in 3D (E)",
        )
      : "";
  $("#spaceTools").innerHTML = body;
  $("#spaceTools").hidden = !body;
  $("#surface").classList.toggle("placing", placing);
  $(".hint").textContent = placing
    ? mode3
      ? "Click to place · Drag arrows for depth"
      : "Click or drag to place · Esc finishes"
    : effectPage()
      ? mode3
        ? "Right drag to orbit · Scroll to zoom"
        : tools === "LED"
          ? "Paint LEDs or drag a box"
          : "Ctrl + click to select multiple devices"
      : mode3
        ? !ready
          ? "Select a device · Right drag to orbit"
          : selected().some((d) => d.lock)
            ? "Selection locked"
            : handleMode === "translate"
              ? "Drag arrows · Shift snaps to 5"
              : "Drag rings · Shift snaps to 15°"
        : "Scroll to zoom   ·   Middle drag to pan";
  syncHandles();
}
function drawCentre(ctx) {
  const point = layerCentre(layerNow());
  const [x, y] = mode3
    ? renderer.screenPoint(point)
    : [cw / 2 + pan[0] + point[0] * zoom, ch / 2 + pan[1] + point[1] * zoom];
  ctx.save();
  ctx.translate(x, y);
  for (const [color, width] of [
    ["#14141b", 4],
    ["#ffe186", 2],
  ]) {
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.beginPath();
    ctx.arc(0, 0, 10, 0, 2 * Math.PI);
    ctx.stroke();
    for (const s of [-1, 1]) {
      ctx.beginPath();
      ctx.moveTo(0, 6 * s);
      ctx.lineTo(0, 16 * s);
      ctx.moveTo(6 * s, 0);
      ctx.lineTo(16 * s, 0);
      ctx.stroke();
    }
  }
  ctx.restore();
}
function centrePanel(l) {
  const xyz = layerCentre(l);
  const effect = l.mode === 34 ? settings(l).backdrop : l.mode;
  const spatial =
    !isShow(effect) && ![0, 1, 2, 17, 31, 35, 36, 37, 38, 39].includes(effect);
  const directional = spatial && ![15, 16, 20, 21, 33].includes(effect);
  return sect(
    row(h("Effect centre"), gap, btn("centre", "Done", "Check", "primary")),
    '<b class="clip">' + esc(l.name) + "</b>",
    row(
      ...xyz.map((v, i) =>
        field("XYZ"[i], inp("centre." + i, short(v), "number", 'step="any"')),
      ),
    ),
    row(
      btn("originAt:case", "Case"),
      btn("originAt:selection", "Selection"),
      btn("originAt:reset", "Reset"),
    ),
    directional ? toggle("l.radial", "Spread out from centre", l.radial) : "",
    note(
      !spatial
        ? "This effect ignores position. Choose a wave, vortex or 3D sphere to see the centre."
        : mode3
          ? "Drag the arrows or click a device face. Selection uses the middle of your selected devices."
          : "Click anywhere to place the centre. Switch to 3D to drag its depth.",
    ),
  );
}
function setPlacing(on) {
  placing = on;
  hidden = false;
  ui();
  $("aside").scrollTop = 0;
  dirty = true;
}
function setHandle(which) {
  placing = false;
  handleMode = which;
  hidden = false;
  tools = "Device";
  leds.clear();
  if (!mode3) view3(true);
  toolbar();
  panel();
  $("aside").scrollTop = 0;
  dirty = true;
}
function positionAt(x, y, z) {
  if (!mode3) return [...local(x, y), z];
  const item = hit(x, y);
  if (item) return world(item.d, item, true);
  const xy = mode3 ? renderer.plane(x, y, z) : local(x, y);
  return xy ? [...xy, z] : null;
}
function updateValues() {
  if (placing) {
    layerCentre(layerNow()).forEach((v, i) => {
      const field = $('[data-k="centre.' + i + '"]');
      if (field) field.value = short(v);
    });
  } else if (one()) {
    for (const k of ["x", "y", "z", "rx", "ry", "rz"]) {
      const field = $('[data-k="d.' + k + '"]');
      if (field) field.value = short(one()[k]);
    }
  }
}

function zoomUI() {
  $(".zoom").innerHTML =
    btn("minus", "", "Minus", "", "Zoom out") +
    "<span>" +
    (mode3 ? "Orbit" : Math.round(zoom * 100) + "%") +
    "</span>" +
    btn("plus", "", "Plus", "", "Zoom in") +
    btn("fit", "", "Scan", "", "Fit all · F");
  spatialBar();
}
// Draw pads behind the mouse without changing Stream Deck component numbers.
function drawOrder() {
  return S.devices
    .filter((d) => d.kind === "mat")
    .concat(S.devices.filter((d) => d.kind !== "mat"));
}
function draw() {
  let c = flat.getContext("2d"),
    h = hud.getContext("2d");
  for (let g of [c, h]) {
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, cw, ch);
  }
  syncHandles();
  if (mode3) renderer.render(sel, cache, lit, leds);
  else {
    let u = cw / 2 + pan[0],
      v = ch / 2 + pan[1],
      step = zoom * 25;
    while (step < 15) step *= 2;
    c.fillStyle = "#35353e";
    for (let i = u % step; i < cw; i += step)
      for (let j = v % step; j < ch; j += step) c.fillRect(i, j, 1.3, 1.3);
    c.translate(u, v);
    c.scale(zoom, zoom);
    if (S.settings.case) chassis(c);
    for (let d of drawOrder()) {
      if (d.hidden) continue;
      c.save();
      c.translate(d.x, d.y);
      c.rotate((d.rz * Math.PI) / 180);
      body(c, d, cache.get(d.id), lit, leds);
      if (sel.has(d.id) || d.lock) {
        c.lineWidth = 1.6 / zoom;
        c.strokeStyle = sel.has(d.id) ? highlight() : "#868797";
        c.strokeRect(-d.w / 2 - 3, -d.h / 2 - 3, d.w + 6, d.h + 6);
        if (sel.has(d.id)) {
          let label = groupOf(d)?.name || d.name;
          c.font = "600 " + 12 / zoom + "px Segoe UI, sans-serif";
          c.textAlign = "center";
          let w = c.measureText(label).width + 14 / zoom;
          shape(
            c,
            -w / 2,
            -d.h / 2 - 24 / zoom,
            w,
            19 / zoom,
            4 / zoom,
            highlight(),
          );
          c.fillStyle = highlightInk;
          c.fillText(label, 0, -d.h / 2 - 10 / zoom);
        }
      }
      c.restore();
    }
    c.strokeStyle = "#65dafa";
    c.setLineDash([4 / zoom, 4 / zoom]);
    c.lineWidth = 1 / zoom;
    for (let [k, g] of guides) {
      c.beginPath();
      if (k === "x") {
        c.moveTo(g, -20000);
        c.lineTo(g, 20000);
      } else {
        c.moveTo(-20000, g);
        c.lineTo(20000, g);
      }
      c.stroke();
    }
    c.setLineDash([]);
  }
  if (placing) drawCentre(h);
  if (drag?.rect) {
    let [x, y, w, hg] = drag.rect;
    h.fillStyle = highlight()+"22";
    h.strokeStyle = highlight();
    h.fillRect(x, y, w, hg);
    h.strokeRect(x, y, w, hg);
  }
}
const screen = (d, p) => {
  if (mode3) return renderer.project(d, p);
  let [x, y] = world(d, p);
  return [cw / 2 + pan[0] + x * zoom, ch / 2 + pan[1] + y * zoom];
};
function local(x, y) {
  return [(x - cw / 2 - pan[0]) / zoom, (y - ch / 2 - pan[1]) / zoom];
}
function hit(x, y) {
  if (mode3) return renderer.pick(x, y);
  let [a, b] = local(x, y);
  for (let d of drawOrder().reverse()) {
    if (d.hidden) continue;
    let t = (-d.rz * Math.PI) / 180,
      u = (a - d.x) * Math.cos(t) - (b - d.y) * Math.sin(t),
      v = (a - d.x) * Math.sin(t) + (b - d.y) * Math.cos(t);
    if (Math.abs(u) <= d.w / 2 && Math.abs(v) <= d.h / 2)
      return { x: u, y: v, d };
  }
}
function expand(ds) {
  let groups = new Set(ds.map((d) => d.group).filter(Boolean));
  return S.devices.filter((d) => ds.includes(d) || groups.has(d.group));
}
function toggleSet(set, a, add) {
  let remove = add && a.every((i) => set.has(i));
  if (!add) set.clear();
  for (let i of a) remove ? set.delete(i) : set.add(i);
}
function delta(ds, dx, dy, dz = 0) {
  for (let o of ds) {
    let d = S.devices.find((d) => d.id === o.id);
    d.x = o.x + dx;
    d.y = o.y + dy;
    d.z = o.z + dz;
  }
  geometry();
  dirty = true;
}
function dragStart(e) {
  if (drag || (e.target !== flat && e.target !== three)) return;
  let { offsetX: x, offsetY: y } = e;
  if (e.button === 2) {
    dragStart.right = [e.clientX, e.clientY];
    return;
  }
  if (mode3 && e.button !== 0) return;
  e.target.setPointerCapture(e.pointerId);
  let item = hit(x, y),
    add = e.ctrlKey || e.shiftKey;
  drag = { x, y, id: e.pointerId, pan: [...pan], add };
  if (e.button === 1 || e.button === 2 || tools === "Pan") {
    drag.panOnly = true;
    return;
  }
  if (mode3 && !e.ctrlKey) {
    syncHandles();
    if (renderer.beginHandle(x, y)) {
      const ds = selected();
      Object.assign(drag, {
        handle: true,
        centre: placing,
        pivot: handleTarget(),
        members: ds,
        start: ds.map(pose),
        mode: handleMode,
      });
      return;
    }
  }
  if (placing) {
    const z = layerCentre(layerNow())[2],
      point = positionAt(x, y, z);
    if (!point) {
      drag = null;
      return toast("Orbit the view or enter coordinates");
    }
    before();
    layerNow().centre = point;
    Object.assign(drag, { centre: true, z: point[2], changed: true });
    updateValues();
    dirty = true;
    return;
  }
  if (item && tools === "LED") {
    let d = item.d;
    let p = cache
      .get(d.id)
      .map((p) => [p, Math.hypot(p.x - item.x, p.y - item.y)])
      .sort((a, b) => a[1] - b[1])[0];
    if (p && p[1] < Math.max(9, p[0].w / 2 + 3, p[0].h / 2 + 3)) {
      toggleSet(leds, [p[0].key], add);
      sel = new Set([d.id]);
      drag.paint = true;
      drag.remove = !leds.has(p[0].key);
    } else {
      drag.box = true;
      sel = new Set([d.id]);
      if (!add) leds.clear();
    }
  } else if (item) {
    if (effectPage() || !sel.has(item.d.id) || add)
      toggleSet(
        sel,
        expand([item.d]).map((d) => d.id),
        add,
      );
    if (page === 1 && sel.has(item.d.id) && !selected().some((d) => d.lock)) {
      drag.ds = clone(selected());
      drag.z = item.d.z;
      drag.origin = mode3 ? renderer.plane(x, y, drag.z) : local(x, y);
    }
  } else {
    drag.box = true;
    if (!add) {
      sel.clear();
      leds.clear();
    }
  }
  dirty = true;
  panel();
  toolbar();
}
function dragMove(e) {
  if (!drag && mode3 && !e.buttons) {
    if (renderer.hoverHandle(e.offsetX, e.offsetY)) dirty = true;
    return;
  }
  if (!drag || e.pointerId !== drag.id) return;
  let x = e.offsetX,
    y = e.offsetY,
    dx = x - drag.x,
    dy = y - drag.y;
  if (!drag.changed && Math.abs(dx) + Math.abs(dy) < 3) return;
  if ((drag.ds || drag.handle) && !drag.changed) before();
  drag.changed = true;
  if (drag.handle) {
    const { xyz, q } = renderer.moveHandle(x, y, e.shiftKey);
    if (drag.centre) layerNow().centre = xyz;
    else {
      if (drag.mode === "rotate")
        rotateAround(drag.members, drag.start, drag.pivot, q);
      else
        drag.members.forEach((d, i) => {
          for (const [j, k] of ["x", "y", "z"].entries())
            d[k] = drag.start[i][k] + xyz[j] - drag.pivot[j];
        });
      geometry();
    }
    updateValues();
  } else if (drag.centre) {
    const xy = mode3 ? renderer.plane(x, y, drag.z) : local(x, y);
    if (xy) layerNow().centre = [...xy, drag.z];
    updateValues();
  } else if (drag.panOnly) {
    if (!mode3) {
      pan = [drag.pan[0] + dx, drag.pan[1] + dy];
      size.fitted = false;
    }
  } else if (drag.box) {
    drag.rect = [drag.x, drag.y, dx, dy];
  } else if (drag.paint) {
    let h = hit(x, y);
    if (h)
      for (let p of cache.get(h.d.id))
        if (Math.hypot(p.x - h.x, p.y - h.y) < Math.max(7, p.h * 0.5))
          drag.remove ? leds.delete(p.key) : leds.add(p.key);
  } else if (drag.ds && drag.origin) {
    let cur = mode3 ? renderer.plane(x, y, drag.z) : local(x, y);
    if (!cur) return;
    dx = cur[0] - drag.origin[0];
    dy = cur[1] - drag.origin[1];
    if (S.settings.snap && !e.altKey)
      [dx, dy, guides] = snap(
        S.devices.map((d) => drag.ds.find((o) => o.id === d.id) || d),
        sel,
        dx,
        dy,
        S.settings,
        mode3 ? 1 : zoom,
      );
    delta(drag.ds, dx, dy);
    updateValues();
  }
  dirty = true;
}
function endDrag(e) {
  if (!drag || (e && e.pointerId !== drag.id)) return;
  if (drag.handle) renderer.endHandle();
  if (drag.rect) {
    let [x, y, w, h] = drag.rect;
    const inside = ([u, v]) =>
      u >= Math.min(x, x + w) &&
      u <= Math.max(x, x + w) &&
      v >= Math.min(y, y + h) &&
      v <= Math.max(y, y + h);
    if (tools === "LED") {
      for (let d of S.devices.filter((d) => !d.hidden))
        for (let p of cache.get(d.id))
          if (inside(screen(d, p))) leds.add(p.key);
    } else
      for (let d of expand(
        S.devices.filter((d) => !d.hidden && inside(screen(d, { x: 0, y: 0 }))),
      ))
        sel.add(d.id);
  }
  if (effectPage() && tools === "LED" && (drag.paint || drag.box)) {
    sel = new Set(pos.filter((p) => leds.has(p.key)).map((p) => p.d.id));
  }
  if (drag.changed && (drag.ds || drag.centre || drag.handle)) persist();
  guides = [];
  drag = null;
  panel();
  toolbar();
  dirty = true;
}
for (let c of [three, flat]) {
  c.onpointerdown = dragStart;
  c.onpointermove = dragMove;
  c.onpointerup = c.onpointercancel = c.onlostpointercapture = endDrag;
  c.oncontextmenu = (e) => {
    e.preventDefault();
    if (
      mode3 &&
      dragStart.right &&
      Math.hypot(
        e.clientX - dragStart.right[0],
        e.clientY - dragStart.right[1],
      ) > 4
    )
      return;
    const item = hit(e.offsetX, e.offsetY);
    if (item && page === 1) deviceMenu(item.d, e.clientX, e.clientY);
  };
}
flat.onwheel = (e) => {
  e.preventDefault();
  changeZoom(e.deltaY < 0 ? 1.12 : 1 / 1.12, e.offsetX, e.offsetY);
};
function view3(on) {
  if (on)
    try {
      if (!renderer) {
        renderer = create3D(three);
        renderer.controls.addEventListener("start", () => {
          size.fitted = false;
        });
        renderer.controls.addEventListener("change", () => (dirty = true));
      }
    } catch {
      toast("WebGL 2 unavailable. The 2D editor is still usable.");
      return;
    }
  mode3 = on;
  flat.hidden = on;
  three.hidden = !on;
  geometry();
  size();
  fit();
  toolbar();
  panel();
  zoomUI();
  dirty = true;
}
const sect = (...s) => "<section>" + s.join("") + "</section>",
  card = (...s) => '<div class="card">' + s.join("") + "</div>",
  grid = (...s) => '<div class="grid">' + s.join("") + "</div>",
  h = (n) => "<h2>" + esc(n) + "</h2>",
  note = (n) => '<div class="note">' + esc(n) + "</div>";
const short = (n) => Math.round(n * 10) / 10;
const defaultHighlight = "#fa4056";
const highlight = () => /^#[0-9a-f]{6}$/i.test(S.settings.highlight) ? S.settings.highlight : defaultHighlight;
let highlightInk="#fff";
function applyHighlight(){
  const color=highlight(),style=document.documentElement.style;
  style.setProperty("--red",color);
  const [r,g,b]=rgb(color).map(n=>n/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);
  highlightInk=.2126*r+.7152*g+.0722*b>.179?"#101014":"#fff";
  style.setProperty("--ink",highlightInk);
}
function ui() {
  applyHighlight();
  const nav = (i) =>
    `<button data-a="page:${i}" class="${i === page ? "active" : ""}" aria-label="${pages[i]}" title="${pages[i]}">${ic(symbols[i])}<span>${pages[i]}</span></button>`;
  $("nav").innerHTML =
    '<div class="brand"><div class="mark"></div><span>XXII <small>ARGB</small></span></div><label>Studio</label>' +
    [0, 1, 2, 8, 9, 3, 4, 7, 5].map(nav).join("") +
    '<div class="spacer"></div><button title="Toggle PC lights" class="' +
    (S.on ? "on" : "") +
    '" data-a="power">' +
    ic("Power") +
    "<span>PC lights " +
    (S.on ? "on" : "off") +
    "</span></button>" +
    nav(6) +
    "<small>0.14.1   ·   BETA 1</small>";
  $("header").innerHTML =
    "<h1>" +
    (page === 0 ? "Overview" : pages[page]) +
    "</h1>" +
    gap +
    (page === 7
      ? offline
        ? ""
        : btn("switch:backlighttoggle", "Toggle PC Backlight", "Power") +
          btn("alltoggle", "Toggle All Lights", "Power", "primary")
      : effectPage()
        ? btn("undo", "", "Undo2", "", "Undo") +
          btn("redo", "", "Redo2", "", "Redo") +
          pick(
            "profile",
            S.profiles.map((p) => p.name),
            S.slot,
          )
        : page === 0
          ? pick(
              "profile",
              S.profiles.map((p) => p.name),
              S.slot,
            )
          : "");
  const canvas = page === 1 || effectPage();
  $("#work").hidden = !canvas;
  $("aside").classList.toggle("fxPage", effectPage());
  $("aside").hidden = !canvas;
  $(".scroll").hidden = canvas;
  if (canvas) {
    toolbar();
    zoomUI();
    requestAnimationFrame(size);
    panel();
  } else pagesUI();
  footer();
  dirty = true;
}
let lastGame = 0,
  gameTime = 0;
let saveMsg = "Auto save";
const rooms = lightingControl({
  send,
  esc,
  ic,
  modal,
  dialog,
  toast,
  get: () => room,
});
// Keep existing power action IDs for users updating their Stream Deck profiles.
const powerKeys = /^(all|backlight)?(toggle|on|off)$/;
function powerState(scope) {
  const lamps = (room?.items || []).filter((l) => l.ready).map((l) => l.power);
  if (scope === "pc") return S.on ? "ON" : "OFF";
  if (scope === "all" && (S.settings.vendors.some(Boolean) || !lamps.length))
    lamps.push(S.on);
  if (!lamps.length) return "SETUP";
  return lamps.every(Boolean) ? "ON" : lamps.some(Boolean) ? "MIXED" : "OFF";
}
function switchPower(key) {
  const [, scope = "pc", mode] = powerKeys.exec(key);
  if (offline && scope !== "pc")
    return toast("Hardware is disabled in preview");
  const state = powerState(scope);
  if (state === "SETUP") return toast("Set up a light in PC Backlight first");
  const on = mode === "toggle" ? state === "OFF" : mode === "on";
  if (scope !== "backlight") {
    S.on = on;
    isolate = false;
    testEnd = 0;
    pulseUntil = 0;
  }
  if (scope !== "pc" && room?.items.some((l) => l.ready)) {
    for (const light of room.items) if (light.ready) light.power = on;
    send("room", { op: "all", on });
  }
  if (scope === "backlight") {
    if (page === 7 || page === 5) pagesUI();
    footer();
  } else {
    refresh();
    if (!live && S.settings.vendors.some(Boolean))
      toast("PC output paused in Settings");
  }
}
function powerRow(scope, name) {
  const state = powerState(scope || "pc");
  return (
    '<div class="row wrap powerRow"><b class="grow">' +
    name +
    "</b><small>" +
    state +
    "</small>" +
    btn("switch:" + scope + "toggle", "Toggle", "Power") +
    btn("switch:" + scope + "on", "On") +
    btn("switch:" + scope + "off", "Off") +
    "</div>"
  );
}
function footer() {
  let status = {
    slot: S.slot,
    profileCount: S.profiles.length,
    on: S.on,
    allPower: powerState("all"),
    backlightPower: powerState("backlight"),
    gameFps: S.settings.showFps ? lastGame : null,
    name: profile().name,
    effect: names[layerNow()?.mode],
    brightness: layerNow()?.brightness,
    speed: layerNow()?.speed,
    devices: S.devices.map((d) => [d.name, enabled(d)]),
    groups: Object.values(S.groups).map((g) => [g.name, !g.off]),
    layers: profile().layers.map((l) => [l.name, l.on]),
  };
  let key = JSON.stringify(status);
  if (key !== sentStatus) {
    send("status", status);
    sentStatus = key;
  }
  let count = S.devices.filter((d) => d.out && output(d)).length;
  $("footer").innerHTML =
    '<i class="dot ' +
    (live && count ? "ok" : "") +
    '"></i>' +
    (page === 7 && !offline
      ? "PC Backlight · local network"
      : live
        ? count + " mapped devices"
        : "Preview only") +
    '<span class="hideSm"> · &nbsp;' +
    S.devices.length +
    " devices &nbsp; · &nbsp; " +
    pos.length +
    " zones</span>" +
    gap +
    (S.settings.gaming ? "<small>Gaming</small> &nbsp; " : "") +
    (S.settings.showFps
      ? (lastGame ? "<b>" + lastGame + " game FPS</b> &nbsp; · &nbsp; " : "") +
        '<b id="lightingFps">' +
        fpsLast +
        " lighting FPS</b> &nbsp; "
      : "") +
    (isolate ? '<b class="bad">Solo active</b>' : "") +
    '<span class="clip">' +
    esc(names[layerNow()?.mode] || "") +
    "</span> &nbsp; · &nbsp; " +
    saveMsg;
}
function toolbar() {
  const selectionTools =
    '<div class="seg">' +
    ["Device", "LED"]
      .map((t, i) =>
        btn(
          "tool:" + t,
          t,
          i ? "Lightbulb" : "MousePointer2",
          t === tools ? "active" : "",
        ),
      )
      .join("") +
    "</div>";
  const views =
    '<div class="seg">' +
    btn("2d", "2D", "", !mode3 ? "active" : "") +
    btn("3d", "3D", "Box", mode3 ? "active" : "") +
    "</div>";
  const inspector = btn(
    "hide",
    "",
    "PanelRight",
    hidden ? "active" : "",
    "Inspector",
  );
  if (effectPage()) {
    $(".bar").innerHTML = placing
      ? h("Place effect centre") + gap + views
      : selectionTools +
        btn("all", "Select all", "", "hideSm") +
        btn("clear", "Clear") +
        gap +
        views +
        inspector;
  } else {
    $(".bar").innerHTML =
      selectionTools +
      btn("add", "Add", "Plus") +
      btn(
        "snap",
        "",
        "Magnet",
        S.settings.snap ? "active" : "",
        "Snap · Alt to override",
      ) +
      (tools === "Device"
        ? btn("group", "", "Group", "", "Group · Ctrl G") +
          btn("ungroup", "", "Ungroup", "", "Ungroup · Ctrl Shift G") +
          btn("rotate", "", "RotateCw", "", "Rotate 90°")
        : btn("all", "Select all") + btn("clear", "Clear")) +
      gap +
      btn("undo", "", "Undo2", "hideSm", "Undo · Ctrl Z") +
      btn("redo", "", "Redo2", "hideSm", "Redo · Ctrl Y") +
      views +
      inspector;
  }
  $("aside").hidden = hidden;
  spatialBar();
  footer();
}
function pcOutputs() {
  return hw.outputs.filter((o) => isGpu(o) || portOf(o));
}
function pcOptions() {
  const os = page===8 ? hw.outputs.filter(o=>o.vendor>=3||isGpu(o)||portOf(o)) : pcOutputs();
  let rows = os
    .map((o) => {
      const i = hw.outputs.indexOf(o),
        assigned = S.devices.filter((d) => d.out === o.key);
      const mapped = assigned.length > 0;
      const pixels = mapped
        ? assigned.reduce((n, d) => n + cache.get(d.id).length, 0)
        : 0;
      const invalid =
        mapped && (pixels === 0 || boundFrame().invalid.has(o.key));
      return (
        '<div class="route">' +
        row(
          '<b class="grow clip" title="' +
            esc(title(o)) +
            '">' +
            esc(title(o)) +
            "</b>",
          "<small>" + o.n + " LEDs</small>",
        ) +
        '<small class="' +
        (invalid ? "bad" : "") +
        '">' +
        esc(
          invalid
            ? "Fix overlapping or invalid addresses"
            : mapped
              ? pixels + " mapped · " + assigned.map((d) => d.name).join(", ")
              : "Ready to map",
        ) +
        "</small>" +
        row(
          page === 3 ? btn("map:" + i, "Map") : "",
          mapped && !invalid ? btn("probe:" + i, "Test") : "",
          mapped && !invalid
            ? btn("effectFor:" + i, "Effect", "Plus", "grow")
            : "",
        ) +
        "</div>"
      );
    })
    .join("");
  if (!live)
    return (
      note(
        offline
          ? "Razer ARGB and ROG GPU control requires the Windows app in live mode."
          : "Connect the Razer hub and graphics card to choose their effects separately.",
      ) +
      (effectPage() && !offline
        ? btn("connectPC", "Connect both", "Radio", "primary")
        : "")
    );
  if (!os.some(portOf))
    rows += note(
      !S.settings.usb || !S.settings.vendors[0]
        ? "Razer USB hub is disabled."
        : hw.status[0]?.[1] || "Waiting for Razer hub ports…",
    );
  if (!os.some(isGpu))
    rows += note(
      !S.settings.vendors[1]
        ? "ASUS Aura is disabled."
        : hw.status[1]?.[1] || "Waiting for the Aura graphics card…",
    );
  return rows;
}
const audioOpen = new Set();
document.addEventListener(
  "toggle",
  (e) => {
    const name = e.target.dataset?.mixer;
    if (name) e.target.open ? audioOpen.add(name) : audioOpen.delete(name);
  },
  true,
);
function audioControls(l) {
  const a = settings(l);
  const detail = (name, html) =>
    '<details data-mixer="' +
    name +
    '" ' +
    (audioOpen.has(name) ? "open" : "") +
    "><summary>" +
    name +
    '</summary><div class="mixerFields">' +
    html +
    "</div></details>";
  const modes = [
    ["off", "Off"],
    ["palette", "Cycle palette"],
    ["random", "Random colour"],
    ["fixed", "Custom colour"],
    ["alternate", "Alternate two"],
    ["rainbow", "Rainbow burst"],
    ["white", "White flash"],
    ["complement", "Complementary"],
  ];
  const n = { fixed: 1, alternate: 2, palette: 3 }[a.flashMode] || 0;
  return (
    '<div class="mixerFields">' +
    row(h("Audio mixer"), gap, '<small id="signal">Listening…</small>') +
    '<div class="spectrum" id="levels" aria-label="Bass and sixteen high frequency bands">' +
    "<i></i>".repeat(17) +
    "</div>" +
    row("<small>30–180 Hz</small>", gap, "<small>2–16 kHz</small>") +
    (S.settings.usb && S.settings.usbOnly
      ? note(
          "Keyboard output is disabled. Turn off Controller only in Devices to use Chroma.",
        )
      : "") +
    range("l.gain", "Master gain", a.gain, 400) +
    range("l.bassGain", "Bass gain", a.bassGain, 400) +
    range("l.trebleGain", "Treble gain", a.trebleGain, 400) +
    range("l.smoothing", "Smoothing", a.smoothing) +
    field(
      "Background effect",
      effectPicker(l.backdrop === "none" ? "none" : a.backdrop, true),
    ) +
    (l.backdrop === "none"
      ? ""
      : range("l.floor", "Background brightness", a.floor)) +
    field("Bass hit colour", pick("l.flashMode", modes, a.flashMode)) +
    (n
      ? row(
          ...["hitA", "hitB", "hitC"]
            .slice(0, n)
            .map((key, i) =>
              field("Colour " + (i + 1), inp("l." + key, a[key], "color")),
            ),
        )
      : "") +
    (["random", "white", "rainbow"].includes(a.flashMode)
      ? editorBox(34, "Bass hit colours")
      : "") +
    (a.flashMode === "off"
      ? ""
      : detail(
          "Flash settings",
          range("l.sensitivity", "Beat sensitivity", a.sensitivity) +
            range("l.impact", "Intensity", a.impact) +
            range("l.fadeMs", "Fade", a.fadeMs, 1500, 80, " ms"),
        )) +
    detail(
      "Device response",
      note(
        "RAM and keyboard show treble bars. Other devices follow bass. Overrides apply to all audio layers.",
      ) +
        S.devices
          .map((d) =>
            field(
              d.name,
              pick(
                "audioRoute." + d.id,
                [
                  [
                    "auto",
                    ["ram", "keyboard"].includes(d.kind)
                      ? "Auto · treble"
                      : "Auto · bass",
                  ],
                  ["treble", "Treble EQ"],
                  ["bass", "Bass"],
                  ["background", "Background only"],
                ],
                d.audioRoute || "auto",
              ),
            ),
          )
          .join(""),
    ) +
    "</div>"
  );
}
function showAudio(l) {
  const meter = $("#levels");
  if (!meter) return;
  const bars = l?.on ? l.audio?.bars : null;
  $("#signal").textContent = offline
    ? "Preview only"
    : !S.on
      ? "Power off"
      : !bars
        ? "Layer off"
        : !metrics.bands
          ? "Reconnecting…"
          : bars.some((b) => b > 0.01)
            ? "Playback"
            : "Quiet";
  for (let i = 0; i < 17; i++)
    meter.children[i].style.height = 2 + 98 * (bars?.[i] || 0) + "%";
}

function layerColours(l) {
  return layerBand(l, l.mode === 34 ? settings(l).backdrop : l.mode);
}
function band(l) {
  return "linear-gradient(135deg," + layerColours(l).join(",") + ")";
}
function effectPicker(mode, background = false) {
  const key = background ? "l.backdrop" : "l.mode";
  const sections = categories
    .map(([title, ids]) => {
      const list = ids
        .filter((i) => !background || i < 34 || (i >= 40 && i < 56))
        .map((i) => [
          i,
          background
            ? { 2: "Colour cycle", 3: "Rainbow wave" }[i] || names[i]
            : names[i],
        ]);
      return list.length
        ? '<optgroup label="' +
            esc(title) +
            '">' +
            opts(list, mode) +
            "</optgroup>"
        : "";
    })
    .join("");
  return (
    '<select data-k="' +
    key +
    '" aria-label="' +
    (background ? "Background effect" : "Effect") +
    '">' +
    (background ? opts([["none", "None · audio only"]], mode) : "") +
    sections +
    "</select>"
  );
}
function motionControls(l, effect) {
  return (
    note(shows[effect - firstShow][1]) +
    editorBox(effect, l.mode === 34 ? "Background colours" : "Effect colours") +
    ([41, 42, 46, 48, 50, 51, 53].includes(effect)
      ? range(
          "l.tailLength",
          [51, 53].includes(effect) ? "Beam width" : "Trail length",
          l.tailLength ?? 48,
        )
      : "") +
    (effect === 41
      ? toggle("l.stagger", "Stagger the rings", !!l.stagger)
      : "") +
    btn(
      "reverse",
      l.reverse ? "Reversed" : "Reverse",
      "RotateCw",
      l.reverse ? "active" : "",
    )
  );
}
function advancedEffects(l) {
  const mask = new Set(l.target || []);
  const matched = (keys) =>
    mask.size === keys.length && keys.every((k) => mask.has(k));
  const group = (S.zones || []).findIndex((g) => matched(g.keys));
  const device = S.devices.findIndex((d) =>
    matched(cache.get(d.id).map((p) => p.key)),
  );
  const selected = !l.target
    ? "all"
    : device >= 0
      ? "d" + device
      : group >= 0
        ? "z" + group
        : "";
  const devices = S.devices.map((d, i) => ["d" + i, d.name]);
  const groups = (S.zones || []).map((g, i) => ["z" + i, g.name]);
  const label =
    '<label class="field">Target selection<select id="fxTarget" aria-label="Target selection">' +
    (!selected
      ? opts([["", mask.size + " LEDs on this layer"]], selected)
      : "") +
    opts([["all", "All LEDs"]], selected) +
    '<optgroup label="Devices">' +
    opts(devices, selected) +
    "</optgroup>" +
    (groups.length
      ? '<optgroup label="LED groups">' + opts(groups, selected) + "</optgroup>"
      : "") +
    "</select></label>";
  return (
    '<div id="advancedEffects">' +
    label +
    row(
      btn("target", "Use selection", "", "grow"),
      btn("global", "All LEDs", "", "grow"),
    ) +
    row(h("PC lighting"), gap, btn("page:3", "Devices")) +
    pcOptions() +
    "</div>"
  );
}
function panel() {
  if (![1, 2, 8, 9].includes(page)) return;
  let d = one(),
    n = sel.size,
    l = layerNow(),
    ls = profile().layers,
    s = S.settings,
    ts = targets(),
    scroll = $("aside").scrollTop;
  if (placing && effectPage()) {
    $("aside").innerHTML = centrePanel(l);
    spatialBar();
    footer();
    return;
  }
  let content = sect(
    row(
      '<b class="grow clip">' +
        esc(
          tools === "LED"
            ? leds.size + " LEDs selected"
            : n > 1
              ? n + " selected"
              : d?.name || (effectPage() ? "All LEDs" : "Entire layout"),
        ) +
        "</b>",
      btn("identify", "", "Focus", "", "Identify for 2 seconds"),
      btn("solo", "Solo", "", isolate ? "active" : ""),
    ),
  );

  if (page === 1 && tools === "LED" && !placing) {
    content += sect(
      row(h("LED groups"), gap, btn("zoneSave", "Save", "Plus")),
      ...(S.zones || []).map((g, i) =>
        row(
          btn("zone:" + i, g.name, "", "grow clip"),
          btn("rmZone:" + i, "", "Trash2"),
        ),
      ),
      note(
        "Drag across lights to select. Use arrow keys to nudge the selection inside its components. Shift moves 10 units.",
      ),
      btn("resetPoints", "Reset selected positions"),
    );
  }
  if (effectPage()) {
    if(page===9)content+=sect(btn("designer","Ask for an effect","WandSparkles","primary grow"),note("Describe a look, preview it and save editable layers."));
    if(page===2) content += sect(
      btn("audioAll", "Audio meter · All LEDs", "SlidersHorizontal", "primary"),
    );
    content += sect(
      row(h("Layers"), gap, btn("new", "Layer", "Plus", "primary")),
      ...ls
        .map(
          (it, i) =>
            `<div data-a="layer:${i}" class="layer ${active === i ? "sel" : ""}"><i class="sw" style="background:${band(it)}"></i><div class="grow clip"><b>${esc(it.name)}</b><small>${it.target ? it.target.length + " LEDs" : "All LEDs"} · ${it.alpha}%</small></div>${btn("show:" + i, "", it.on ? "Eye" : "EyeOff", "", "Toggle layer")}</div>`,
        )
        .reverse(),
      row(
        btn("up", "", "ChevronUp", "", "Move layer up"),
        btn("down", "", "ChevronDown", "", "Move layer down"),
        btn("dup", "", "Copy", "", "Duplicate layer"),
        btn("del", "", "Trash2", "", "Delete layer"),
        gap,
        btn("rename", "Rename"),
      ),
    );
    if (page === 8) content += sect(h("LED targeting"), advancedEffects(l));
    else if (page === 9) content += creativeTools(l);
    else {
    const motion = l.mode === 34 ? settings(l).backdrop : l.mode;
    content += sect(
      row(h("Effect"), gap, btn("preset", "Save preset", "", "")),
      effectPicker(l.mode),
      l.mode===65?sect(note("Choose components in travel order. Select a numbered component again to remove it. An empty path uses all components."),
        ...S.devices.map((d,i)=>btn("route:"+i,((l.path||[]).includes(d.id)?((l.path.indexOf(d.id)+1)+" · "):"")+d.name,"",(l.path||[]).includes(d.id)?"active":"")),
        btn("clearRoute","Clear path")):"",
      l.mode===62?note("Bass hits launch rings from the effect centre. Offline preview uses a simulated beat."):"",
      l.mode === 34
        ? audioControls(l)
        : l.mode >= 35 && l.mode <= 39
          ? note(
              [
                "",
                "Responds to key activity. No key history is stored.",
                "Responds to mouse clicks.",
                "Requires Libre Hardware Monitor WMI.",
                "Requires Libre Hardware Monitor WMI.",
                "Samples 12 screen pixels locally.",
              ][l.mode - 34],
            )
          : "",
      isShow(motion)
        ? motionControls(l, motion)
        : editorBox(
            motion,
            l.mode === 34 ? "Background colours" : "Effect colours",
          ) +
            btn(
              "reverse",
              "Reverse direction",
              "RotateCw",
              l.reverse ? "active" : "",
            ),
      hasFade(motion)
        ? toggle("l.trueBlack", "Fade to black", l.trueBlack !== false)
        : "",
      range("l.brightness", "Brightness", l.brightness),
      range("l.speed", l.mode === 34 ? "Background speed" : "Speed", l.speed),
      range("l.alpha", "Opacity", l.alpha),
      toggle("l.transparentBlack", "Transparent black", l.transparentBlack !== false),
      field(
        "Blend mode",
        pick(
          "l.blend",
          ["Normal", "Screen", "Add", "Multiply"].map((k) => [k, k]),
          l.blend,
        ),
      ),
      isShow(motion) ? "" : range("l.angle", "Direction", l.angle, 360, 0, "°"),
      !isShow(motion) && !placing
        ? btn("centre", "Set effect centre", "Focus")
        : "",
      !isShow(motion) && !l.centre
        ? range("l.origin", "Wave origin", l.origin)
        : "",
      isShow(motion)
        ? ""
        : range("l.density", "Pattern scale", l.density, 400, 10),
      row(btn("copy", "Copy lighting"), btn("paste", "Paste")),
    );
    if (S.presets.length)
      content += sect(
        h("Saved presets"),
        ...S.presets.map((p, i) =>
          row(
            btn("use:" + i, p.name, "", "grow clip"),
            btn("rmPreset:" + i, "", "Trash2"),
          ),
        ),
      );
    }
  } else {
    if (d) {
      let g = groupOf(d);
      content += sect(
        row(
          h("Transform"),
          gap,
          btn(
            "lock",
            "",
            d.lock ? "Lock" : "LockOpen",
            d.lock ? "active" : "",
            "Lock position",
          ),
          btn("clone", "", "Copy", "", "Duplicate selection"),
          btn("remove", "", "Trash2", "", "Remove selection"),
        ),
        g
          ? row(
              '<b class="grow clip">' + esc(g.name) + "</b>",
              btn("renameGroup", "Rename"),
              btn("ungroup", "Detach"),
            )
          : n > 1
            ? btn("group", "Lock together", "Group")
            : "",
        field("Device name", inp("d.name", d.name)),
        '<div class="axisKey"><span>X</span><span>Y</span><span>Z</span></div>',

        row(
          ...["x", "y", "z"].map((k) =>
            field(
              "Move " + k.toUpperCase(),
              inp("d." + k, short(d[k]), "number", 'step="any"'),
            ),
          ),
        ),
        row(
          ...["rx", "ry", "rz"].map((k) =>
            field(
              "Rotate " + k[1].toUpperCase(),
              inp("d." + k, short(d[k]), "number", 'step="any"'),
            ),
          ),
        ),
        row(
          ...["w", "h"].map((k) =>
            field(
              k === "w" ? "Width" : "Height",
              inp("d." + k, short(d[k]), "number"),
            ),
          ),
        ),
        !mode3 ? btn("3d", "Edit in 3D", "Box") : "",
        mode3
          ? row(
              btn("mount:front", "Face"),
              btn("mount:top", "Top"),
              btn("mount:side", "Side"),
            )
          : "",
        row(
          btn("alignX", "Column"),
          btn("alignY", "Row"),
          btn("space", "Space"),
        ),
        toggle("d.off", "Mute this component", d.off),
      );
      let out = output(d);
      content += sect(
        h("LED routing"),
        field(
          "Hardware output",
          pick(
            "d.out",
            [
              ["", "Unassigned"],
              ...hw.outputs.map((o) => [o.key, o.name + " · " + o.n]),
              ...(!out && d.out ? [[d.out, "Saved · offline"]] : []),
            ],
            d.out,
          ),
        ),
        row(
          field("First LED", inp("d.start", d.start + 1, "number")),
          field(
            "Count",
            ["keyboard", "mouse"].includes(d.kind)
              ? "<b>" + cache.get(d.id).length + "</b>"
              : inp("d.n", d.n, "number"),
          ),
        ),
        toggle("d.reverse", "Reverse wiring", d.reverse),
        btn("split", "Configure device / split LEDs"),
        h("Calibration"),
        field("Channel order",pick("d.order",["RGB","RBG","GRB","GBR","BRG","BGR"].map(k=>[k,k]),d.order||"RGB")),
        ...["red","green","blue"].map(k=>range("d."+k,k.toUpperCase(),d[k]??100)),
        btn("resetChannels","Reset calibration"),
        btn("walk","Walk LEDs in order","Focus"),
        note("One white LED every half second. Use LED tools to correct addresses. Press again to stop."),
        note(
          out
            ? "Physical indices start at 1. Duplicate addresses pause output."
            : "Enable a vendor in Devices to see its outputs.",
        ),
      );
      if(tools==="LED"&&leds.size){
        const first=pos.find(p=>leds.has(p.key));
        content+=sect(range("cap.level","Selected LED brightness limit",first?.d.caps?.[first.i]??100),note("Applies to all selected LEDs. Set 100% to clear the limit."));
      }
      if (tools === "LED" && leds.size === 1) {
        let p = pos.find((p) => leds.has(p.key));
        if (p && p.d === d)
          content += sect(
            h(p.name),
            field(
              "Address on output",
              inp("address", p.idx + d.start + 1, "number"),
            ),
            btn("identify", "Identify LED", "Focus"),
            btn("resetmap", "Restore default mapping"),
          );
      }
    }
    content += sect(
      row(h("Components"), gap, btn("add", "", "Plus")),
      ...S.devices.map((o) =>
        row(
          btn(
            "sel:" + o.id,
            o.name,
            "",
            sel.has(o.id) ? "active grow clip" : "grow clip",
          ),
          btn("mute:" + o.id, "", enabled(o) ? "Eye" : "EyeOff"),
          btn("visibility:" + o.id, o.hidden ? "Show" : "Hide"),
        ),
      ),
    );
  }
  $("aside").innerHTML = content;
  for (const el of $("aside").querySelectorAll("[data-paint]")) {
    connectEditor(el, l, before, () => {
      dirty = true;
      persist();
      const sw = $("aside").querySelector(".layer.sel .sw");
      if (sw) sw.style.background = band(l);
    });
  }
  if (page === 8)
    $("#fxTarget").onchange = (e) => {
      const value = e.target.value;
      if (!value) return;
      const i = Number(value.slice(1));
      sel.clear();
      leds.clear();
      tools = "Device";
      if (value.startsWith("d")) sel.add(S.devices[i].id);
      if (value.startsWith("z")) {
        tools = "LED";
        leds = new Set(S.zones[i].keys);
        sel = new Set(pos.filter((p) => leds.has(p.key)).map((p) => p.d.id));
      }
      before();
      l.target = targets().length ? targets() : null;
      refresh();
    };
  spatialBar();
  $("aside").scrollTop = scroll;
  footer();
}
function firefly() {
  return models.find((n) => n.startsWith("Razer Firefly"));
}
function labelMat() {
  const model = firefly();
  if (!model || !S.settings.autoModel) return;
  const d = S.devices.find(
    (d) =>
      d.kind === "mat" &&
      d.name === "Mouse mat" &&
      !d.manual &&
      (!d.out || d.out.startsWith("0-2-")),
  );
  if (d) d.name = model;
}
function matPanel() {
  const s = S.settings,
    model = firefly(),
    o = hw.outputs.find(matOutput),
    d =
      S.devices.find((d) => d.kind === "mat" && o && d.out === o.key) ||
      S.devices.find((d) => d.kind === "mat"),
    mapped = d && output(d),
    disabled = !s.vendors[0] || (s.usb && s.usbOnly),
    occupied = o && S.devices.some((p) => p.out === o.key);
  return card(
    row(
      h("Mouse mat"),
      gap,
      btn(
        "showMat",
        !d ? "Restore mat" : d.hidden ? "Show mat" : "View in Layout",
      ),
      live && disabled && !mapped
        ? btn("enableMat", "Enable Chroma", "Radio", "primary")
        : "",
      live && mapped ? btn("probe:" + hw.outputs.indexOf(mapped), "Test") : "",
      live && o && !occupied && d && !d.out
        ? btn("assignMat", "Map to Chroma")
        : "",
    ),
    note(
      [
        model ? model + " detected via USB" : "Firefly not detected via USB",
        !d
          ? "Missing from Layout"
          : d.hidden
            ? "Hidden in Layout"
            : d.n + " zones",
        !live
          ? "Preview only"
          : mapped
            ? "Mapped to " + title(mapped)
            : disabled
              ? "Enable Chroma to control the keyboard, mouse and mat."
              : !o
                ? "Waiting for Chroma. Check Synapse and rescan."
                : occupied
                  ? "Chroma output already assigned."
                  : "Chroma available",
      ].join(" · "),
    ),
  );
}
let aiSetup={busy:false,message:""};
let prefsTab=0, adapterSizes=[], diagnostics=null, addons=Array(9).fill("missing"), addonBusy=false, addonMessage="";
function adapterRequest(action,id,input=""){
 if(offline||addonBusy)return;
 addonBusy=true;
 addonMessage=action==="download"?"Downloading and checking the adapter…":"Working…";
 pagesUI();
 send("adapter",{action,id,input});
}
function importAdapter(id){
 const file=document.createElement("input");
 file.type="file";file.accept=".dll";
 file.onchange=()=>{
  const f=file.files[0];if(!f)return;
  if(f.size>5242880)return toast("Adapter file is too large");
  const reader=new FileReader();
  reader.onload=()=>adapterRequest("install",id,reader.result.split(",")[1]);
  reader.onerror=()=>toast("File could not be read");
  reader.readAsDataURL(f);
 };
 file.click();
}
function preferences(s){
  const tabs=["General","Lighting","Performance","Canvas","Integrations","Local AI","Updates"];
  const bar='<div class="prefNav" role="group" aria-label="Settings categories">'+tabs.map((name,i)=>
    '<button data-a="pref:'+i+'" aria-pressed="'+(i===prefsTab)+'">'+name+'</button>').join("")+'</div>';
  const group=(name,icon,...rows)=>'<section><h2>'+ic(icon)+name+'</h2>'+rows.join("")+'</section>';
  const line=(name,value,hint="",tag="div")=>'<'+tag+' class="prefRow"><span>'+name+(hint?'<small>'+hint+'</small>':'')+'</span>'+value+'</'+tag+'>';
  const sw=(key,name,hint="",value=s[key])=>line(name,'<input type="checkbox" role="switch" data-k="s.'+key+'" aria-label="'+name+'" '+(value?'checked':'')+'>',hint,"label");
  const slider=(key,name,max,min,unit,hint="",v=s[key])=>line(name,
    '<span class="prefSlider">'+inp("s."+key,v,"range",'min="'+min+'" max="'+max+'"')+'<output data-u="'+unit+'">'+v+unit+'</output></span>',hint,"label");
  const choice=(key,name,values,value,hint)=>line(name,pick("s."+key,values,value).replace('aria-label="s.'+key+'"','aria-label="'+name+'"'),hint,"label");
  let body="";
  switch(prefsTab){
    case 0:
      body=group("Appearance","WandSparkles",
        line("Highlight colour",row(inp("s.highlight",highlight(),"color").replace('aria-label="s.highlight"','aria-label="Highlight colour"') ,btn("defaultHighlight","Reset")),"Changes controls and selection outlines. LED colours stay the same."))+
      group("Startup & tray","Power",
        sw("startup","Launch when I sign in","Start Studio automatically with Windows."),
        sw("startMin","Start minimised"),
        offline?"":sw("minTray","Minimise to tray","Click the tray icon to reopen Studio."),
        offline?"":sw("closeTray","Close to tray","Keep lighting running when you close the window."),
        sw("hotkey","Toggle PC lights","Use Ctrl + Shift + F10 from any app."))+
      group("Workspace","Save",
        line("Layout and profiles",btn("export","Back up","Save"),"Save a copy of your layout, profiles and LED mappings."),
        line("Restore a backup",btn("import","Restore","Upload"),"Replaces your project and pauses live output."),
        offline?"":line("Previous session",btn("recover","Recover"),"Restores the automatic backup from before the first change this session."),
        line("Settings and logs",btn("folder","Open folder")))+
      '<div class="prefActions">'+btn("tray","Hide in tray")+btn("quit","Exit Studio","Power")+'</div>';
      break;
    case 1:
      body=group("Lighting output","Lightbulb",
        offline?note("Hardware is disabled in offline preview."):sw("live","Live output","Send colours to enabled controllers.",live),
        slider("fps","Lighting refresh rate",60,5," FPS"),
        sw("retry","Reconnect on failure","Retry failed connections and rescan after system sleep or a device change."),
        sw("events","Local event lighting","Use an Event node with an adapter from the Integrations folder."))+
      group("Controller limits","Cpu",
        ...["razerHz","auraHz","cueHz","fusionHz","msiHz","logiHz","winHz","steelHz","wledHz","goveeHz","hueHz","cmHz"].map((key,i)=>[7,9,10].includes(i)||i>=3&&addons[i-3]!=="installed"?"":choice(key,["Razer","ASUS Aura","Corsair iCUE",...integrations.map(x=>x[0])][i],i===3?[[5,"5 FPS"],[10,"10 FPS"]]:[[0,"Follow lighting rate"],...[5,10,15,20,30,45,60].map(n=>[n,n+" FPS"])],s[key]??(i===3?5:i===4?10:0),hw.status[i]?.[0]?"Connected":"Offline")),
        slider("watts","Estimated power cap",150,0," W","0 W disables the limit. Assumes 0.3 W per white LED. Check your controller rating.",s.watts||0));
      break;
    case 2:
      body=group("System & lighting","Cpu",'<div id="stats">Waiting for readings…</div>',
        line("Lighting benchmark",btn("benchmark","Run benchmark"),"Usage is system-wide. Controller times measure driver calls."))+
      group("Preview & gaming","SlidersHorizontal",
        choice("previewFps","Preview refresh rate",[15,30,60].map(n=>[n,n+" FPS"]),s.previewFps||30),
        sw("gaming","Gaming mode","Cap the preview at 15 FPS while keeping the lighting rate unchanged."),
        sw("autoGaming","Automatic gaming optimisation","Limit the preview when RTSS or a linked game is detected.",s.autoGaming!==false),
        sw("showFps","Show FPS","Game FPS requires RTSS. Readings stay visible for 10 seconds."),
        sw("disableGpu","Disable GPU acceleration","Restart Studio to apply this change."))+
      group("Background rendering","Layers",
        sw("headless","Unload editor when minimised","Lighting and Stream Deck stay active. Reopening clears undo history.",s.headless!==false),
        sw("idleSleep","Sleep on static colours","Pause background frame generation until lighting changes. Stream Deck remains available.",s.idleSleep!==false),
        sw("separate","Separate rendering process","Runs while the editor is unloaded. Leave off to minimise overhead."),
        slider("cpuBudget","Background work budget",100,5,"%","Lower values can reduce lighting FPS.",s.cpuBudget??100));
      break;
    case 3:
      body=group("Grid & alignment","Grid3X3",sw("snap","Snap edges and centres"),
        slider("grid","Grid size",32,0," units"),slider("gap","Fan spacing",60,0," units"))+
      group("Case & components","Box",sw("case","Corsair 4000D chassis"),sw("glass","Show glass in 3D"),
        line("Rear intake fans",btn("rearBank","Place fans","Plus")),line("Custom component",btn("obj","Import OBJ","Box")),
        line("Restore PC layout",btn("reset","Restore layout"),"Resets the arrangement and clears hardware assignments."));
      break;
    case 4:
      body=group("Optional RGB adapters","Radio",
        line("Controller diagnostics",btn("diagnostics","Check now"),"Check SDK files, USB revision numbers and possible conflicts."),diagnostics?diagnosticPanel():"",
        note("Install only what you use. Choose one provider per device. After enabling, open Devices to map outputs."),
        note(offline?"Open the desktop app to install adapters.":esc(addonMessage||"Downloads come from this version’s GitHub release. Install file accepts a matching XXII adapter DLL.")),
        ...integrations.map(([name,desc],i)=>{
          const state=addons[i], installed=state==="installed", enabled=installed&&s.vendors[i+3];
          const label=({installed:"Installed",missing:"Not installed",outdated:"Replace for this version",unavailable:"Unavailable in this build"})[state];
          const tools=offline||addonBusy||state==="unavailable"?"":row(
            installed?toggle("vendor."+(3+i),"Enable",!!enabled):btn("download:"+i,state==="outdated"?"Update":"Download","Download","primary")+btn("install:"+i,"Install file"),
            state!=="missing"&&!enabled?btn("remove:"+i,"Remove"):"",
            installed&&!enabled&&i>=5&&i<=7?btn("setupAdapter:"+i,"Configure"):"",
            i<3?btn("vendor:"+i,"Vendor SDK"):"");
          return '<div class="sdkLine"><div><b>'+name+'</b> · '+label+(adapterSizes[i]?' · 0.14.1 β1 · '+(adapterSizes[i]/1048576).toFixed(2)+' MB':'')+'<small>'+esc(desc)+'</small>'+
            (i===2&&enabled?toggle("s.logiKeyboard","Per-key keyboard mode · 21 × 6",s.logiKeyboard):"")+
            (enabled?'<div class="sdkMessage">'+esc(!live?"Live output paused":hw.status[i+3]?.[1]||"Waiting for SDK…")+'</div>':"")+
            '</div>'+tools+'</div>';
        }),
        '<details><summary>Other brands · compatible outputs</summary>'+note("These routes use an existing connection. They do not install or access the manufacturer’s software.")+
          routes.map(([name,desc],i)=>line(name,btn("routeVendor:"+i,"Find outputs"),desc)).join("")+'</details>',
        line("Vendor libraries",offline||addonBusy?"":btn("folder:0","Open SDK folder"),"Place official x64 vendor DLLs here, then rescan in Devices. Disable an adapter before removing it."));
      break;
    case 5:{
      const percent=aiSetup.message?.match(/(\d+)%$/);
      body=group("Local AI","WandSparkles",
        line("Ollama + Qwen 2.5 3B",offline?"":aiSetup.busy?btn("aiCancel","Cancel"):btn("aiInstall","Download & set up","Download","primary"),
          offline?"Setup is available in the Windows app.":"Up to 3.7 GB to download on a fresh PC. Setup checks for existing files first. Allow extra space for extraction."),
        '<div class="aiStatus" role="status">'+esc(aiSetup.message||"Optional. Offline effects work without a download.")+
           (aiSetup.busy?'<progress aria-label="Local AI setup" max="100" '+(percent?'value="'+percent[1]+'"':'')+'></progress>':"")+'</div>',
        offline||aiSetup.busy?"":line("Already installed?",btn("aiCheck","Check now"),"Check for an installed runtime and models without downloading anything."))+
       group("Using Local AI","Power",
        line("Start on demand",offline||aiSetup.busy?"":btn("aiOpen","Open creator","WandSparkles"),"Choose Local AI in the effect creator to start a private Ollama session."),
        line("Close after saving","","Save only, Save & apply, switching to Offline or closing the creator stops the session started by XXII. Other Ollama sessions stay open."),
        line("Keep downloads","","The runtime and model stay on disk for next time. XXII does not start Ollama when you launch Studio."));
      break;
    }
    case 6:
      body=group("Software updates","Download",
        line("XXII ARGB Studio",btn("update","Check for updates","Download","primary"),"Installed version 0.14.1 beta 1"),
        choice("channel","Update channel",[["stable","Stable"],["beta","Beta"]],s.channel,"Choose Beta to receive prereleases."),
        sw("updates","Check at startup"));
  }
  return '<div class="prefs">'+bar+body+'</div>';
}
function diagnosticPanel(){
 const {apps,files,usb}=diagnostics;
 return '<div class="sdkMessage">'+[
 "Possible conflicts · "+(apps.join(", ")||"No known competing programs detected"),
 "SDK files present · "+(files.join(", ")||"None of the optional SDK files found"),
 "USB device revisions · "+(usb.join(", ")||"No supported HID revision reported"),
 "A running process alone does not prove a conflict. USB revision values may differ from firmware versions."
 ].map(t=>"<p>"+esc(t)+"</p>").join("")+"</div>";
}
const routes=[
 ["ASRock Polychrome","Use Chroma Link after enabling compatible Chroma Connect sync, or select a Windows lighting endpoint."],
 ["Lian Li L-Connect","For a wired controller with motherboard sync enabled, map its connected ARGB header."],
 ["Thermaltake RGB Plus","Choose a compatible Chroma Link connection, Windows endpoint or wired sync header."],
 ["NZXT CAM","Choose a Windows endpoint or a supported header driving the lights. Proprietary CAM controllers are excluded."],
 ["HyperX NGENUITY","Select a Windows Dynamic Lighting endpoint exposed by your device."]
];
function routeVendor(i){
 const [name,help]=routes[i];
 const outputs=hw.outputs.filter(o=>o.vendor===6||([0,2].includes(i)&&o.vendor===0&&o.index===5&&!o.key.startsWith("usb-"))||
 ([1,2,3].includes(i)&&(o.key.startsWith("usb-")||[1,2,3,4].includes(o.vendor))&&!isGpu(o)));
 const content=note(help)+note("Choose only the output physically connected to your device. These are candidates, not confirmed brand matches.");
 if(!outputs.length)return modal(name,content+note("No matching connection. Enable the required adapter or controller, then rescan."),"Open Devices",()=>act("page:3"));
 modal(name,content+'<select name="route">'+opts(outputs.map(o=>[o.key,o.name+" · "+o.n+" addresses"]),outputs[0].key)+'</select>',"Map output",v=>{
 const o=hw.outputs.find(o=>o.key===v.route);if(!o)return toast("Output disconnected");
 setTimeout(()=>{act("page:3");mapOutput(o)},0);
 });
}
const integrations=[
 ["Gigabyte RGB Fusion","Legacy motherboard zones only. Requires the official x64 GLedApi.dll and compatible hardware."],
 ["MSI Mystic Light","One colour per device group. Requires MSI Center with Mystic Light and the x64 MysticLight_SDK_x64.dll."],
 ["Logitech G HUB","Requires G HUB with game lighting enabled and the x64 LogitechLedEnginesWrapper.dll. Choose one colour for all lights or a keyboard matrix."],
 ["Windows Dynamic Lighting","Windows HID LampArray devices. Keep Studio in the foreground. Windows controls availability."],
 ["SteelSeries GG","Requires GameSense in GG Engine. One colour for per-key keyboards and up to five RGB zones. Limited to 5 FPS."],
 ["WLED","Local UDP realtime output on port 21324. Enter the strip address and LED count. Enable realtime reception in WLED."],
 ["Govee","One LAN-enabled light. Turn on LAN Control in Govee Home. Uses local UDP at up to 2 FPS."],
 ["Philips Hue","One colour light via HTTPS. Requires a bridge ID, local application key, numeric light ID and official huebridge_cacert.pem in the SDK folder. Up to 2 FPS."],
 ["Cooler Master","Compatible MasterKeys, MasterMouse and selected CK, MK, MM and SK devices. Requires official x64 SDKDLL.dll v28. One colour per device."]
];
function extraConnections(s){
 const rows=integrations.map(([name,desc],idx)=>{
  if(addons[idx]!=="installed")return "";
  const i=idx+3, enabled=!!s.vendors[i], status=hw.status[i];
  return '<div class="sdkLine"><div>'+toggle("vendor."+i,name,enabled)+
    '<small>'+esc(desc)+'</small>'+
    (i===5&&enabled?toggle("s.logiKeyboard","Per-key keyboard mode · 21 × 6",s.logiKeyboard):"")+
    (enabled?'<div class="sdkMessage">'+esc(!live?"Live output paused":status?.[1]||"Waiting for SDK…")+'</div>':"")+
    '</div><span class="tag '+(enabled&&live&&status?.[0]?"on":"")+'">'+(!enabled?"Off":!live?"Paused":status?.[0]?[5,6].includes(idx)?"UDP ready":"Connected":"Offline")+'</span></div>';
 }).join("");
 const outputs=hw.outputs.map((o,i)=>{
  if(o.vendor<3)return "";
  const mapped=S.devices.filter(d=>d.out===o.key);
  return '<div class="sdkLine"><div><b>'+esc(o.name)+'</b><small>'+o.n+' addresses · '+esc(mapped.length?mapped.map(d=>d.name).join(", "):"Unassigned")+'</small></div>'+
   row(mapped.length?btn("probe:"+i,"Test")+btn("effectFor:"+i,"Effect"):btn("addOutput:"+i,"Add to layout","Plus","primary"),btn("map:"+i,"Map"))+'</div>';
 }).join("");
 return card(row(ic("Radio"),h("Additional RGB connections")),btn("manageAdapters","Manage integrations"),rows,
  outputs?h("Available outputs")+outputs+note("Add to layout creates a component with the reported LED count. Map assigns existing components in wiring order. Unused positions on assigned outputs turn black."):"");
}
function addOutput(o){
 if(!live||!o||o.vendor<3||S.devices.some(d=>d.out===o.key))return toast("Choose an available unassigned output");
 if(S.devices.length>=180||S.devices.reduce((sum,d)=>sum+d.n,0)+o.n>24000||o.n<1||o.n>2048)return toast("Layout capacity exceeded");
 const kind=({1:"ram",2:"gpu",3:"ring",5:"panel",6:"panel",7:"mat"})[o.kind]||"strip";
 const x=Math.max(250,...S.devices.map(d=>d.x+d.w/2))+190;
 const d=part(kind,o.name,x,0,0,{n:o.n,out:o.key,manual:true});
 if(o.kind===5){d.w=420;d.h=120}
 if(o.n===1){d.w=76;d.h=36}
 before();S.devices.push(d);focusD(d);fit();
}
function pagesUI() {
  let s = S.settings,
    vendors = ["Razer Chroma", "ASUS Aura", "Corsair iCUE"],
    html = "";
  if (page === 7) html = rooms.render();
  if (page === 0)
    html =
      '<div class="card hero"><span class="kicker">Active profile</span><h1>' +
      esc(profile().name) +
      "</h1><p>" +
      S.devices.length +
      " components · " +
      pos.length +
      " addressable positions · " +
      profile().layers.length +
      " layers</p>" +
      row(
        btn("page:1", "Open layout", "ArrowRight", "primary"),
        btn("page:2", "Edit effects", "SlidersHorizontal"),
      ) +
      "</div>" +
      grid(
        ...[
          [
            1,
            "Layout",
            "Drag components, group devices and switch between 2D and 3D.",
          ],
          [3, "Hardware", "Check SDK status and assign physical LED ranges."],
          [4, "Profiles", "Save and switch between layered designs."],
        ].map(([i, n, m]) =>
          card(
            row(ic(symbols[i]), h(n)),
            "<p>" + m + "</p>",
            btn("page:" + i, "Open " + n.toLowerCase()),
          ),
        ),
      ) +
      card(
        h("Quick start"),
        note(
          "Select devices with Ctrl + click. Press Ctrl + G to move them together. In LED mode, drag a box or paint a selection, then add a layer. Use Solo to check its coverage.",
        ),
      );
  if (page === 3)
    html =
      row(h("Connections"), gap,btn("identifyAll",sequence?"Stop test":"Identify all","Focus"),btn("diagnostics","Check conflicts"), btn("scan", "Rescan", "Radio")) +
      (diagnostics?card(diagnosticPanel()):"")+extraConnections(s) +
      card(
        row(
          h("Razer ARGB + ROG GPU"),
          gap,
          btn(
            "connectPC",
            live && s.usb && s.vendors[1] ? "Reconnect both" : "Connect both",
            "Radio",
            "primary",
          ),
        ),
        toggle(
          "s.linkPc",
          "Auto-map free Razer ports and a single Aura GPU",
          s.linkPc === true,
        ),
        pcOptions(),
        note(
          "Test shows a steady warm white for two seconds on one output. Effect adds a layer for that output only.",
        ),
      ) +
      matPanel() +
      note(
        (models.length
          ? "Detected via USB · " + models.join(" · ")
          : "No matching Razer USB models found.") +
          " Chroma lists output groups, including groups without a connected peripheral. Enable live output to scan.",
      ) +
      grid(
        ...vendors.map((n, i) =>
          card(
            row(ic("Cpu"), h(n)),
            toggle("vendor." + i, "Enable control", s.vendors[i]),
            '<p id="v' +
              i +
              '">' +
              esc(hw.status[i]?.[1] || "Offline") +
              "</p>",
          ),
        ),
      ) +
      card(
        h("Razer lighting"),
        toggle("s.autoModel", "Use detected Huntsman model", s.autoModel),
        toggle(
          "s.extended",
          "Extended 8 × 24 keyboard and wrist rest",
          s.extended,
        ),
        s.extended
          ? toggle(
              "s.rawGrid",
              "Show all 60 SDK perimeter cells for calibration",
              s.rawGrid,
            )
          : "",
        note(
          "The default edge layout follows the screenshot. SDK assignments are provisional. Switching perimeter modes resets keyboard address corrections and changes the LED selection indices. Use LED mode in Arrange to identify and correct individual addresses. The Basilisk preset maps 13 zones.",
        ),
        toggle("s.usb", "Use the six-port Razer USB hub", s.usb),
        s.usb
          ? toggle(
              "s.usbOnly",
              "Controller only · leave Chroma peripherals alone",
              s.usbOnly,
            ) +
              note(
                "Direct USB sends all six ports. Unassigned pixels are black. Close conflicting controller effects if output flickers. Set 66 only on the port that has 66 LEDs.",
              ) +
              grid(
                ...s.counts.map((n, i) =>
                  field(
                    "Port " +
                      (i + 1) +
                      " · detected " +
                      (hw.counts?.[i] ?? "—"),
                    inp(
                      "count." + i,
                      n ?? "",
                      "number",
                      'placeholder="Auto" min="0" max="80"',
                    ),
                  ),
                ),
              )
          : "",
      ) +
      card(
        h("Physical outputs"),
        ...hw.outputs.map((o, i) => o.vendor>=3?"":
          row(
            '<span class="grow clip">' +
              esc(o.name) +
              " · " +
              o.n +
              " addresses</span>",
            btn("map:" + i, "Map output"),
          ),
        ),
        hw.outputs.some(o=>o.vendor<3)
          ? ""
          : note(
              "Enable the required vendor. No hardware is changed in offline preview.",
            ),
      ) +
      card(
        h("Component assignments"),
        ...S.devices.map((d) =>
          row(
            '<b class="grow clip">' +
              esc(d.name) +
              '</b><small class="clip">' +
              esc(
                output(d)?.name || (d.out ? "Saved · offline" : "Unassigned"),
              ) +
              "</small>",
            btn("sel:" + d.id, "Edit layout"),
          ),
        ),
      );
  if (page === 4)
    html =
      row(
        h("Lighting profiles"),
        gap,
        btn("addProfile", "New profile", "Plus", "primary"),
        btn("exportProfile", "Export", "Download"),
        btn("importProfile", "Import", "Upload"),
      ) +
      card(
        row(
          h("ARGB showcase"),
          gap,
          btn("addNewShows", "Add new 8", "Plus", "primary"),
          btn("addShows", "Add all 15"),
        ),
        note(
          "Add only the latest eight or all showcase effects to Cycle Profile. Studio skips profiles you already have.",
        ),
      ) +
      grid(
        ...S.profiles.map((p, i) =>
          card(
            row(
              h(p.name),
              gap,
              i === S.slot ? '<span class="tag">Active</span>' : "",
            ),
            '<div class="band" style="background:linear-gradient(90deg,' +
              p.layers.flatMap(layerColours).join(",") +
              ')"></div><p>' +
              p.layers.length +
              " layers · " +
              esc(names[p.layers[0].mode]) +
              "</p>",
            field(
              "Auto switch for executable",
              inp("exe." + i, p.exe || "", "text", 'placeholder="game.exe"'),
            ),
            row(
              btn("profile:" + i, "Apply", "", i === S.slot ? "active" : ""),
              btn("pname:" + i, "Rename"),
              btn("pdup:" + i, "", "Copy"),
              btn("pdel:" + i, "", "Trash2"),
            ),
          ),
        ),
      ) +
      card(
        toggle(
          "s.auto",
          "Switch profiles when the foreground program changes",
          s.auto,
        ),
        toggle("s.returnProfile","Return to previous profile on game focus loss",s.returnProfile),
        range("s.transition", "Transition time", s.transition, 2500, 0, " ms"),
        note(
          "Profiles share one device layout. Export a workspace backup in Settings to include your layout and mappings.",
        ),
      );
  if (page === 5)
    html =
      card(
        h("Stream Deck"),
        "<p>Install the bundled plugin. Drag a Toggle, On or Off action from XXII ARGB onto a key. Studio can stay in the tray.</p>",
        powerRow("all", "All Lights"),
        powerRow("", "PC Lights"),
        powerRow("backlight", "PC Backlight"),
        row(
          btn("cycleprofile", "Cycle Profile", "Layers"),
          "<small>" +
            esc(profile().name) +
            " · " +
            (S.slot + 1) +
            " of " +
            S.profiles.length +
            "</small>",
        ),
        note(
          "Cycle Profile moves to the next saved Studio profile and wraps back to the first.",
        ),
        "<small>PC Lights controls the components in Layout. PC Backlight controls all configured Genio lights. Mixed groups switch off first. Status follows Studio’s last known power state.</small>",
        note(
          "Use the numbers below for Stream Deck. Effect numbers stay the same across menu categories. The plugin only controls the main app. Preview uses an isolated folder.",
        ),
      ) +
      grid(
        ...[
          ["Profiles", S.profiles],
          ["Devices", S.devices],
          ["Groups", Object.values(S.groups)],
          ["Layers", profile().layers],
          ["Effects", names.map((name) => ({ name }))],
        ].map(([n, arr]) =>
          card(
            h(n),
            ...arr.map((v, i) =>
              row(
                "<small>" + String(i + 1).padStart(2, "0") + "</small>",
                esc(v.name),
              ),
            ),
            !arr.length ? note("No groups yet.") : "",
          ),
        ),
      );
  if (page === 6) html = preferences(s);
  $(".scroll").innerHTML = '<div class="content">' + html + "</div>";
  if(page===6)renderStats();
}
function modal(title, html, ok, fn) {
  dialog.innerHTML =
    "<form>" +
    h(title) +
    html +
    row(
      gap,
      btn("cancel", "Cancel"),
      '<button class="primary">' + esc(ok) + "</button>",
    ) +
    "</form>";
  dialog.querySelector("form").onsubmit = (e) => {
    e.preventDefault();
    let values = Object.fromEntries(new FormData(e.target));
    if (fn(values) !== false) dialog.close();
  };
  dialog.showModal();
}
function ask(title, v, fn) {
  modal(
    title,
    '<input name="name" maxlength="48" required value="' + esc(v) + '">',
    "Save",
    (o) => {
      if (!o.name.trim()) return false;
      before();
      fn(o.name.trim());
      refresh();
    },
  );
  dialog.querySelector("input").select();
}
function add() {
  modal(
    "Add component",
    field(
      "Type",
      '<select name="kind">' +
        opts(
          Object.keys(types).map((k) => [k, k === "mat" ? "Mouse mat" : k]),
          "fan",
        ) +
        "</select>",
    ) +
      field("Name", '<input name="label" placeholder="Optional">') +
      field(
        "LED count",
        '<input name="count" type="number" min="1" max="2048" placeholder="Use preset">',
      ) +
      note("Keyboard and mouse use their preset zone counts."),
    "Add",
    (v) => {
      before();
      let d = part(
        v.kind,
        v.label.trim() || v.kind + " " + (S.devices.length + 1),
        -380,
        -80,
      );
      if (v.count && !["keyboard", "mouse"].includes(d.kind)) d.n = +v.count;
      S.devices.push(d);
      focusD(d);
      fit();
    },
  );
}
function focusD(d) {
  placing = false;
  page = 1;
  tools = "Device";
  sel = new Set(expand([d]).map((d) => d.id));
  leds.clear();
  hidden = false;
  refresh();
}
function suppressOutput(o) {
  if (o)
    S.settings.skipPc = [...new Set([...(S.settings.skipPc || []), o.key])];
}
function autoRoute() {
  return (
    live &&
    S.settings.linkPc === true &&
    linkPC(
      S,
      hw.outputs.filter((o) => !(S.settings.skipPc || []).includes(o.key)),
    )
  );
}
function deviceMenu(d, x, y) {
  document.querySelector("#deviceMenu")?.remove();
  const m = document.createElement("div");
  m.id = "deviceMenu";
  Object.assign(m.style, {
    position: "fixed",
    zIndex: 1000,
    left: Math.max(0, Math.min(x, innerWidth - 220)) + "px",
    top: Math.max(0, Math.min(y, innerHeight - 250)) + "px",
    background: "#222229",
    border: "1px solid #555",
    padding: "8px",
    display: "grid",
    gap: "5px",
    width: "210px",
  });
  const add = (label, fn) => {
    const b = document.createElement("button");
    b.textContent = label;
    b.onclick = () => {
      m.remove();
      fn();
    };
    m.append(b);
  };
  add("Edit type / split LEDs", () => configureDevice(d));
  if (output(d)) add("Map existing components", () => mapOutput(output(d), d));
  add("Test LEDs", () => {
    focusD(d);
    sel = new Set([d.id]);
    testEnd = performance.now() / 1000 + 2;
    dirty = true;
  });
  add("Rename", () => ask("Rename device", d.name, (v) => (d.name = v)));
  add("Move in 3D", () => {
    focusD(d);
    setHandle("translate");
  });
  add("Rotate in 3D", () => {
    focusD(d);
    setHandle("rotate");
  });
  add("Rotate 90°", () => {
    if (expand([d]).some((p) => p.lock))
      return toast("Unlock the selection to rotate it");
    before();
    editPose(expand([d]), "rz", d.rz + 90);
    refresh();
  });
  add(d.hidden ? "Show" : "Hide from layout", () => {
    before();
    d.hidden = !d.hidden;
    refresh();
  });
  document.body.append(m);
  m.style.maxHeight = "96vh";
  m.style.overflow = "auto";
  m.style.top =
    Math.max(0, Math.min(y, innerHeight - m.offsetHeight - 4)) + "px";
  setTimeout(
    () =>
      document.addEventListener(
        "pointerdown",
        (e) => {
          if (!m.contains(e.target)) m.remove();
        },
        { once: true },
      ),
    0,
  );
}
function configureDevice(d) {
  if (!d) return;
  if (["keyboard", "mouse"].includes(d.kind)) return mapOutput(output(d), d);
  const outputKey = d.out;
  const o = output(d),
    existing = d.out
      ? S.devices
          .filter((p) => p.out === d.out)
          .sort((a, b) => a.start - b.start)
      : [d];
  if (existing.some((p) => ["keyboard", "mouse"].includes(p.kind)))
    return toast("Use the hardware mapping editor for peripherals");
  const total = o?.n || Math.max(...existing.map((p) => p.start + p.n));
  let rows = existing.map((p) => ({
      id: p.id,
      kind: p.kind,
      name: p.name,
      n: p.n,
      start: p.start,
    })),
    at = existing.indexOf(d);
  const choices = Object.keys(types).filter(
    (k) => !["keyboard", "mouse"].includes(k),
  );
  const maxParts = 180 - S.devices.length + existing.length;
  const describe = (k) =>
    ({ ram: "RAM", gpu: "GPU", pump: "CPU pump" })[k] ||
    k[0].toUpperCase() + k.slice(1);
  const manual = rows.some(
    (r, i) => r.start !== (i ? rows[i - 1].start + rows[i - 1].n : 0),
  );
  dialog.innerHTML = `<form id="mappingForm">
    ${row(h("Configure devices"), gap, "<b>" + total + " LEDs</b>")}
    <small>${esc(o ? title(o) : d.name)}</small>
    <div class="fanSplit">
      ${field("Fans", '<input type="number" id="fanQty" min="1" max="' + Math.min(total, maxParts) + '" value="' + Math.min(3, total, maxParts) + '">')}
      ${field("LEDs per fan", '<input type="number" id="fanSize" min="1" max="2048">')}
      <button type="button" id="makeFans">Split into fans</button>
    </div>
    <small id="splitHint"></small>
    <div class="row"><button type="button" id="addMapping">+ Add device</button>${gap}
    <label class="toggle"><input type="checkbox" id="manual" ${manual ? "checked" : ""}>Manual addresses</label></div>
    <div id="mappingRows"></div>
    <b id="mappingStatus"></b><div id="mappingDots"></div>
    <small id="previewStatus"></small>
    <div class="row">${gap}<button type="button" id="cancelMapping">Cancel</button><button class="primary" id="applyMapping">Apply</button></div></form>`;
  const equal = () => {
    const n = +$("#fanQty").value;
    $("#fanSize").value = n > 0 ? Math.floor(total / n) : "";
  };
  function hint() {
    const n = +$("#fanQty").value,
      k = +$("#fanSize").value,
      left = total - n * k;
    const bad = !(
      Number.isInteger(n) &&
      Number.isInteger(k) &&
      n > 0 &&
      k > 0 &&
      n <= maxParts &&
      k <= 2048 &&
      left >= 0
    );
    $("#makeFans").disabled = bad;
    $("#splitHint").textContent = bad
      ? "Choose a fan count and LED size that fit this output."
      : n +
        " × " +
        k +
        " = " +
        n * k +
        " LEDs · " +
        left +
        " spare. Replaces the draft below.";
    $("#splitHint").classList.toggle("bad", bad);
  }
  equal();
  hint();
  $("#fanQty").oninput = () => {
    equal();
    hint();
  };
  $("#fanSize").oninput = hint;
  for (const id of ["fanQty", "fanSize"]) {
    const el = $("#" + id);
    el.onkeydown = (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        $("#makeFans").click();
      }
    };
    el.onblur = () => {
      if (!el.validity.valid) {
        equal();
        hint();
      }
    };
  }
  // The quick split is an independent helper, not a required mapping field.
  $("#mappingForm").noValidate = true;
  const update = () => {
    const occupied = new Map();
    let next = 0,
      error = !rows.length ? "Add at least one device." : "";
    const invalid = new Set();
    rows.forEach((r, i) => {
      if (!$("#manual").checked) r.start = next;
      next = r.start + r.n;
      const el = $("#mappingRows").children[i];
      el.classList.toggle("current", i === at);
      el.querySelector(".mapEnd small").textContent =
        r.n > 0 ? "LED " + (r.start + 1) + "–" + next : "Enter count";
      if (
        !Number.isInteger(r.n) ||
        r.n < 1 ||
        r.n > 2048 ||
        !Number.isInteger(r.start) ||
        r.start < 0 ||
        next > total
      ) {
        error ||=
          "Device " +
          (i + 1) +
          " needs a valid range within LEDs 1–" +
          total +
          ".";
        invalid.add(i);
        return;
      }
      for (let j = r.start; j < next; j++) {
        if (occupied.has(j)) {
          error ||=
            "Devices " +
            (occupied.get(j) + 1) +
            " and " +
            (i + 1) +
            " overlap at LED " +
            (j + 1) +
            ".";
          invalid.add(i);
          invalid.add(occupied.get(j));
        }
        occupied.set(j, i);
      }
    });
    const r = rows[at];
    if (
      rows.length > maxParts ||
      S.devices
        .filter((p) => !existing.includes(p))
        .reduce((v, p) => v + p.n, 0) +
        rows.reduce((v, p) => v + p.n, 0) >
        24000
    )
      error = "This exceeds the workspace device or LED limit.";
    for (const [i, el] of Array.from($("#mappingRows").children).entries())
      el.classList.toggle("invalid", invalid.has(i));
    $("#mappingStatus").textContent =
      error ||
      occupied.size + " / " + total + " mapped · " + (r?.n || 0) + " selected";
    $("#mappingStatus").classList.toggle("bad", Boolean(error));
    $("#applyMapping").disabled = !!error;
    $("#addMapping").disabled = rows.length >= maxParts;
    $("#mappingDots").innerHTML = Array.from(
      { length: total },
      (_, i) =>
        '<i title="LED ' +
        (i + 1) +
        '" class="' +
        (r && i >= r.start && i < r.start + r.n
          ? "chosen"
          : occupied.has(i)
            ? "assigned"
            : "") +
        '"></i>',
    ).join("");
    const active = Boolean(o && live && S.on && r && !invalid.has(at));
    mappingPreview = active
      ? { key: o.key, start: r.start, end: r.start + r.n }
      : null;
    $("#previewStatus").textContent = active
      ? "Testing this range only. Other outputs are temporarily dark."
      : "Connect a live output and select a valid range for a physical test.";
    dirty = true;
  };
  function draw() {
    $("#mappingRows").innerHTML = rows
      .map(
        (r, i) => `<div class="mappingRow">
      <button type="button" data-test="${i}" aria-label="Test device ${i + 1}">Test ${i + 1}</button>
      <select data-field="kind" aria-label="Device type ${i + 1}">${opts(
        choices.map((k) => [k, describe(k)]),
        r.kind,
      )}</select>
      <input data-field="name" aria-label="Device name ${i + 1}" maxlength="48" value="${esc(r.name)}">
      ${$("#manual").checked ? field("First LED", '<input type="number" min="1" data-field="start" value="' + (r.start + 1) + '">') : ""}
      ${field("LEDs", '<input type="number" min="1" max="2048" data-field="n" value="' + r.n + '">')}
      <div class="mapEnd"><small></small><button type="button" data-remove="${i}" aria-label="Remove device ${i + 1}">×</button></div>
    </div>`,
      )
      .join("");
    update();
  }
  $("#manual").onchange = draw;
  $("#makeFans").onclick = () => {
    const n = +$("#fanQty").value,
      count = +$("#fanSize").value;
    rows = Array.from({ length: n }, (_, i) => ({
      id: existing[i]?.id,
      kind: "fan",
      name: "Fan " + (i + 1),
      start: i * count,
      n: count,
    }));
    $("#manual").checked = false;
    at = 0;
    draw();
  };
  const list = $("#mappingRows");
  const rowIndex = (e) =>
    Array.from(list.children).indexOf(e.target.closest(".mappingRow"));
  list.onfocusin = (e) => {
    const i = rowIndex(e);
    if (i >= 0 && at !== i) {
      at = i;
      update();
    }
  };
  list.oninput = (e) => {
    const f = e.target.dataset.field;
    if (!f) return;
    at = rowIndex(e);
    const r = rows[at];
    if (f === "kind" && r.kind !== e.target.value) {
      r.name = describe(e.target.value) + " " + (at + 1);
      list.children[at].querySelector("[data-field=name]").value = r.name;
    }
    r[f] =
      f === "start"
        ? +e.target.value - 1
        : f === "n"
          ? +e.target.value
          : e.target.value;
    update();
  };
  list.onclick = (e) => {
    if (e.target.dataset.test !== undefined) {
      at = rowIndex(e);
      update();
    }
    if (e.target.dataset.remove !== undefined) {
      rows.splice(rowIndex(e), 1);
      at = Math.max(0, Math.min(at, rows.length - 1));
      draw();
    }
  };
  $("#addMapping").onclick = () => {
    const start = rows.reduce((n, r) => Math.max(n, r.start + r.n), 0);
    if (
      start === total &&
      rows.length === 1 &&
      rows[0].n > 1 &&
      !$("#manual").checked
    ) {
      rows[0].n = Math.ceil(total / 2);
    }
    const first = rows.reduce((n, r) => Math.max(n, r.start + r.n), 0);
    rows.push({
      kind: "fan",
      name: "Fan " + (rows.length + 1),
      start: first,
      n: Math.max(1, Math.min(2048, total - first)),
    });
    at = rows.length - 1;
    draw();
    list.scrollTop = list.scrollHeight;
  };
  $("#cancelMapping").onclick = () => dialog.close();
  dialog.addEventListener(
    "close",
    () => {
      mappingPreview = null;
      dirty = true;
    },
    { once: true },
  );
  $("#mappingForm").onsubmit = (e) => {
    e.preventDefault();
    if ($("#applyMapping").disabled) return;
    if (
      (o && !hw.outputs.some((p) => p.key === o.key && p.n === o.n)) ||
      existing.some((p) => !S.devices.includes(p) || p.out !== outputKey)
    ) {
      $("#mappingStatus").textContent =
        "Output changed. Cancel and reopen the editor.";
      return;
    }
    before();
    const ids = new Set(existing.map((p) => p.id));
    // Reserve columns outside the case for new parts, leaving the user's existing layout alone.
    let left =
      Math.min(
        -295,
        ...S.devices
          .filter((p) => !p.hidden)
          .map((p) => p.x - Math.hypot(p.w, p.h) / 2),
      ) - 18;
    let top = -210,
      colWidth = 0;
    const next = rows.map((r, i) => {
      const old = existing.find((p) => p.id === r.id);
      const p = old || part(r.kind, r.name, 0, 0, d.z);
      if (
        !old ||
        (existing.length === 1 && rows.length > 1 && old.kind === "strip")
      ) {
        const [w, h] = types[r.kind];
        if (top + h > 350) {
          left -= colWidth + 18;
          top = -210;
          colWidth = 0;
        }
        p.x = left - w / 2;
        p.y = top + h / 2;
        p.rz = 0;
        top += h + 18;
        colWidth = Math.max(colWidth, w);
      }
      if (p.kind !== r.kind) {
        [p.w, p.h] = types[r.kind];
        delete p.obj;
        p.offsets = {};
      }
      fitCount(S, p, r.n);
      Object.assign(p, {
        kind: r.kind,
        name: r.name.trim() || describe(r.kind),
        n: r.n,
        start: r.start,
        out: outputKey,
        manual: true,
        remap: {},
      });
      delete p.pcSlot;
      return p;
    });
    const kept = new Set(next.map((p) => p.id));
    const stillValid = (k) =>
      !ids.has(k.split(":")[0]) || kept.has(k.split(":")[0]);
    for (const profile of S.profiles)
      for (const l of profile.layers) {
        if (outputKey && l.outputKey === outputKey)
          l.target = next.flatMap((p) => points(p).map((v) => v.key));
        else if (l.target) l.target = l.target.filter(stillValid);
      }
    for (const g of S.zones || []) g.keys = g.keys.filter(stillValid);
    // Preserve existing component indexes wherever possible for Stream Deck.
    S.devices = S.devices
      .filter((p) => !ids.has(p.id) || kept.has(p.id))
      .concat(next.filter((p) => !ids.has(p.id)));
    mappingPreview = null;
    dialog.close();
    focusD(next[at] || next[0]);
    if (next.length > existing.length) fit();
  };
  draw();
  dialog.showModal();
}

function mapOutput(o, d) {
  if (!o) return toast("Enable an output under Devices first");
  let list = S.devices.filter((v) => !["keyboard", "mouse"].includes(v.kind));
  if (o.vendor === 0 && o.index < 2 && !o.key.startsWith("usb-"))
    list = S.devices.filter((v) => v.kind === (o.index ? "mouse" : "keyboard"));
  const options = [
    ["", "Skip"],
    ...list.map((v) => [v.id, v.name + " · " + cache.get(v.id).length]),
  ];
  const existing = list
    .filter((v) => v.out === o.key)
    .sort((a, b) => a.start - b.start);
  const fans =
    o.n === 66 ? list.filter((v) => v.kind === "fan").slice(0, 3) : [];
  const freeGpu = isGpu(o)
    ? list.filter((p) => p.kind === "gpu" && !p.out)
    : [];
  const preset = existing.length
    ? existing
    : d
      ? [d]
      : freeGpu.length === 1
        ? freeGpu
        : fans.length
          ? fans
          : list.length === 1
            ? list
            : [];
  modal(
    "Map " + title(o),
    note(
      o.n +
        " addresses available. Select components in wiring order. This replaces all assignments on this output.",
    ) +
      (isGpu(o)
        ? note(
            "Selecting the GPU alone at LED 1 fits it to all " +
              o.n +
              " physical zones. A count change resets custom offsets and addresses.",
          )
        : "") +
      field(
        "Start at LED",
        '<input name="start" type="number" value="1" min="1" max="' +
          o.n +
          '">',
      ) +
      Array.from({ length: Math.max(6, preset.length) }, (_, j) =>
        field(
          "Part " + (j + 1),
          '<select name="p' +
            j +
            '">' +
            opts(options, preset[j]?.id || "") +
            "</select>",
        ),
      ).join("") +
      '<div class="bad" id="err"></div>',
    "Apply",
    (v) => {
      let k = +v.start - 1,
        ids = Object.entries(v)
          .filter(([a, b]) => a.startsWith("p") && b)
          .map(([, b]) => b);
      const parts = ids.map((id) => list.find((d) => d.id === id)),
        span = (p) => 1 + Math.max(...cache.get(p.id).map((x) => x.idx));
      if (!hw.outputs.some((v) => v.key === o.key)) {
        toast("Output disconnected. Rescan and try again.");
        return false;
      }
      const gpuFit =
        isGpu(o) &&
        parts.length === 1 &&
        parts[0].kind === "gpu" &&
        k === 0 &&
        o.n <= 2048;
      if (
        new Set(ids).size !== ids.length ||
        (!gpuFit && parts.reduce((n, p) => n + span(p), k) > o.n)
      ) {
        $("#err").textContent = "Duplicate part or range exceeds output.";
        return false;
      }
      before();
      if (gpuFit) fitCount(S, parts[0], o.n);
      if (!parts.length && (portOf(o) || isGpu(o))) suppressOutput(o);
      for (let p of S.devices)
        if (p.out === o.key) {
          p.out = "";
          delete p.pcSlot;
          p.manual = true;
        }
      for (let p of parts) {
        delete p.pcSlot;
        p.manual = true;
        p.out = o.key;
        p.start = k;
        k += span(p);
      }
      refresh();
    },
  );
}
function switchProfile(i) {
  if (!S.profiles[i]) return;
  prev = Object.fromEntries([...lit].map(([k, v]) => [k, rgb(v)]));
  transition = performance.now();
  pulseUntil = 0;
  S.slot = i;
  active = profile().layers.length - 1;
  isolate = false;
  testEnd = 0;
  refresh();
}
function transform(k, v) {
  let ds = selected(),
    d = ds[0];
  if (!d || ds.some((d) => d.lock))
    return toast("Unlock the selection to move it");
  editPose(ds, k, v);
}
function ungroup(ds) {
  let keys = new Set(ds.map((p) => p.group).filter(Boolean));
  for (let p of S.devices) if (keys.has(p.group)) delete p.group;
  for (let k of keys) delete S.groups[k];
}
function selectedGroup() {
  return groupOf(one() || {});
}
let galleryTimer;
function creativeTools(l){
 const g=S.folders?.[l.folder],keys=l.keys||[],nodes=l.nodes||[];
 return sect(
 h("Effect library"),row(btn("gallery","Browse","LayoutGrid","grow"),btn("shuffle","Randomise","","grow")),
 toggle("l.soft","Smooth black transparency",l.soft),
 field("Layer folder",pick("l.folder",[["","No folder"],...Object.entries(S.folders||{}).map(([k,v])=>[k,v.name])],l.folder||"")),
 btn("folderNew","New folder","Plus"),
 g?sect(toggle("folder.on","Folder enabled",g.on),range("folder.brightness","Folder brightness",g.brightness),range("folder.opacity","Folder opacity",g.opacity),btn("folderRemove","Dissolve folder")):"",
 h("Timeline"),note("Opacity over one repeating loop. Click the graph to place a keyframe."),
 '<svg class="curve" viewBox="0 0 300 110" preserveAspectRatio="none"><polyline fill="none" stroke="var(--red)" stroke-width="2" points="'+Array.from({length:101},(_,i)=>[i*3,105-keyValue(l,i/100*(l.period||5))*100].join(",")).join(" ")+'"/>'+keys.map(([x,y])=>'<circle fill="white" cx="'+x*3+'" cy="'+(105-y)+'" r="4"/>').join("")+'</svg>',
 row(field("Loop seconds",inp("l.period",l.period||5,"number",'min="0.2" max="300" step="0.2"')),field("Transition",pick("l.ease",["Linear","Smooth","Hold"].map(x=>[x,x]),l.ease||"Linear"))),
 ...keys.map(([x,y],i)=>row('<small>'+x+'% of loop · '+y+'% opacity</small>',gap,btn("delKey:"+i,"","Trash2"))),
 h("Effect nodes"),note("Source → modifiers → LEDs. Move nodes to change processing order."),
 ...nodes.map((n,i)=>'<div class="node">'+row(h(n.op),gap,btn("nodeUp:"+i,"","ChevronUp"),btn("nodeDown:"+i,"","ChevronDown"),btn("nodeDel:"+i,"","Trash2"))+range("mix."+i,"Mix",n.amount)+(n.op==="Event"?field("Source",pick("event."+i,events.map(x=>[x,x]),n.source)):"")+"</div>"),
 row('<select id="nextNode">'+opts(ops.map(k=>[k,k]),"Pulse")+'</select>',btn("nodeNew","Add","Plus")),
 h("Media mapping"),note("Drop a picture, GIF or MP4 here. Up to 120 low-resolution frames are stored with your project."),
 '<label class="fileDrop">Choose media<input type="file" id="creativeFile" accept="image/*,video/mp4,video/webm"></label>',
 l.media?row('<small class="clip">'+esc(l.media.name)+' · '+l.media.frames.length+' frames</small>',btn("mediaClear","Remove")):"",
 toggle("l.rpmSync","Sync speed to fan RPM",l.rpmSync)
 );
}
function openGallery(){
 modal("Live effect browser",'<div class="gallery">'+names.map((n,i)=>'<button type="button" data-gallery="'+i+'"><canvas width="100" height="28"></canvas>'+esc(n)+'</button>').join("")+"</div>","Close",()=>{});
 const box=dialog.querySelector(".gallery"),items=[...box.children];
 function paint(){
 if(!dialog.open||!box.isConnected||!previewVisible())return;
 let t=performance.now()/1000;
 for(let i=0;i<items.length;i++){
 let el=items[i],bounds=el.getBoundingClientRect();if(bounds.bottom<0||bounds.top>innerHeight)continue;
 const c=el.firstChild.getContext("2d"),a=layer(i);a.c1=rgb(a.a);a.c2=rgb(a.b);
 for(let j=0;j<25;j++){
 let p=pos[Math.floor(j*pos.length/25)]||{local:j/25,x:j/25,y:0.5,z:0};
 let color=i===34?[20,200*Math.abs(Math.sin(t+j)),150]:compose([a],t,p,{...metrics,keyT:t-t%1,mouseT:t-t%1,temp:{cpu:60,gpu:55},screen:[255,45,85]});
 c.fillStyle="rgb("+color.join(",")+")";c.fillRect(j*4,0,4,28);
 }
 }}
 box.onclick=e=>{const el=e.target.closest("[data-gallery]");if(el){dialog.close();before();let l=layerNow();l.mode=+el.dataset.gallery;l.name=names[l.mode];refresh()}};
 paint();galleryTimer=setInterval(paint,125);dialog.addEventListener("close",()=>clearInterval(galleryTimer),{once:true})
}
async function importCreative(file){
 const l=layerNow();if(!l||!file)return;
 try{
 const media=await sampleMedia(file);
 if(snapshot().length+JSON.stringify(media).length>3500000)throw Error("Media budget reached. Remove a clip first.");
 before();l.media=media;refresh();toast("Mapped "+media.frames.length+" frames");
 }catch(e){toast(e.message)}
}
document.addEventListener("dragover",e=>{if(page===9&&e.dataTransfer.types.includes("Files"))e.preventDefault()});
document.addEventListener("drop",e=>{if(page===9&&e.dataTransfer.files.length){e.preventDefault();importCreative(e.dataTransfer.files[0])}});
document.addEventListener("click",e=>{
 const graph=e.target.closest(".curve");if(!graph)return;
 const r=graph.getBoundingClientRect(),x=Math.round(clamp((e.clientX-r.left)/r.width)*100),y=Math.round(clamp((105-110*(e.clientY-r.top)/r.height)/100)*100);
 before();let l=layerNow();l.keys=[...(l.keys||[]).filter(p=>p[0]!==x),[x,y]].sort((a,b)=>a[0]-b[0]);refresh()
});
function benchmark(){
 const ls=profile().layers.map(l=>({...l,c1:rgb(l.a),c2:rgb(l.b),mask:l.target?new Set(l.target):null}));
 const start=performance.now();let loops=0;
 do{for(const p of pos)compose(ls,loops/30,p,metrics);loops++}while(performance.now()-start<120);
 const ms=(performance.now()-start)/loops;
 const rate=Math.max(5,Math.min(60,Math.floor(120/Math.max(ms,0.1))));
 modal("Lighting benchmark",note(pos.length+" positions · "+ms.toFixed(2)+" ms per sampled frame. Suggested LED limit "+rate+" FPS. This estimate excludes driver and preview rendering."),"Apply",()=>{before();S.settings.fps=rate;S.settings.previewFps=rate>=30?30:15;S.settings.cpuBudget=15;refresh()})
}

function act(action) {
  if (action === "cycleprofile") return command(action);
  if (action === "alltoggle") return switchPower(action);
  if (action.startsWith("switch:") && powerKeys.test(action.slice(7)))
    return switchPower(action.slice(7));
  let [a, b] = action.split(":"),
    i = Number(b),
    ls = profile().layers,
    l = layerNow(),
    s = S.settings,
    ds = selected(),
    d = one();
  if(a==="aiInstall"||a==="aiCheck"){
    if(offline||aiSetup.busy)return;
    aiSetup={busy:true,message:"Checking your installation…"};
    pagesUI();return send("aiSetup",a==="aiInstall"?"download":"check");
  }
  if(a==="aiCancel"){if(aiSetup.busy)send("aiCancel");return}
  if(a==="aiOpen"){act("page:9");return act("designer")}
  if(a==="designer"){
    const initial=JSON.stringify(S.devices);
    return openDesigner({dialog,devices:S.devices,pos,selection:targets(),send,local:native&&!offline,setup:()=>{prefsTab=5;act("page:6")},
      save:(created,apply)=>{
        if(JSON.stringify(S.devices)!==initial)throw Error("The layout changed. Reopen the designer before saving.");
        if(!validProfile(created))throw Error("Invalid draft. Adjust the effect and try again.");
        if(S.profiles.length>=128)throw Error("Profile limit reached.");
        if(new Blob([snapshot(),JSON.stringify(created)]).size>9900000)throw Error("Workspace too large. Try fewer layers.");
        before();S.profiles.push(created);
        if(apply)switchProfile(S.profiles.length-1);else persist();
        toast(apply?"New profile applied":"Saved in Profiles. Current lighting unchanged.");
      }
    });
  }
  if(a==="routeVendor")return routeVendor(i);
  if(a==="setupAdapter"){
    const hue=i===7;
    return modal("Connect "+integrations[i][0],
      field("Local IPv4",'<input id="adapterIp" placeholder="192.168.1.20">')+
      (i===6?"":field(hue?"Light ID":"LED count",'<input type="number" id="adapterCount" min="1" value="'+(hue?1:60)+'">'))+
      (hue?field("Bridge ID",'<input id="bridgeId" autocomplete="off">')+field("Application key",'<input id="hueKey" type="password" autocomplete="off">'):"")+
      note("Saved locally outside workspace backups. "+(hue?"Windows protects the application key for this user. Remove the adapter to delete it.":"UDP sends without delivery confirmation.")),
      "Save connection",()=>adapterRequest("configure",i,JSON.stringify({ip:$("#adapterIp").value.trim(),count:Number($("#adapterCount")?.value||1),bridge:$("#bridgeId")?.value.trim(),key:$("#hueKey")?.value.trim()})));
  }
  if(a==="diagnostics"){if(offline)return toast("Diagnostics require desktop mode");send("diagnostics");return toast("Checking local lighting software…")}
  if(a==="recover"){send("recover");return}
  if(a==="identifyAll"){
    if(sequence){sequence=null;dirty=true;return pagesUI()}
    const list=hw.outputs.filter(o=>S.devices.some(d=>d.out===o.key&&!d.off));
    if(!live||!S.on||!list.length)return toast("Enable live output and map at least one device first");
    sequence={list,start:performance.now(),index:-1};dirty=true;return pagesUI()
  }
  if(a==="resetChannels"){before();for(const d of ds){delete d.order;delete d.red;delete d.green;delete d.blue}return refresh()}
  if(a==="manageAdapters"){prefsTab=4;return act("page:6")}
  if(a==="install")return importAdapter(i);
  if(["download","vendor","folder","remove"].includes(a)&&action.includes(":")&&Number.isInteger(i)&&i>=0&&i<integrations.length && page===6 && prefsTab===4)return adapterRequest(a,i);
  if(a==="defaultHighlight"){
    before();
    delete s.highlight;
    return refresh();
  }
  if(a==="pref"){
    prefsTab=i;
    pagesUI();
    $(".scroll").scrollTop=0;
    $('.prefNav [aria-pressed="true"]').focus({preventScroll:true});
    return;
  }
  if(a==="gallery")return openGallery();
  if(a==="benchmark")return benchmark();
  if(a==="walk"){
    if(!d||walk){walk=null;dirty=true;return}
    walk={id:d.id,start:performance.now(),n:cache.get(d.id).length};dirty=true;return
  }
  if(a==="folderNew")return ask("New layer folder","Folder",name=>{l.folder=id();(S.folders??={})[l.folder]={name,on:true,brightness:100,opacity:100}});
  if(["nodeNew","nodeUp","nodeDown","nodeDel","mediaClear","folderRemove","delKey","shuffle"].includes(a)){
    before();
    if(a==="shuffle"){l.mode=Math.floor(Math.random()*names.length);l.speed=10+Math.floor(Math.random()*81);l.name=names[l.mode];l.a="#"+Math.floor(Math.random()*16777216).toString(16).padStart(6,"0");delete l.media}
    if(a==="delKey")l.keys.splice(i,1);
    if(a==="mediaClear")delete l.media;
    if(a==="folderRemove"){let k=l.folder;delete S.folders[k];for(let p of S.profiles)for(let v of p.layers)if(v.folder===k)delete v.folder}
    if(a.startsWith("node")){
      const ns=l.nodes??=[];
      if(a==="nodeNew"&&ns.length<16)ns.push({op:$("#nextNode").value,amount:100,source:"FiveM"});
      else if(a==="nodeDel")ns.splice(i,1);
      else if(a!=="nodeNew"){const j=clamp(i+(a==="nodeUp"?-1:1),0,ns.length-1);[ns[i],ns[j]]=[ns[j],ns[i]]}
    }
    return refresh()
  }
  if(a==="route"||a==="clearRoute"){
    before(); const id=S.devices[i]?.id, path=l.path||[];
    l.path=a==="clearRoute"?[]:path.includes(id)?path.filter(x=>x!==id):[...path,id];
    return refresh();
  }
  if (drag?.handle || drag?.centre) return;
  if (a === "axis") return setHandle(b);
  if (a === "centre") return setPlacing(!placing);
  if (a === "originAt") {
    if (b === "selection" && !ds.length && !leds.size)
      return toast("Select a device or LEDs first");
    before();
    if (b === "reset") {
      delete l.centre;
      l.origin = 50;
      l.radial = false;
    } else if (b === "case") l.centre = [0, 0, 0];
    else if (tools === "LED" && leds.size) {
      const pts = pos
        .filter((p) => leds.has(p.key))
        .map((p) => ({
          x: (p.x - 0.5) * 850,
          y: p.y * 840 - 240,
          z: p.z * 500,
        }));
      l.centre = centroid(pts);
    } else l.centre = centroid(ds);
    refresh();
    return;
  }
  if (
    ["page", "tool", "tab", "zone", "audioAll", "effectFor", "clear"].includes(
      a,
    )
  )
    placing = false;
  if (a === "cancel") {
    dialog.close();
    return;
  }
  if (a === "page") {
    if(sequence){sequence=null;dirty=true}
    page = i;
    hidden = false;
    isolate = false;
    testEnd = 0;
    $("aside").scrollTop = 0;
    $(".scroll").scrollTop = 0;
    ui();
    return;
  }
  if (a === "audioAll") {
    const idx = ls.findLastIndex((v) => v.mode === 34 && !v.target);
    if (idx < 0 && ls.length >= 128)
      return toast("Remove a layer before adding another");
    before();
    const item = idx < 0 ? layer(34) : ls.splice(idx, 1)[0];
    item.on = true;
    ls.push(item);
    active = ls.length - 1;
    isolate = false;
    testEnd = 0;
    pulseUntil = 0;
    refresh();
    requestAnimationFrame(() =>
      document
        .querySelector('[data-k="l.mode"]')
        ?.scrollIntoView({ block: "start" }),
    );
    return;
  }
  if (a === "enableMat") {
    if (!live) return toast("Enable live output in Settings first");
    before();
    s.vendors[0] = true;
    s.usbOnly = false;
    refresh();
    config(true);
    return;
  }
  if (a === "showMat" || a === "assignMat") {
    before();
    const mat =
      S.devices.find(
        (p) =>
          p.kind === "mat" &&
          p.out &&
          hw.outputs.some((o) => matOutput(o) && o.key === p.out),
      ) || ensureMat(S, true);
    if (!mat)
      return toast(
        "Layout is full. Remove a component before restoring the mat.",
      );
    mat.hidden = false;
    if (a === "assignMat") {
      mat.manual = false;
      mat.start = 0;
    }
    if (live) linkMat(S, hw.outputs);
    if (a === "assignMat") return refresh();
    first = true;
    focusD(mat);
    return;
  }
  if (a === "connectPC") {
    if (offline) return toast("Offline preview cannot connect to hardware.");
    return modal(
      "Connect hub and GPU",
      note(
        "Enables direct USB and ASUS Aura. Each free wired port becomes a strip. Existing split assignments are kept. Direct USB sends black for unused positions. Other enabled integrations will also go live.",
      ) +
        '<label class="toggle"><input type="checkbox" name="peripherals" ' +
        (s.vendors[0] && !s.usbOnly ? "checked" : "") +
        ">Also control Chroma keyboard, mouse and mouse mat</label>" +
        note(
          "If the hub does not report its counts, enter the LED count for each wired port below in Devices.",
        ),
      "Connect",
      (v) => {
        before();
        s.vendors[0] = s.vendors[1] = true;
        s.usb = true;
        s.usbOnly = !v.peripherals;
        s.linkPc = true;
        s.live = live = true;
        config(true);
        if (autoRoute()) first = true;
        refresh();
      },
    );
  }
  if (a === "effectFor" || a === "probe") {
    const o = hw.outputs[i];
    if (!live || !o) return toast("Connect this device first");
    const parts = S.devices.filter((d) => d.out === o.key);
    if (!parts.length) return mapOutput(o);
    if (a === "probe") {
      if (!S.on) return toast("Turn lights on before testing");
      testingKey = o.key;
      pulseUntil = performance.now() + 2000;
      dirty = true;
      return toast("Testing " + title(o) + " for 2 seconds");
    }
    before();
    const keys = parts.flatMap((d) => cache.get(d.id).map((p) => p.key));
    const name = title(o);
    const old = ls.findIndex((l) => l.outputKey === o.key);
    let item =
      old >= 0 ? ls.splice(old, 1)[0] : { ...layer(0, name), outputKey: o.key };
    item.target = keys;
    item.on = true;
    ls.push(item);
    active = ls.length - 1;
    testEnd = 0;
    pulseUntil = 0;
    isolate = false;
    sel = new Set(parts.map((d) => d.id));
    tools = "LED";
    leds = new Set(keys);
    if(page !== 8) page = 2;
    hidden = false;
    refresh();
    $('select[data-k="l.mode"]')?.scrollIntoView({ block: "center" });
    return;
  }
  if (a === "scan") {
    if (!live) return toast("Enable live output in Settings to scan hardware");
    config(true);
    toast("Scanning devices…");
    return;
  }
  if(a==="addOutput")return addOutput(hw.outputs[i]);
  if (a === "map") {
    const o = hw.outputs[i];
    const d = S.devices.find((d) => d.out === o?.key);
    if(o?.vendor>=3)return mapOutput(o);
    return d && !["keyboard", "mouse"].includes(d.kind)
      ? configureDevice(d)
      : mapOutput(o);
  }
  if (a === "split") return configureDevice(d);
  if (a === "folder" || a === "tray" || a === "quit") {
    if (!native) return toast("Available in the desktop app");
    send("save", S);
    send(a);
    return;
  }
  if (a === "update") {
    if (offline) return toast("Updates are available in the main Windows app");
    send("update", s.channel);
    return;
  }
  if (a === "export" || a === "exportProfile") {
    let blob = new Blob(
      [
        JSON.stringify(
          a === "export"
            ? S
            : {
                profile: profile(),
                components: S.devices.map(({ id, name, kind }) => ({
                  id,
                  name,
                  kind,
                })),
              },
          null,
          2,
        ),
      ],
      { type: "application/json" },
    );
    let u = URL.createObjectURL(blob),
      link = document.createElement("a");
    link.href = u;
    link.download =
      a === "export" ? "XXII-Workspace.json" : "XXII-Profile.json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(u), 6000);
    return;
  }
  if (["import", "importProfile", "obj"].includes(a)) {
    fileMode = a;
    let f = $("#import");
    f.accept = a === "obj" ? ".obj" : ".json";
    f.value = "";
    f.click();
    return;
  }
  if (a === "reset")
    return modal(
      "Reset layout",
      note(
        "Replaces the arrangement and clears hardware assignments. Lighting profiles stay saved.",
      ),
      "Reset",
      () => {
        before();
        let fresh = defaults().devices;
        for (let part of fresh) {
          let old = S.devices.find(
            (d) => d.kind === part.kind && d.name === part.name,
          );
          if (old) part.id = old.id;
        }
        S.devices = fresh;
        S.groups = {};
        S.zones = [];
        sel.clear();
        leds.clear();
        size.fitted = true;
        refresh();
      },
    );
  if (a === "hide") {
    hidden = !hidden;
    toolbar();
    return;
  }
  if (a === "tool") {
    if (effectPage() && b === tools) return;
    tools = b;
    isolate = false;
    leds.clear();
    if (b === "LED") sel.clear();
    toolbar();
    panel();
    dirty = true;
    return;
  }
  if (a === "all") {
    if (tools === "LED")
      leds = new Set(
        pos
          .filter((p) =>
            effectPage() ? !p.d.hidden : !sel.size || sel.has(p.d.id),
          )
          .map((p) => p.key),
      );
    else
      sel = new Set(
        S.devices.filter((d) => page === 1 || !d.hidden).map((d) => d.id),
      );
    if (effectPage() && tools === "LED")
      sel = new Set(pos.filter((p) => leds.has(p.key)).map((p) => p.d.id));
    panel();
    dirty = true;
    return;
  }
  if (a === "clear") {
    sel.clear();
    leds.clear();
    isolate = false;
    panel();
    dirty = true;
    return;
  }
  if (a === "visibility") {
    const p = S.devices.find((d) => d.id === b);
    if (p) {
      before();
      p.hidden = !p.hidden;
      refresh();
    }
    return;
  }
  if (a === "sel") return focusD(S.devices.find((d) => d.id === b));
  if (a === "fit") return fit();
  if (a === "minus" || a === "plus")
    return changeZoom(a === "minus" ? 0.8 : 1.25);
  if (a === "3d" || a === "2d") return view3(a === "3d");
  if (a === "undo" || a === "redo") {
    let from = a === "undo" ? undo : redo,
      to = a === "undo" ? redo : undo;
    if (!from.length) return toast("No more changes");
    to.push(snapshot());
    S = JSON.parse(from.pop());
    isolate = false;
    refresh();
    return;
  }
  if (a === "add") return add();
  if (a === "rearBank")
    return modal(
      "Rear intake bank",
      field(
        "Fan count",
        '<input name="count" type="number" min="1" max="4" value="3" required>',
      ) +
        field(
          "LEDs on each fan",
          '<input name="leds" type="number" min="1" max="80" value="22" required>',
        ) +
        note(
          "Replace the default rear intake with a linked vertical row. You can move or ungroup the row afterwards.",
        ),
      "Place fans",
      (v) => {
        before();
        let rear = S.devices.find(
          (o) =>
            o.name === "Rear intake" &&
            o.kind === "fan" &&
            !o.group &&
            !o.out &&
            !o.lock,
        );
        let g = id(),
          n = +v.count;
        S.groups[g] = { name: "Rear intakes", off: false };
        let members = Array.from({ length: n }, (_, j) =>
          part(
            "fan",
            "Rear intake " + (j + 1),
            -200,
            -12 + (j - (n - 1) * 0.5) * 108,
            30,
            { w: 100, h: 100, n: +v.leds, group: g },
          ),
        );
        if (rear) {
          members[0].id = rear.id;
          S.devices.splice(S.devices.indexOf(rear), 1);
        }
        S.devices.push(...members);
        focusD(members[0]);
        fit();
      },
    );
  if (a === "mount" && d) {
    if (ds.some((d) => d.lock || d.group))
      return toast("Detach or unlock these components first");
    before();
    for (let part of ds) {
      part.rx = b === "top" ? 90 : 0;
      part.ry = b === "side" ? -90 : 0;
    }
    refresh();
    return;
  }
  if (a === "group") {
    if (ds.length < 2)
      return toast("Select two or more devices with Ctrl + click");
    return ask(
      "Group devices",
      "Group " + (Object.keys(S.groups).length + 1),
      (name) => {
        ungroup(ds);
        let k = id();
        S.groups[k] = { name, off: false };
        ds.forEach((p) => (p.group = k));
      },
    );
  }
  if (a === "zoneSave") {
    if (!leds.size) return toast("Select LEDs first");
    return ask(
      "Save LED group",
      "LED group " + ((S.zones || []).length + 1),
      (name) => (S.zones ??= []).push({ name, keys: [...leds] }),
    );
  }
  if (a === "zone") {
    leds = new Set(S.zones[i].keys);
    sel = new Set(pos.filter((p) => leds.has(p.key)).map((p) => p.d.id));
    refresh(false);
    return;
  }
  if (a === "renameGroup")
    return ask(
      "Group name",
      selectedGroup().name,
      (n) => (selectedGroup().name = n),
    );
  if (a === "rename") return ask("Layer name", l.name, (n) => (l.name = n));
  if (a === "preset")
    return ask("Save preset", l.name, (n) =>
      S.presets.push({ ...clone(l), name: n, target: null }),
    );
  if (a === "pname")
    return ask(
      "Profile name",
      S.profiles[i].name,
      (n) => (S.profiles[i].name = n),
    );
  if (a === "addShows" || a === "addNewShows") {
    const missing = shows
      .map(([name], i) => ({ name, mode: firstShow + i }))
      .filter(
        ({ name, mode }) =>
          (a === "addShows" || mode >= 48) &&
          !S.profiles.some((p) => p.name === name || p.showcase === mode),
      );
    if (!missing.length)
      return toast("All showcase profiles are already in the list");
    before();
    for (const { name, mode } of missing) {
      const [a, b] = swatches(mode);
      S.profiles.push({
        name,
        showcase: mode,
        exe: "",
        layers: [{ ...layer(mode), a, b }],
      });
    }
    refresh();
    return toast(
      "Added " + missing.length + " profiles. Choose Apply to switch.",
    );
  }
  if (a === "addProfile")
    return ask("New profile", "Profile " + (S.profiles.length + 1), (name) =>
      S.profiles.push({ name, exe: "", layers: [layer()] }),
    );
  if (a === "profile") {
    before();
    switchProfile(i);
    return;
  }
  if (a === "layer") {
    active = i;
    if (placing) $("aside").scrollTop = 0;
    dirty = true;
    panel();
    footer();
    return;
  }
  if (a === "copy") {
    copied = clone(l);
    toast("Layer copied. Select new LEDs and paste.");
    return;
  }
  if (a === "identify" || a === "solo") {
    if (!targets().length && !(a === "solo" && isolate))
      return toast("Select devices or LEDs first");
    if (!S.on) return toast("Turn lighting on first");
    if (a === "identify") testEnd = performance.now() / 1000 + 2;
    else isolate = !isolate;
    dirty = true;
    panel();
    footer();
    return;
  }
  if (a === "remove" && ds.length)
    return modal(
      "Remove selection",
      note("Remove " + ds.length + " components from the layout?"),
      "Remove",
      () => {
        before();
        ungroup(ds);
        S.devices = S.devices.filter((p) => !sel.has(p.id));
        sel.clear();
        refresh();
      },
    );
  if (a === "pdel" && S.profiles.length > 1)
    return modal(
      "Delete profile",
      note("Remove " + S.profiles[i].name + "?"),
      "Delete",
      () => {
        before();
        S.profiles.splice(i, 1);
        S.slot = clamp(S.slot - (i < S.slot ? 1 : 0), 0, S.profiles.length - 1);
        refresh();
      },
    );
  before();
  switch (a) {
    case "rmZone":
      S.zones.splice(i, 1);
      break;
    case "resetPoints":
      for (let p of pos)
        if (leds.has(p.key) && p.d.offsets) delete p.d.offsets[p.i];
      break;
    case "power":
      pulseUntil = 0;
      S.on = !S.on;
      isolate = false;
      testEnd = 0;
      break;
    case "snap":
      s.snap = !s.snap;
      break;
    case "ungroup":
      ungroup(ds);
      break;
    case "lock":
      if (d) {
        let lock = !d.lock;
        ds.forEach((p) => (p.lock = lock));
      }
      break;
    case "rotate":
      if (d) transform("rz", d.rz + 90);
      break;
    case "clone": {
      let map = {},
        added = [];
      for (let p of ds) {
        let n = {
          ...clone(p),
          id: id(),
          name: p.name + " copy",
          pcSlot: undefined,
          x: p.x + 35,
          y: p.y + 35,
          out: "",
          lock: false,
        };
        if (p.group) {
          n.group = map[p.group] ??= id();
          S.groups[n.group] = { name: groupOf(p).name + " copy" };
        }
        S.devices.push(n);
        added.push(n.id);
      }
      sel = new Set(added);
      break;
    }
    case "alignX":
    case "alignY":
    case "space": {
      if (ds.length < 2 || ds.some((d) => d.lock || d.group))
        return toast("Select at least two unlocked, ungrouped devices");
      let extent = (k) =>
          Math.max(...ds.map((d) => d[k])) - Math.min(...ds.map((d) => d[k])),
        axis = extent("x") > extent("y") ? "x" : "y";
      if (a === "space") {
        ds.sort((a, b) => a[axis] - b[axis]);
        let step = extent(axis) / (ds.length - 1);
        ds.forEach((p, j) => (p[axis] = ds[0][axis] + step * j));
      } else {
        let k = a === "alignX" ? "x" : "y";
        ds.forEach((p) => (p[k] = d[k]));
      }
      break;
    }
    case "mute": {
      let o = S.devices.find((p) => p.id === b);
      if (o) o.off = !o.off;
      break;
    }
    case "new":
    case "paste":
    case "use": {
      let base =
        a === "new"
          ? layer(0, "Layer " + (ls.length + 1))
          : a === "paste"
            ? copied
            : S.presets[i];
      if (!base) return toast("Copy a lighting layer first");
      let t = targets();
      ls.push({ ...clone(base), id: id(), target: t.length ? t : null });
      active = ls.length - 1;
      break;
    }
    case "rmPreset":
      S.presets.splice(i, 1);
      break;
    case "target":
      if (!targets().length) return toast("Select LEDs or devices first");
      l.target = targets();
      break;
    case "global":
      l.target = null;
      break;
    case "show":
      ls[i].on = !ls[i].on;
      break;
    case "reverse":
      l.reverse = !l.reverse;
      break;
    case "dup":
      ls.splice(active + 1, 0, {
        ...clone(l),
        id: id(),
        name: l.name + " copy",
        outputKey: undefined,
      });
      active++;
      break;
    case "del":
      if (ls.length > 1) ls.splice(active, 1);
      else return toast("Keep at least one layer");
      break;
    case "up":
    case "down": {
      let j = clamp(active + (a === "up" ? 1 : -1), 0, ls.length - 1);
      [ls[active], ls[j]] = [ls[j], l];
      active = j;
      break;
    }
    case "pdup":
      S.profiles.push({
        ...clone(S.profiles[i]),
        name: S.profiles[i].name + " copy",
        exe: "",
      });
      break;
    case "resetmap":
      d.remap = {};
      break;
    default:
      return;
  }
  refresh();
}
document.addEventListener("click", (e) => {
  let a = e.target.closest("[data-a]");
  if (a) act(a.dataset.a);
});
document.addEventListener("input", (e) => {
  let el = e.target,
    k = el.dataset.k;
  if (!k || !["range", "color"].includes(el.type)) return;
  if (!el.dataset.changing) {
    before();
    el.dataset.changing = "1";
  }
  let [a, b] = k.split("."),
    v = el.type === "color" ? el.value : +el.value;
  if(a==="cap"){
    for(const p of pos)if(leds.has(p.key)){
      if(v===100){if(p.d.caps)delete p.d.caps[p.i]}else (p.d.caps??={})[p.i]=v;
    }
  }else if(a==="mix")layerNow().nodes[+b].amount=v;
  else (a==="folder"?S.folders[layerNow().folder]:a==="d"?one():a === "l" ? layerNow() : S.settings)[b] = v;
  if(k==="s.highlight")applyHighlight();
  if (el.type === "range") {
    let out = el.parentNode.querySelector("[data-u]");
    out.textContent = v + out.dataset.u;
  }
  dirty = true;
  persist();
});
document.addEventListener("change", (e) => {
  let el = e.target,
    k = el.dataset.k;
  if(el.id==="creativeFile")return importCreative(el.files[0]);
  if (!k) return;
  let [a, b] = k.split("."),
    v =
      el.type === "checkbox"
        ? el.checked
        : el.type === "number"
          ? Number(el.value)
          : el.value,
    d = one(),
    l = layerNow(),
    s = S.settings;
  if (!el.dataset.changing) before();
  if(a==="folder"&&el.type!=="range")S.folders[l.folder][b]=v;
  if(a==="event")l.nodes[+b].source=v;
  if(a==="l"&&b==="period")v=clamp(v,0.2,300);
  if(a==="s"&&["cueHz","auraHz","razerHz","fusionHz","msiHz","logiHz","winHz","steelHz","wledHz","goveeHz","hueHz","cmHz"].includes(b))v=+v;
  if (a === "centre") {
    if (el.value === "" || !Number.isFinite(v)) return panel();
    const centre = [...layerCentre(l)];
    centre[+b] = clamp(v, -100000, 100000);
    l.centre = centre;
    refresh();
    return;
  }
  if (a === "profile") return switchProfile(+v);
  if (a === "l") {
    if (b === "mode") {
      pulseUntil = 0;
      testEnd = 0;
      if (l.name === names[l.mode]) l.name = names[+v];
      l.mode = +v;
      if (page === 2)
        requestAnimationFrame(() =>
          document
            .querySelector('[data-k="l.mode"]')
            ?.scrollIntoView({ block: "start" }),
        );
    } else if (el.type !== "range") l[b] = v;
  }
  if (a === "s" && el.type !== "range") {
    if (b === "startup" && offline) {
      toast("Set Windows startup from the main app");
      return refresh(false);
    }
    s[b] = v;
    if (b === "gaming" && v) s.showFps = true;
    if (b === "showFps" && !v) lastGame = 0;
    if (b === "usb" && v) s.vendors[0] = true;
    if (b === "linkPc" && v) {
      s.skipPc = [];
      autoRoute();
    }
    if (b === "extended" || b === "rawGrid") {
      if (b === "extended") s.autoModel = false;
      S.devices
        .filter((d) => d.kind === "keyboard")
        .forEach((d) => {
          d.remap = {};
          d.offsets = {};
        });
      leds.clear();
    }
    if (b === "startup") send("startup", v);
    if (b === "autoModel") matchModels();
  }
  if (a === "audioRoute") {
    const device = S.devices.find((p) => p.id === b);
    if (device) device.audioRoute = v;
  }
  if (a === "vendor"){
    while(s.vendors.length<=+b)s.vendors.push(false);
    s.vendors[b]=v;
  }
  if (a === "count") {
    let old = s.counts[b];
    s.counts[b] = el.value === "" ? null : clamp(Math.round(v), 0, 80);
    if (s.counts.reduce((n, v, i) => n + (v ?? hw.counts?.[i] ?? 0), 0) > 240) {
      s.counts[b] = old;
      toast("Maximum 240 LEDs across all ports");
    }
  }
  if (a === "exe") S.profiles[b].exe = v.trim().toLowerCase().split(/[\\/]/).pop();
  if (a === "d" && d && el.type!=="range") {
    if (["x", "y", "z", "rx", "ry", "rz"].includes(b))
      transform(b, clamp(v, -3000, 3000));
    else if (["w", "h"].includes(b)) d[b] = clamp(v, 10, 1600);
    else if (b === "n") {
      d.n = clamp(Math.round(v), 1, 2048);
      d.remap = {};
      d.offsets = {};
    } else if (b === "start") d.start = clamp(Math.round(v) - 1, 0, 65535);
    else if (b === "name") d.name = v.trim().slice(0, 48) || d.kind;
    else {
      if (b === "out") {
        if (!v) suppressOutput(output(d));
        d.manual = true;
        delete d.pcSlot;
        const o = hw.outputs.find((o) => o.key === v);
        if (
          o &&
          ((isGpu(o) && d.kind === "gpu") ||
            (matOutput(o) && d.kind === "mat")) &&
          o.n <= 2048
        ) {
          d.start = 0;
          fitCount(S, d, o.n);
        }
      }
      d[b] = v;
    }
  }
  if (a === "address") {
    let ps = cache.get(d.id),
      p = ps.find((p) => leds.has(p.key)),
      j = Math.round(v) - d.start - 1,
      other = ps.find((p) => p.idx === j);
    if (
      p &&
      j >= 0 &&
      j + d.start <
        (output(d)?.n ||
          (d.kind === "keyboard"
            ? s.extended
              ? 192
              : 132
            : d.kind === "mouse"
              ? 63
              : d.n))
    ) {
      if (other) d.remap[other.i] = p.idx;
      d.remap[p.i] = j;
    } else toast("Outside the output range");
  }
  refresh();
});
document.onkeydown = (e) => {
  if (dialog.open || e.target.matches("input,select,textarea")) return;
  if (drag?.handle || drag?.centre) return;
  if (placing && e.ctrlKey && ["ArrowUp", "ArrowDown"].includes(e.key)) {
    e.preventDefault();
    if (!e.repeat) before();
    const xyz = [...layerCentre(layerNow())];
    xyz[2] += (e.key === "ArrowUp" ? -1 : 1) * (e.shiftKey ? 10 : 1);
    layerNow().centre = xyz;
    refresh();
    return;
  }
  if (!e.ctrlKey && !e.altKey && !e.metaKey && [1, 2, 8, 9].includes(page)) {
    const key = e.key.toLowerCase();
    if (effectPage() && key === "f") return act("fit");
    if (effectPage() && !placing && key === "escape") return act("clear");
    if (effectPage() && (key === "c" || (placing && key === "escape")))
      return act("centre");
    if (page === 1 && (key === "w" || key === "e"))
      return setHandle(key === "w" ? "translate" : "rotate");
    if (placing && key.startsWith("arrow")) {
      e.preventDefault();
      if (!e.repeat) before();
      const xyz = [...layerCentre(layerNow())];
      xyz[["arrowleft", "arrowright"].includes(key) ? 0 : 1] +=
        (["arrowleft", "arrowup"].includes(key) ? -1 : 1) *
        (e.shiftKey ? 10 : 1);
      layerNow().centre = xyz;
      refresh();
      return;
    }
  }
  if (
    page !== 1 &&
    !(
      effectPage() &&
      e.ctrlKey &&
      ["z", "y", "v", "c", "a"].includes(e.key.toLowerCase())
    )
  )
    return;
  let k = e.key.toLowerCase(),
    a = e.ctrlKey
      ? {
          z: e.shiftKey ? "redo" : "undo",
          y: "redo",
          g: e.shiftKey ? "ungroup" : "group",
          a: "all",
          c: "copy",
          v: "paste",
          d: "clone",
        }[k]
      : { escape: "clear", f: "fit", r: "rotate", delete: "remove" }[k];
  if (a) {
    e.preventDefault();
    act(a);
    return;
  }
  if (tools === "LED" && k.startsWith("arrow") && leds.size) {
    e.preventDefault();
    if (!e.repeat) before();
    let delta =
        (e.shiftKey ? 10 : 1) * (["arrowup", "arrowleft"].includes(k) ? -1 : 1),
      axis = ["arrowup", "arrowdown"].includes(k) ? 1 : 0;
    let points = pos.filter((p) => leds.has(p.key));
    if (points.some((p) => p.d.lock))
      return toast("Unlock these devices first");
    for (let { d, i } of points) {
      let point = cache.get(d.id)[i],
        local = axis ? point.y : point.x,
        half = (axis ? d.h : d.w) / 2;
      if (local + delta > half || local + delta < -half)
        return toast("Selection reached a component edge");
    }
    for (let { d, i } of points) {
      let offsets = (d.offsets ??= {});
      (offsets[i] ??= [0, 0])[axis] += delta;
    }
    refresh();
    return;
  }
  if (k.startsWith("arrow") && one()) {
    e.preventDefault();
    if (!e.repeat) before();
    let axis = ["arrowup", "arrowdown"].includes(k)
      ? e.ctrlKey
        ? "z"
        : "y"
      : "x";
    transform(
      axis,
      one()[axis] +
        (["arrowup", "arrowleft"].includes(k) ? -1 : 1) * (e.shiftKey ? 10 : 1),
    );
    refresh();
  }
};
function validProfile(p) {
  const num = (v, lo, hi) => Number.isFinite(v) && v >= lo && v <= hi;
  return (
    p &&
    typeof p.name === "string" &&
    Array.isArray(p.layers) &&
    p.layers.length &&
    p.layers.length <= 128 &&
    p.layers.every(
      (l) =>
        l &&
        typeof l.name === "string" &&
        (l.centre === undefined ||
          (Array.isArray(l.centre) &&
            l.centre.length === 3 &&
            l.centre.every(Number.isFinite))) &&
        (l.radial === undefined || typeof l.radial === "boolean") &&
        (l.motionPalette === undefined ||
          paletteOptions.some(([id]) => id === l.motionPalette)) &&
        (l.tailLength === undefined || num(l.tailLength, 0, 100)) &&
        (l.stagger === undefined || typeof l.stagger === "boolean") &&
        (l.trueBlack === undefined || typeof l.trueBlack === "boolean") &&
        (l.path===undefined||(Array.isArray(l.path)&&l.path.every(v=>typeof v==="string"))) && validMaps(l.colourMaps) &&
        Number.isInteger(l.mode) &&
        names[l.mode] &&
        [l.a, l.b].every((c) => /^#[a-f0-9]{6}$/i.test(c)) &&
        [l.speed, l.brightness, l.alpha, l.origin].every((v) =>
          num(v, 0, 100),
        ) &&
        num(l.angle, 0, 360) &&
        num(l.density, 10, 400) &&
        (!l.target ||
          (Array.isArray(l.target) &&
            l.target.every((v) => typeof v === "string"))),
    )
  );
}
function valid(s) {
  return (
    s?.schema === 1 &&
    (!s.settings?.skipPc ||
      (Array.isArray(s.settings.skipPc) &&
        s.settings.skipPc.every((k) => typeof k === "string"))) &&
    (!s.zones ||
      (Array.isArray(s.zones) &&
        s.zones.every(
          (g) =>
            typeof g?.name === "string" &&
            Array.isArray(g.keys) &&
            g.keys.every((k) => typeof k === "string"),
        ))) &&
    Array.isArray(s.devices) &&
    new Set(s.devices.map((d) => d?.id)).size === s.devices.length &&
    s.devices.reduce((n, d) => n + (d?.n || 0), 0) <= 24000 &&
    s.devices.length <= 180 &&
    s.devices.every(
      (d) =>
        d &&
        Object.hasOwn(types, d.kind) &&
        typeof d.out === "string" &&
        Number.isInteger(d.start) &&
        d.start >= 0 &&
        /^[a-z0-9]+$/.test(d.id) &&
        (!d.group || typeof s.groups?.[d.group]?.name === "string") &&
        (!d.offsets ||
          Object.values(d.offsets).every(
            (o) =>
              Array.isArray(o) && o.length === 2 && o.every(Number.isFinite),
          )) &&
        typeof d.remap === "object" &&
        Object.values(d.remap || {}).every(Number.isInteger) &&
        typeof d.name === "string" &&
        typeof d.id === "string" &&
        d.remap &&
        Number.isInteger(d.n) &&
        d.n >= 0 &&
        d.n <= 2048 &&
        [d.x, d.y, d.z, d.rx, d.ry, d.rz, d.w, d.h].every(Number.isFinite) &&
        d.w >= 10 &&
        d.w <= 1600 &&
        d.h >= 10 &&
        d.h <= 1600 &&
        (!d.obj ||
          (Array.isArray(d.obj) &&
            d.obj.length <= 90000 &&
            d.obj.every(Number.isFinite))),
    ) &&
    s.groups &&
    typeof s.groups === "object" &&
    Array.isArray(s.profiles) &&
    s.profiles.every(validProfile) &&
    Number.isInteger(s.slot) &&
    s.profiles[s.slot] &&
    Array.isArray(s.presets) &&
    s.presets.every((l) => validProfile({ name: "", layers: [l] })) &&
    Array.isArray(s.settings?.counts) &&
    s.settings.counts.length === 6 &&
    Array.isArray(s.settings.vendors) &&
    s.settings.vendors.length >= 3 && s.settings.vendors.length <= 12 &&
    s.settings.vendors.every(v=>typeof v==="boolean") &&
    s.profiles.every(p=>p.exe==null||typeof p.exe==="string") &&
    Number.isFinite(s.settings.fps) &&
    s.settings.fps >= 5 &&
    s.settings.fps <= 60 &&
    Number.isFinite(s.settings.transition) &&
    Number.isFinite(s.settings.grid) &&
    Number.isFinite(s.settings.gap) &&
    Object.values(s.groups).every((g) => typeof g?.name === "string")
  );
}
$("#import").onchange = async (e) => {
  let f = e.target.files[0];
  if (!f) return;
  try {
    if (f.size > 10000000) throw Error();
    let str = await f.text();
    if (fileMode === "obj") {
      let obj = modelData(str);
      before();
      let d = part("strip", f.name.slice(0, 48), 0, 0, 95, {
        obj,
        w: 180,
        h: 110,
      });
      S.devices.push(d);
      focusD(d);
      view3(true);
      return;
    }
    let v = JSON.parse(str);
    if (fileMode === "importProfile" && validProfile(v.profile)) {
      const ids = new Map(S.devices.map((d) => [d.id, d.id]));
      for (let ref of v.components || []) {
        let matches = S.devices.filter(
          (d) => d.kind === ref.kind && d.name === ref.name,
        );
        if (!ids.has(ref.id) && matches.length === 1)
          ids.set(ref.id, matches[0].id);
      }
      let missing = 0;
      for (let l of v.profile.layers)
        if (l.target)
          l.target = l.target.map((key) => {
            let [id, index] = key.split(":");
            if (ids.has(id)) return ids.get(id) + ":" + index;
            missing++;
            return key;
          });
      before();
      S.profiles.push(v.profile);
      switchProfile(S.profiles.length - 1);
      if (missing)
        toast(
          missing +
            " saved positions have no matching component. Reassign the affected layers.",
        );
    } else if (fileMode === "import" && valid(v))
      modal(
        "Replace workspace?",
        note("The imported workspace will open with live output paused."),
        "Restore",
        () => {
          before();
          S = v;
          S.settings.live = false;
          sel.clear();
          leds.clear();
          refresh();
          fit();
        },
      );
    else throw Error();
  } catch {
    toast(
      "Invalid file. Use an XXII backup or a triangulatable OBJ under 10,000 faces.",
    );
  }
};
function matchModels() {
  if (!S.settings.autoModel) return;
  let kb = models.find((n) => n.startsWith("Huntsman"));
  if (kb) S.settings.extended = kb.includes("Analog");
  for (let d of S.devices)
    if (d.kind === "keyboard" && kb) d.name = kb;
    else if (d.kind === "mouse" && models.some((n) => n.startsWith("Basilisk")))
      d.name = models.find((n) => n.startsWith("Basilisk"));
}
function migrate(txt) {
  if (!txt) return;
  let lines = txt.trim().split(/\r?\n/);
  let slot = +lines[0].split(" ")[0];
  if ([0, 1, 2].includes(slot)) S.slot = slot;
  lines.slice(1, 4).forEach((line, i) => {
    let [m, r, g, b, br, sp, rev, on] = line.split(" ").map(Number);
    if (!names[m] || ![r, g, b, br, sp, rev, on].every(Number.isFinite)) return;
    let l = layer(m);
    l.a =
      "#" +
      [r, g, b]
        .map((v) => clamp(v, 0, 255).toString(16).padStart(2, "0"))
        .join("");
    l.speed = clamp(sp, 0, 100);
    l.brightness = clamp(br, 0, 100);
    l.reverse = !!rev;
    S.profiles[i] = { layers: [l], name: "Scene " + (i + 1), exe: "" };
    if (i === slot) S.on = !!on;
  });
  let usb = lines
    .find((l) => l.startsWith("usb "))
    ?.split(" ")
    .slice(2)
    .map(Number);
  if (usb?.length === 6)
    S.settings.counts = usb.map((v) => (v <= 80 ? v : null));
}
function command(c) {
  if (c === "cycleprofile")
    return switchProfile((S.slot + 1) % S.profiles.length);
  if (powerKeys.test(c)) return switchPower(c);
  const [a, b] = c.split(":"),
    i = +b - 1;
  if (/^profile[123]$/.test(a)) return switchProfile(+a.at(-1) - 1);
  if (a === "profile") return switchProfile(i);
  let l = layerNow();
  if (a === "next" || a === "previous" || a === "effect") {
    let m =
      a === "effect"
        ? i
        : (l.mode + (a === "next" ? 1 : -1) + names.length) % names.length;
    if (names[m]) {
      pulseUntil = 0;
      testEnd = 0;
      l.mode = m;
      l.name = names[m];
    }
  } else if (["brup", "brdown", "speedup", "speeddown"].includes(a)) {
    let k = a.startsWith("br") ? "brightness" : "speed";
    l[k] = clamp(l[k] + (a.endsWith("up") ? 5 : -5), 0, 100);
  } else if (a === "layer" && profile().layers[i])
    profile().layers[i].on = !profile().layers[i].on;
  else if (a === "device" || a === "group") {
    let target = a === "device" ? S.devices[i] : Object.values(S.groups)[i];
    if (target) target.off = !target.off;
  }
  refresh();
}
function renderStats(){
 const el=$("#stats"), d=latestStats;
 if(!el||!d)return;
 const rows=[["CPU",d.cpu,"%"],["GPU",d.gpu,"%"],["RAM",d.ram,"%"],["Lighting",fpsLast," FPS"],["Est. before limit",estimate," W"],["Razer",d.ms[0]," ms"],["ASUS",d.ms[1]," ms"],["Corsair",d.ms[2]," ms"],...integrations.flatMap(([name],i)=>S.settings.vendors[3+i]?[[name,d.ms[3+i]," ms"]]:[])];
 el.innerHTML=rows.map(([k,n,u])=>'<div class="row"><strong>'+k+'</strong>'+gap+'<span>'+(n==null?"—":Number(n).toFixed(1)+u)+'</span></div>').join("")+note(autoGaming?"Game detected · reduced preview":"Normal preview budget");
}
window.receive = (v) => {
  if(v.aiSetup){
    aiSetup=v.aiSetup;
    if(!v.init){if(page===6&&prefsTab===5)pagesUI();return}
  }
  if(v.design){receiveDesign(v.design);return}
  if(v.diagnostics){diagnostics=v.diagnostics;if(page===6||page===3)pagesUI();return}
  if(v.recovery){
    if(!valid(v.recovery))return toast("No valid previous workspace found");
    return modal("Restore previous session?",note("Restores layouts and profiles with live output paused."),"Restore",()=>{before();S=v.recovery;S.settings.live=false;sel.clear();leds.clear();refresh();fit()})
  }
  if(v.addons){
    addons=v.addons;if(v.sizes)adapterSizes=v.sizes;addonBusy=!!v.addonBusy;
    addonMessage=v.adapterMessage||"";
    if(!v.init)refresh(false);
  }
  if(v.stats){latestStats=v.stats;autoGaming=v.stats.game;renderStats()}
  if(v.prepareSleep){sequence=null;dirty=true;}
  if(v.prepareSleep)send("sleep",{project:S,active,time:performance.now()/1000});

  if (typeof v.visible === "boolean") { hostVisible = v.visible; previewDirty = true; }
  if ("room" in v) {
    room = v.room;
    if (!v.init) {
      rooms.reply(v.roomReply);
      if (page === 7 || page === 5) pagesUI();
      footer();
    }
  }
  if (v.init) {
    offline = v.offline;
    models = v.models || [];
    if (valid(v.project)) S = v.project;
    else {
      migrate(v.legacy);
      if (v.project)
        toast("Workspace could not be read. Check the backup in Settings.");
    }
    if(!v.reopened&&S.settings.beforeGame!=null){if(S.profiles[S.settings.beforeGame])S.slot=S.settings.beforeGame;delete S.settings.beforeGame}
    if(Number.isInteger(v.active))active=v.active;
    matchModels();
    ready = true;
    refresh();
    size();
    fit();
    if (S.settings.updates && !offline && !v.reopened)
      send("update", "auto-" + S.settings.channel);
  }
  if (v.models && !v.init) {
    models = v.models;
    matchModels();
    refresh();
  }
  if (v.hardware) {
    hw = v.hardware;
    dirty=true;
    let linked = autoRoute();
    if (live && linkMat(S, hw.outputs)) linked = true;
    if (linked) {
      geometry();
      if (size.fitted && ![1, 2, 8, 9].includes(page)) first = true;
      else if (size.fitted) fit();
    }
    let changed = linked;
    for (let o of hw.outputs)
      if (o.vendor === 0 && !o.key.startsWith("usb-") && o.index < 2) {
        let d = S.devices.find(
          (d) => d.kind === (o.index === 0 ? "keyboard" : "mouse"),
        );
        if (
          d &&
          ((!d.out && !d.manual) || d.out?.startsWith("0-" + o.index + "-")) &&
          d.out !== o.key
        ) {
          d.out = o.key;
          changed = true;
        }
      }
    if (changed) {
      persist();
      dirty = true;
    }
    if(!dialog.open&&page===6&&[1,4].includes(prefsTab)&&!document.activeElement.matches("input,select"))pagesUI();
    if (!dialog.open && [1, 2, 3, 8, 9].includes(page)) {
      if (!document.activeElement.matches("select,input")) ui();
      else
        document.activeElement.addEventListener(
          "blur",
          () =>
            setTimeout(() => {
              if (
                !dialog.open &&
                !document.activeElement.matches("input,select")
              )
                ui();
            }, 100),
          { once: true },
        );
    }
    footer();
  }
  if ("gameFps" in v && S.settings.showFps) {
    const prev = lastGame;
    if (Number.isFinite(v.gameFps) && v.gameFps > 0) {
      lastGame = v.gameFps;
      gameTime = performance.now();
    } else if (performance.now() - gameTime > 10000) lastGame = 0;
    if (prev !== lastGame) footer();
  }
  if (v.commands) v.commands.forEach(command);
  if (v.app && v.app !== window.lastApp && v.app !== "xxii-argb.exe") {
    window.lastApp = v.app;
    let i = S.profiles.findIndex((p) => p.exe?.toLowerCase() === v.app);
    if(i>=0&&i!==S.slot){if(S.settings.returnProfile)S.settings.beforeGame??=S.slot;switchProfile(i)}
    if(i<0&&S.settings.beforeGame!=null){const old=S.settings.beforeGame;delete S.settings.beforeGame;if(S.settings.returnProfile)switchProfile(old)}
  }
  if (v.notice) toast(v.notice);
  if ("saved" in v) {
    saveMsg = v.saved ? "Saved" : "Save failed";
    footer();
  }
  if(v.signal){(metrics.events??={})[v.signal.source]={...v.signal,at:performance.now()/1000};dirty=true}
  if (v.metrics) {
    Object.assign(metrics, v.metrics);
    metrics.received = performance.now() / 1000;
    let t = performance.now() / 1000;
    if (metrics.key) metrics.keyT = t;
    if (metrics.mouse) metrics.mouseT = t;
    detectBass(metrics,t);
  }
};
window.onbeforeunload = () => {
  if (ready) send("save", S);
};
if (native) send("ready");
else {
  let project;
  try {
    project = JSON.parse(localStorage.xxii);
  } catch {}
  window.receive({ init: true, offline: true, project });
}
function schedule() {
  tick();
  setTimeout(schedule, Math.max(4, Math.floor(1000 / (live ? hz() : 24))));
}
schedule();
