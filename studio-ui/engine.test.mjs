import { test } from "node:test";
import assert from "node:assert/strict";
import {
  names,
  defaults,
  layer,
  points,
  keys,
  snap,
  compose,
  rgb,
  part,
} from "./engine.js";
const s = defaults(),
  pt = { key: "lamp", x: 0.14, y: 0.7, z: -0.25, local: 0.54 },
  metrics = {
    audio: 0.67,
    mouseT: 1,
    keyT: 1,
    temp: { cpu: 70, gpu: 50 },
    screen: [75, 115, 180],
  };
function effect(i) {
  let l = layer(i);
  return { ...l, c1: rgb(l.a), c2: rgb(l.b) };
}
test("78 effects produce finite RGB across the scene", () => {
  assert.equal(names.length, 78);
  names.forEach((name, i) => {
    for (let t of [0, 1.17, 6532.6])
      for (let x of [-3, 0.5, 4]) {
        let c = compose([effect(i)], t, { ...pt, x }, metrics);
        assert.ok(
          c.length === 3 &&
            c.every((v) => Number.isFinite(v) && v >= 0 && v <= 255),
          name + " " + c,
        );
      }
  });
});
test("solid and masked layers, blend modes and mute", () => {
  const base = { ...effect(0), brightness: 100 },
    red = { ...base, c1: [255, 0, 0], mask: new Set(["lamp"]) };
  assert.deepEqual(compose([base, red], 0, pt, metrics), red.c1);
  assert.deepEqual(
    compose([base, red], 4, { ...pt, key: "other" }, metrics),
    base.c1,
  );
  assert.deepEqual(compose([{ ...red, on: false }], 1, pt, metrics), [0, 0, 0]);
  for (let blend of ["Add", "Screen", "Multiply", "Normal"])
    assert.deepEqual(
      compose([base, { ...red, blend, alpha: 0 }], 1, pt, metrics),
      base.c1,
    );
});
test("keyboard SDK planes have unique addresses", () => {
  for (const ext of [true, false]) {
    let a = keys(ext).map((p) => p.idx);
    assert.equal(new Set(a).size, a.length);
    assert.ok(a.every((i) => i >= 0 && i < (ext ? 192 : 132)));
  }
  assert.equal(keys(true).length - keys(false).length, 32);
  assert.equal(keys(true, true).length - keys(false).length, 60);
  let primary = keys(true).flatMap((p) => [p.idx, ...(p.extra || [])]);
  assert.equal(primary.length, new Set(primary).size);
  assert.deepEqual(
    primary.sort((a, b) => a - b),
    keys(true, true)
      .map((p) => p.idx)
      .sort((a, b) => a - b),
  );
});
test("13 mouse zones map to distinct grid addresses", () => {
  let a = points(part("mouse", "test", 0, 0)).map((p) => p.idx);
  assert.equal(new Set(a).size, 13);
  assert.ok(a.every((i) => i >= 0 && i < 63));
});
test("three front fans fit exactly on 66 LEDs", () => {
  let a = s.devices
    .slice(0, 3)
    .flatMap((d, i) => points(d).map((p) => p.idx + i * 22));
  assert.deepEqual(
    a,
    Array.from({ length: 66 }, (_, i) => i),
  );
});
test("fan centres, configured gap and drag guides", () => {
  let a = part("fan", "a", 0, 0),
    b = part("fan", "b", 3, 135);
  let [x, y, guides] = snap([a, b], new Set([b.id]), 0, 0, s.settings, 1);
  assert.deepEqual([x, y], [-3, -7]);
  assert.equal(guides.length, 2);
});
test("wiring changes preserve LED keys and offsets", () => {
  let d = part("strip", "a", 1, 2),
    p = points(d)[0];
  d.reverse = true;
  d.offsets = { 0: [3, 1] };
  let q = points(d)[0];
  assert.equal(q.key, p.key);
  assert.equal(q.x, p.x + 3);
  assert.equal(q.idx, d.n - 1);
  d.remap[0] = 7;
  assert.equal(points(d)[0].idx, 7);
});

import { linkPC, portOf, isGpu, fitCount } from "./routing.js";
const hub = (port, n) => ({
  vendor: 0,
  index: 0,
  n,
  key: "usb-0f1f-" + (port - 1) + "-" + n,
  name: "Port " + port,
});
const card = (n, key = "aura-gpu") => ({
  vendor: 1,
  kind: 0x20000,
  n,
  name: "Graphics card",
  key,
});
test("One 66 LED hub chain is not confused with SDK keyboard or Chroma Link", () => {
  const project = defaults(),
    o = hub(4, 66);
  assert.equal(portOf(o), 4);
  assert.equal(portOf({ ...o, key: "0-5-link" }), 0);
  assert.equal(linkPC(project, [o]), true);
  const strip = project.devices.find((d) => d.out === o.key);
  assert.equal(strip.kind, "strip");
  assert.equal(strip.n, 66);
  assert.equal(linkPC(project, [o]), false);
  assert.equal(linkPC(project, [hub(4, 60)]), true);
  assert.equal(strip.n, 60);
  assert.equal(project.devices.length, 16);
});
test("GPU template conforms to 1, 8 and 24 LEDs and preserves regional layers", () => {
  const project = defaults(),
    gpu = project.devices.find((d) => d.kind === "gpu");
  project.profiles[0].layers[0].target = points(gpu).map((p) => p.key);
  for (const n of [1, 8, 24]) {
    const o = card(n, "card-" + n);
    assert.ok(linkPC(project, [o]));
    assert.equal(gpu.out, o.key);
    assert.equal(gpu.n, n);
    assert.deepEqual(
      project.profiles[0].layers[0].target,
      points(gpu).map((p) => p.key),
    );
  }
});
test("Ambiguous Aura choices and motherboards stay unassigned", () => {
  const project = defaults();
  assert.equal(
    isGpu({ ...card(1), kind: 0x10000, name: "ROG motherboard" }),
    false,
  );
  assert.equal(linkPC(project, [card(2), card(4, "other")]), false);
  assert.ok(
    linkPC(project, [
      card(2),
      { ...card(4, "other"), name: "ROG-STRIX-RTX4070TI" },
    ]),
  );
  assert.equal(project.devices.find((d) => d.kind === "gpu").out, "other");
});
test("Respect manual splits and preserve outputs when one vendor is offline", () => {
  const project = defaults(),
    o = hub(1, 66);
  project.devices
    .slice(0, 3)
    .forEach((d, i) =>
      Object.assign(d, { out: o.key, manual: true, start: i * 22 }),
    );
  assert.ok(linkPC(project, [o, card(3)]));
  assert.equal(project.devices.length, 15);
  assert.equal(linkPC(project, [o]), false);
  assert.equal(project.devices.find((d) => d.kind === "gpu").out, "aura-gpu");
  assert.deepEqual(
    project.devices.slice(0, 3).map((d) => d.start),
    [0, 22, 44],
  );
});

import { settings, eqPoint, updateAudio, routing, eqLevel } from "./mixer.js";
const quiet = () => Array(17).fill(0);
test("Audio defaults follow component type and allow overrides", () => {
  for (const d of defaults().devices)
    assert.equal(
      routing(d),
      ["keyboard", "ram"].includes(d.kind) ? "treble" : "bass",
    );
  assert.equal(routing({ kind: "fan", audioRoute: "treble" }), "treble");
  assert.equal(settings({ backdrop: 34 }).backdrop, 3);
});
test("Gain, zero gain, smoothing and decay", () => {
  const x = quiet();
  x[0] = 0.04;
  x[9] = 0.01;
  const l = { gain: 50 },
    m = { gain: 200 };
  const a = updateAudio(l, 0, x),
    b = updateAudio(m, 0, x);
  assert.ok(b.bars[0] > a.bars[0] && b.bars[9] > a.bars[9]);
  assert.ok(
    updateAudio({ smoothing: 100 }, 0, x).bars[0] <
      updateAudio({ smoothing: 0 }, 0, x).bars[0],
  );
  l.gain = 0;
  assert.deepEqual(updateAudio(l, 0.05, x).bars, quiet());
  for (let i = 1; i <= 80; i++) updateAudio(m, i / 20, quiet());
  assert.deepEqual(b.bars, quiet());
});
test("EQ columns rise from the bottom, and RAM sticks split the spectrum", () => {
  const ram = part("ram", "memory", 0, 0),
    ps = points(ram);
  const bars = quiet();
  bars[2] = 0.48;
  assert.equal(eqLevel(bars, eqPoint(ram, ps.at(-1), 0, 4)), 1);
  assert.equal(eqLevel(bars, eqPoint(ram, ps[0], 0, 4)), 0);
  assert.equal(eqLevel(bars, eqPoint(ram, ps.at(-1), 1, 4)), 0);
  const kb = part("keyboard", "keys", 0, 0);
  const keys = points(kb, true).map((p) => eqPoint(kb, p, 0, 0));
  assert.equal(new Set(keys.map((k) => k.lo)).size, 16);
  assert.ok(keys.some((k) => eqLevel(bars, k) > 0));
  assert.ok(keys.some((k) => k.lo === 1 && eqLevel(bars, k) === 0));
});
test("Flash cycles colours on new attacks only, with independent treble", () => {
  const l = {
    ...effect(34),
    floor: 0,
    impact: 100,
    brightness: 100,
    flashMode: "palette",
    hitA: "#ff0000",
    hitB: "#00ff00",
  };
  const render = (time, bass, kind = "fan") => {
    const data = quiet();
    data[0] = bass;
    l.audio = updateAudio(l, time, data);
    l.base = { ...l, mode: 3 };
    return compose(
      [l],
      time,
      { ...pt, d: { kind }, eq: { lo: 0, hi: 16, height: 0, steps: 10 } },
      {},
    );
  };
  assert.deepEqual(render(0, 0.3), [255, 0, 0]);
  assert.deepEqual(render(0.01, 0.3, "ram"), [0, 0, 0]);
  render(0.45, 0.3);
  assert.equal(l.audio.beat, 0);
  render(0.5, 0);
  render(0.65, 0);
  assert.deepEqual(render(0.7, 0.3), [0, 255, 0]);
  render(1.1, 0);
  assert.equal(l.audio.mix, 0);
});
test("Background runs independently in silence and respects opacity and brightness", () => {
  const l = {
    ...effect(34),
    floor: 40,
    brightness: 50,
    alpha: 50,
    backdrop: 2,
  };
  const frame = (t) => {
    l.audio = updateAudio(l, t, quiet());
    l.base = { ...l, mode: 2, brightness: 100 };
    return compose([l], t, pt, {});
  };
  assert.notDeepEqual(frame(1), frame(2));
  assert.ok(Math.abs(Math.max(...frame(3)) - 25.5) < 1e-6);
});

import { layerCentre } from "./engine.js";
import { centroid, editPose, rotateAround, pose } from "./spatial.js";
import { Vector3, Quaternion, Euler } from "three";
test("XYZ position and group rotation retain offsets and orientation", () => {
  const ds = [
    part("fan", "a", 30, 40, 90, { rx: 35, ry: -20, rz: 15 }),
    part("pump", "b", 9, 3, -16, { rx: 18, ry: 51, rz: 7 }),
  ];
  const initial = ds.map(pose);
  const centre = centroid(ds);
  const q = new Quaternion().setFromEuler(new Euler(0.7, 0.6, -0.3, "ZYX"));
  const dir = (d) =>
    new Vector3(0, 0, 1).applyEuler(
      new Euler(
        (d.rx * Math.PI) / 180,
        (d.ry * Math.PI) / 180,
        (-d.rz * Math.PI) / 180,
        "ZYX",
      ),
    );
  rotateAround(ds, initial, centre, q);
  for (const [i, d] of ds.entries())
    assert.ok(dir(d).distanceTo(dir(initial[i]).applyQuaternion(q)) < 1e-6);
  const distance = (ds) =>
    Math.hypot(...["x", "y", "z"].map((k) => ds[0][k] - ds[1][k]));
  assert.ok(centroid(ds).every((v, i) => Math.abs(v - centre[i]) < 1e-8));
  for (const k of ["x", "y", "z", "rx", "ry", "rz"]) {
    editPose(ds, k, 56);
    assert.ok(Math.abs(ds[0][k] - 56) < 1e-8);
    assert.ok(Math.abs(distance(ds) - distance(initial)) < 1e-8);
  }
});
test("Custom effect centres translate with the LEDs and preserve old layer origins", () => {
  const world = (x, y, z) => ({
    ...pt,
    x: 0.5 + x / 850,
    y: (y + 240) / 840,
    z: z / 500,
  });
  const l = effect(33);
  assert.deepEqual(layerCentre(l), [0, 180, 0]);
  l.origin = 10;
  assert.deepEqual(layerCentre(l), [-340, 180, 0]);
  const color = (l, x, y, z) => compose([l], 1.1, world(x, y, z), metrics);
  l.centre = [0, 0, 0];
  const red = color(l, 80, 0, 0);
  assert.deepEqual(red, color(l, 0, 80, 0));
  const cmp = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 1e-8);
  assert.ok(cmp(red, color(l, 0, 0, 80)));
  assert.ok(!cmp(red, color(l, 80, 0, 55)));
  l.centre = [10, 20, -30];
  assert.ok(cmp(red, color(l, 90, 20, -30)));
  l.mode = 3;
  l.radial = true;
  assert.ok(cmp(color(l, 20, 20, -30), color(l, 10, 20, -20)));
  assert.ok(!cmp(color(l, 20, 20, -30), color(l, 100, 20, -30)));
});

import { ensureMat, linkMat, matOutput } from "./routing.js";
const padSDK = {
  vendor: 0,
  index: 2,
  n: 15,
  key: "0-2-4d6f757365206d6174-15",
  name: "Mouse mat",
};
test("A legacy layout gains a single pad below the mouse without reordering shortcuts", () => {
  const s = defaults();
  const old = s.devices.pop();
  delete s.matAdded;
  const ids = s.devices.map((d) => d.id);
  const mat = ensureMat(s);
  assert.deepEqual(
    s.devices.slice(0, -1).map((d) => d.id),
    ids,
  );
  assert.equal(mat.z < s.devices.at(-2).z, true);
  assert.equal(ensureMat(s), mat);
  assert.equal(mat.n, 15);
  const leds = points(mat);
  assert.equal(leds.length, 15);
  assert.ok(
    leds.every((p) => Math.abs(p.x) < mat.w / 2 && Math.abs(p.y) < mat.h / 2),
  );
  s.devices.pop();
  assert.equal(ensureMat(s), undefined);
  assert.ok(ensureMat(s, true));
  s.devices.pop();
  s.devices.push({ ...old, hidden: true });
  delete s.matAdded;
  assert.equal(ensureMat(s).hidden, true);
  assert.equal(ensureMat(s, true).hidden, false);
  assert.equal(s.devices.length, 15);
});
test("Only free Chroma mousepad routes are claimed and existing wiring stays intact", () => {
  const s = defaults(),
    d = s.devices.at(-1);
  assert.equal(matOutput({ ...padSDK, key: "usb-0f1f-2-15" }), false);
  assert.equal(linkMat(s, [{ ...padSDK, vendor: 2 }]), false);
  d.manual = true;
  assert.equal(linkMat(s, [padSDK]), false);
  d.manual = false;
  s.devices[0].out = padSDK.key;
  assert.equal(linkMat(s, [padSDK]), false);
  s.devices[0].out = "";
  d.out = "my-custom-device";
  assert.equal(linkMat(s, [padSDK]), false);
  d.out = "";
  d.n = 24;
  assert.equal(linkMat(s, [padSDK]), true);
  assert.equal(d.n, 15);
  d.remap = { 0: 14, 14: 0 };
  assert.equal(linkMat(s, [padSDK]), false);
  assert.equal(points(d)[0].idx, 14);
});

import { showLayout, firstShow, shows, paletteOptions } from "./showcase.js";
function tracks(ds) {
  const layout = showLayout(ds);
  return ds.map((d) => {
    const ps = points(d, true);
    return ps.map((p) => ({
      ...p,
      d,
      local: p.i / ps.length,
      eq: eqPoint(d, p, 0, 1),
      show: layout(d, p, ps.length),
    }));
  });
}
function brightIndex(l, ps, turn) {
  const power = ps.map((p) =>
    Math.max(...compose([l], turn / (0.16 + 0.016 * l.speed), p, metrics)),
  );
  return power.indexOf(Math.max(...power));
}
test("Spin & Rain makes one turn on every component and changes colour at each boundary", () => {
  const ds = [
    ...defaults().devices.slice(0, 3),
    part("pump", "Pump", 73, 0, 58),
    part("ring", "Ring", 0, 0, 0, { n: 12, rx: 90 }),
  ];
  const l = {
    ...effect(41),
    motionPalette: "custom",
    c1: [255, 0, 0],
    c2: [0, 0, 255],
    brightness: 100,
  };
  for (const ps of tracks(ds)) {
    for (let i = 0; i < ps.length; i++) {
      assert.equal(brightIndex(l, ps, i / ps.length), i);
      assert.equal(
        brightIndex({ ...l, reverse: true }, ps, i / ps.length),
        (ps.length - i) % ps.length,
      );
    }
    const period = 1 / (0.16 + 0.016 * l.speed);
    const colour = (t) => compose([l], period * t, ps[0], metrics);
    for (const t of [0, 0.3, 0.99, 2.02])
      assert.ok(colour(t)[0] > colour(t)[2]);
    for (const t of [1.001, 1.9]) assert.ok(colour(t)[0] < colour(t)[2]);
  }
  const [left, right] = tracks(ds);
  assert.notEqual(
    brightIndex({ ...l, stagger: true }, left, 0.1),
    brightIndex({ ...l, stagger: true }, right, 0.1),
  );
});
test("Drops fall down each RAM stick independently, reverse locally and remain stable after XYZ rotation", () => {
  const ds = defaults().devices.filter((d) => d.kind === "ram");
  ds[0].rx = 61;
  ds[0].rz = 90;
  const [ps, next] = tracks(ds),
    l = effect(41);
  const sweep = (reverse) =>
    [0, 0.22, 0.44, 0.66].map((t) => brightIndex({ ...l, reverse }, ps, t));
  assert.deepEqual(sweep(false), [0, 3, 6, 9]);
  assert.deepEqual(sweep(true), [9, 6, 3, 0]);
  assert.notEqual(brightIndex(l, ps, 0), brightIndex(l, next, 0));
});
test("All showcase palettes animate on real device paths, including audio backgrounds and one-LED outputs", () => {
  const ds = defaults().devices.concat(
    part("strip", "single", 0, 0, 0, { n: 1 }),
  );
  const all = tracks(ds).flat();
  assert.equal(names[40], "Custom wave");
  for (let mode = firstShow; mode < firstShow + shows.length; mode++) {
    const cfg = settings({ backdrop: String(mode) });
    assert.equal(cfg.backdrop, mode);
    for (const [motionPalette] of paletteOptions) {
      const l = { ...effect(mode), motionPalette, brightness: 100 };
      const background = {
        ...effect(34),
        brightness: 100,
        base: l,
        audio: { cfg, bars: Array(17).fill(1), mix: 0 },
      };
      for (const p of all) {
        const a = compose([l], 0, p, metrics),
          b = compose([l], 995.123, p, metrics);
        assert.ok(
          [...a, ...b].every(
            (v) => Number.isFinite(v) && v >= 0 && v <= 255.0000001,
          ),
        );
        assert.ok(
          compose([background], 0, p, metrics).every(
            (c, i) => Math.abs(c - a[i]) < 1e-9,
          ),
        );
      }
      assert.ok(
        all.some(
          (p) =>
            Math.abs(
              compose([l], 0, p, metrics)[0] - compose([l], 1.2, p, metrics)[0],
            ) > 10,
        ),
      );
    }
  }
  assert.equal(settings({ backdrop: 34 }).backdrop, 3);
});

import { categories, makeMap, compileMap, validMaps, sample } from "./ramp.js";
test("Every effect is in exactly one category with stable IDs", () => {
  assert.deepEqual(
    categories.flatMap(([, m]) => m).sort((a, b) => a - b),
    names.map((_, i) => i),
  );
  assert.equal(names[41], "Spin & Rain");
  assert.equal(names[47], "Rainbow Reactor Charge");
});
test("Spin & Rain keeps the last pass behind the advancing colour, even in reverse", () => {
  const [ring, ram] = tracks([
    part("fan", "ring", 0, 0, 0, { n: 20 }),
    part("ram", "stick", 0, 0),
  ]);
  const l = {
    ...effect(41),
    brightness: 100,
    motionPalette: "custom",
    c1: [255, 0, 0],
    c2: [0, 0, 255],
  };
  const time = (turn) => turn / (0.16 + 0.016 * l.speed);
  const red = (p, t, reverse = false) => {
    const [r, , b] = compose([{ ...l, reverse }], time(t), p, metrics);
    assert.ok(Math.max(r, b) > 70);
    return r > b;
  };
  for (const sign of [1, -1]) {
    const reverse = sign < 0;
    for (const i of [1, 4, 7, 11, 17]) {
      const p = ring[(20 + sign * i) % 20];
      assert.equal(red(p, 1.01, reverse), true);
      assert.equal(red(p, 1 + i / 20 - 0.005, reverse), true);
      assert.equal(red(p, 1 + i / 20 + 0.005, reverse), false);
      assert.equal(red(p, 2.01, reverse), false);
      assert.equal(red(p, 2 + i / 20 + 0.005, reverse), true);
    }
  }
  assert.equal(red(ram[1], 1.23), false);
  assert.equal(red(ram[8], 1.23), true);
  assert.equal(red(ram[8], 1.92), false);
});
test("Rainbow reactor progressively fills a full spectrum, then discharges", () => {
  const [fan] = tracks([part("fan", "f", 0, 0, 0, { n: 30 })]);
  const l = { ...effect(47), brightness: 100 };
  const pixels = (f) =>
    fan.map((p) =>
      compose([l], f / ((0.16 + 0.016 * l.speed) * 0.72), p, metrics),
    );
  assert.ok(pixels(0.2).filter((c) => Math.max(...c) > 70).length < 13);
  const bright = pixels(0.719);
  assert.equal(bright.filter((c) => Math.max(...c) > 70).length, 30);
  assert.equal(new Set(bright.map((c) => c.indexOf(Math.max(...c)))).size, 3);
  assert.ok(pixels(0.999).every((c) => Math.max(...c) < 24));
});
test("Gradient modes and map constraints", () => {
  const m = makeMap(["#ff0000", "#00ff00", "#0000ff"], 30);
  m.stops[1][0] = 20;
  assert.ok(validMaps({ 30: m }));
  assert.deepEqual(sample(compileMap(m), 0.1), [127.5, 127.5, 0]);
  m.blend = "steps";
  assert.deepEqual(sample(compileMap(m), 0.17), [0, 255, 0]);
  m.blend = "smooth";
  assert.ok(sample(compileMap(m), 0.05)[1] < 63);
  assert.ok(!validMaps({ 78: m }));
  for (const invalid of [
    [],
    [[0, "red"]],
    [
      [0, "#ffaabb"],
      [0, "#000000"],
    ],
    [[101, "#abcdef"]],
    Array.from({ length: 13 }, (_, i) => [i, "#000000"]),
  ]) {
    assert.equal(validMaps({ 0: { ...m, stops: invalid } }), false);
  }
});
test("Custom colours override each rendering path, including reactive backdrops", () => {
  const rgb = makeMap(["#00ff00"], 30);
  rgb.accent = "#00ff00";
  const ramp = compileMap(rgb);
  const points = tracks(defaults().devices).flat();
  for (let mode = 0; mode < names.length; mode++) {
    let l = { ...effect(mode), ramp, brightness: 100 };
    if (mode === 34) {
      l.audio = {
        cfg: settings({ flashMode: "rainbow" }),
        bars: Array(17).fill(1),
        mix: 1,
        beat: 1,
      };
      l.base = { ...effect(47), ramp };
    }
    let max = 0;
    // Sparse flashes can leave the entire test rig dark at a single instant.
    for (let j=0;j<(mode>=56?36:1);j++) for (const p of points) {
      const c = compose([l], 1.1+j/13, { ...pt, ...p, route:p.local,...(mode>=56?{x:0.5+(p.x+p.d.x)/850,y:(240+p.y+p.d.y)/840,z:0}:{}) }, {...metrics,impact:1});
      assert.ok(c[0] === 0 && c[2] === 0 && Number.isFinite(c[1]), names[mode]);
      max = Math.max(max, c[1]);
    }
    assert.ok(max > 0, names[mode]);
  }
});

import { hasFade } from "./envelope.js";
test("Every LED reaches literal black on fade patterns, at gaming FPS including max speed", () => {
  const list = tracks([
    part("fan", "Fan", 0, 0),
    part("pump", "Pump", 0, 0),
    part("ram", "RAM", 0, 0),
    part("strip", "Strip", 0, 0),
  ]).flat();
  for (let mode = 0; mode < names.length; mode++) {
    if (!hasFade(mode)) continue;
    const l = { ...effect(mode), speed: 100, brightness: 100 };
    for (const [i, p] of list.entries()) {
      const pos = { ...pt, ...p, x: i * 0.013, y: i * 0.011 };
      let dark = false,
        lit = false;
      for (let j = 0; j < 15 * 20 && !(dark && lit); j++) {
        const c = compose([l], (j + 0.42) / 15, pos, metrics);
        if (c.every((x) => x === 0)) dark = true;
        if (c.some((x) => x > 1)) lit = true;
      }
      assert.ok(
        dark && lit,
        names[mode] + " " + i + " dark=" + dark + " lit=" + lit,
      );
    }
  }
});
test("Black at the end of a charge is held for every pixel and doesn't crush dim user colours", () => {
  const ps = tracks(defaults().devices).flat();
  for (const mode of [44, 47]) {
    const l = { ...effect(mode), speed: 100 };
    const period = 1 / (0.72 * (0.16 + 0.016 * l.speed));
    for (const phase of [0.917, 0.95, 0.99]) {
      assert.ok(
        ps.every((p) =>
          compose([l], phase * period, p, metrics).every((c) => c === 0),
        ),
      );
      assert.ok(
        ps.every((p) =>
          compose(
            [{ ...l, trueBlack: false }],
            phase * period,
            p,
            metrics,
          ).some((c) => c > 0),
        ),
      );
    }
  }
  const dim = { ...effect(0), c1: [1, 2, 1], brightness: 100 };
  assert.deepEqual(compose([dim], 0, pt, metrics), [1, 2, 1]);
  assert.deepEqual(
    compose([effect(1)], 0.5 / (0.05 + 0.007 * 26), pt, metrics),
    [0, 0, 0],
  );
});

test("black reveals the nearest lit layer, with an opaque override", () => {
  const base = { ...effect(0), brightness: 100, c1: [0, 0, 240] };
  const red = { ...base, c1: [200, 0, 0], mask: new Set(["lamp"]) };
  const black = { ...base, c1: [0, 0, 0] };
  for (const blend of ["Normal", "Multiply", "Screen", "Add"]) {
    const stack = [base, red, { ...black, blend }, black];
    assert.deepEqual(compose(stack, 0, pt, metrics), red.c1);
    assert.deepEqual(compose(stack, 0, {...pt, key:"other"}, metrics), base.c1);
  }
  assert.deepEqual(compose([base, {...black, transparentBlack:false}], 0, pt, metrics), black.c1);
  assert.deepEqual(compose([base, {...red, alpha:50}], 0, pt, metrics), [100,0,120]);
  assert.deepEqual(compose([base, {...red, c1:[1,0,0]}], 0, pt, metrics), [1,0,0]);
  assert.deepEqual(compose([base, {...red, brightness:0}], 0, pt, metrics), base.c1);
});
test("pulse reveals the base at blackout and covers it again at peak", () => {
  const base = { ...effect(0), brightness:100, c1:[0,0,255] };
  const pulse = { ...effect(1), brightness:100, c1:[255,0,0] };
  assert.deepEqual(compose([base,pulse], 0.5/(0.05+0.007*pulse.speed), pt, metrics), base.c1);
  assert.deepEqual(compose([base,pulse], 0, pt, metrics), pulse.c1);
});
import {layerBand} from "./colour-editor.js";
test("the editor resolves swatches for all spatial presets",()=>{
 for(let id=56;id<78;id++){
   const colours=layerBand(effect(id),id);
   assert.ok(colours.length>=2 && colours.every(c=>/^#[a-f0-9]{6}$/i.test(c)));
 }
});

import {prepare,calibrate,limit,processPixel} from "./creative.js";
test("folder brightness, timeline interpolation, soft black and channel order",()=>{
 const red={...effect(0),brightness:100,c1:[255,0,0],folder:"g",period:10,keys:[[0,0],[100,100]]};
 const v=prepare(red,{folders:{g:{opacity:50,brightness:70}}},5,{});
 assert.equal(v.alpha,25);assert.equal(v.brightness,70);
 const top={...effect(0),brightness:100,c1:[0,0,50],soft:true};
 assert.deepEqual(compose([red,top],0,pt,{}),[127.5,0,25]);
 assert.equal(calibrate({order:"GRB",red:50},0x804002),0x404002);
 const pixels={x:[0xffffff,0xffffff]};assert.ok(Math.abs(limit(pixels,0.3)-0.6)<1e-9);
 assert.equal(pixels.x[0],0x7f7f7f);
});
test("event timeout, media mapping and screen grid",()=>{
 const event={nodes:[{op:"Event",amount:100,source:"OBS"}]},p={route:0.1,x:0,y:0},m={events:{OBS:{at:1,duration:2,level:1,rgb:[8,9,10]}}};
 assert.deepEqual(processPixel(event,p,[0,0,0],2,m),[8,9,10]);
 assert.deepEqual(processPixel(event,p,[1,2,3],4,m),[0,0,0]);
 assert.deepEqual(processPixel({bitmap:"112233",brightness:100},p,[],2,m),[17,34,51]);
 assert.deepEqual(processPixel({nodes:[{op:"Screen",amount:100}]},p,[0,0,0],2,{grid:[[1,2,3]]}),[1,2,3])
});
