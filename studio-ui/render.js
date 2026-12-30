import { TransformControls } from "three/examples/jsm/controls/TransformControls.js";
import * as T from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { clamp, matPoint } from "./engine";
const rad = Math.PI / 180;
export const shape = (c, x, y, w, h, r, col) => {
  c.beginPath();
  c.roundRect(x, y, w, h, r);
  c.fillStyle = col;
  c.fill();
};
function disc(c, x, y, r, col) {
  c.beginPath();
  c.arc(x, y, r, 0, Math.PI * 2);
  c.fillStyle = col;
  c.fill();
}
function text(c, s, x, y, n = 12, col = "#92929e") {
  c.font = "600 " + n + "px Segoe UI, sans-serif";
  c.fillStyle = col;
  c.textAlign = "center";
  c.textBaseline = "middle";
  c.fillText(s, x, y);
}
export function body(c, d, pts, lit, selected) {
  let { w, h, kind: k } = d,
    X = -w / 2,
    Y = -h / 2;
  const box = (x, y, a, b, r, col) => shape(c, x, y, a, b, r, col);
  let rounding =
    k === "mouse"
      ? w * 0.49
      : k === "pump" || k === "ring"
        ? w * 0.5
        : Math.min(8, h * 0.25);
  box(X, Y, w, h, rounding, "#51525f");
  box(X + 1, Y + 1, w - 2, h - 2, rounding, "#16171d");
  if (k === "fan") {
    for (let i of [-1, 1])
      for (let j of [-1, 1])
        disc(c, i * w * 0.433, j * h * 0.433, w * 0.022, "#06070b");
    disc(c, 0, 0, w * 0.47, "#090a0d");
    c.save();
    c.scale(w / 118, h / 118);
    for (let i = 0; i < 9; i++) {
      c.rotate((Math.PI * 2) / 9);
      c.beginPath();
      c.moveTo(0, 0);
      c.bezierCurveTo(13, -10, 38, -14, 43, 8);
      c.bezierCurveTo(24, 5, 15, 25, 0, 0);
      let g = c.createLinearGradient(0, 0, 45, 0);
      g.addColorStop(0, "#16171c");
      g.addColorStop(1, "#404251");
      c.fillStyle = g;
      c.fill();
    }
    disc(c, 0, 0, 15, "#111218");
    disc(c, 0, 0, 11, "#262731");
    text(c, "X", 0, 0, 10);
    c.restore();
  } else if (k === "keyboard") {
    box(X + 5, h * 0.09, w - 10, h * 0.4, 7, "#101015");
    text(c, "X X I I", 0, h * 0.29, h * 0.039, "#3f404b");
  } else if (k === "mat" && w > 50 && h > 50) {
    box(X + 10, Y + 10, w - 20, h - 20, 6, "#23242d");
    text(
      c,
      "X X I I",
      w * 0.31,
      h * 0.36,
      Math.min(w * 0.05, h * 0.06),
      "#747486",
    );
  } else if (k === "mouse") {
    box(-1, Y + 1, 2, h * 0.43, 1, "#07070a");
    box(-10, Y + h * 0.12, 20, h * 0.25, 9, "#050507");
    for (let i = 0; i < 2; i++) box(-8, i * 13 - 8, 16, 10, 3, "#353641");
  } else if (k === "gpu") {
    box(X + 5, Y + 4, w - 10, h * 0.68, 5, "#24252d");
    for (let i = 0; i < 9; i++) {
      c.save();
      c.translate(X + w * 0.06 + i * w * 0.023, -h * 0.14);
      c.rotate(0.45);
      box(-2, -h * 0.21, 4, h * 0.42, 1, "#121317");
      c.restore();
    }
    text(
      c,
      "ROG   /   RTX 4070 Ti",
      w * 0.115,
      -h * 0.11,
      Math.min(h * 0.24, w / 17),
      "#dedee7",
    );
  } else if (k === "pump") {
    disc(c, 0, 0, w * 0.31, "#0b0c11");
    text(c, "XXII", 0, 0, w * 0.17, "#eeeef5");
  }
  for (let p of pts) {
    let color = lit.get(p.key) || "#14151b",
      x = p.x - p.w / 2,
      y = p.y - p.h / 2;

    if (k === "mat") {
      const a = (4 * (p.i + 0.014)) / pts.length,
        b = (4 * (p.i + 0.986)) / pts.length;
      c.save();
      c.translate(...(d.offsets?.[p.i] || [0, 0]));
      c.beginPath();
      c.moveTo(...matPoint(w, h, a));
      for (let corner = Math.ceil(a); corner < b; corner++)
        c.lineTo(...matPoint(w, h, corner));
      c.lineTo(...matPoint(w, h, b));
      c.strokeStyle = color;
      c.lineJoin = "round";
      c.lineWidth = Math.min(5, w / 5, h / 5);
      c.stroke();
      c.globalAlpha = 0.16;
      c.lineWidth += 5;
      c.stroke();
      c.restore();
    } else if (k === "fan" || k === "ring" || k === "pump") {
      let a = (p.i * 2 * Math.PI) / pts.length - Math.PI / 2;
      c.strokeStyle = color;
      c.lineWidth = Math.max(3, w * 0.059);
      c.beginPath();
      let off = d.offsets?.[p.i] || [0, 0];
      c.ellipse(
        off[0],
        off[1],
        w * 0.425,
        h * 0.425,
        0,
        a - 2.94 / pts.length,
        a + 2.94 / pts.length,
      );
      c.stroke();
      c.globalAlpha = 0.13;
      c.lineWidth += 5;
      c.stroke();
      c.globalAlpha = 1;
    } else {
      if (k !== "keyboard") {
        c.globalAlpha = 0.15;
        box(x - 2, y - 2, p.w + 4, p.h + 4, 5, color);
        c.globalAlpha = 1;
      }
      box(x, y, p.w, p.h, k === "mouse" ? 5 : 2, color);
    }
    c.shadowBlur = 0;
    if (k === "keyboard" && p.w > 10 && p.h > 10) {
      box(x + 1.3, y + 1.3, p.w - 2.6, p.h - 2.6, 2, "#1a1b22");
      text(
        c,
        p.name,
        p.x,
        p.y,
        Math.max(5, Math.min(p.h * 0.42, p.w / (p.name.length * 0.61))),
        color === "#000000" ? "#555661" : "#d3d4df",
      );
    }
    if (selected.has(p.key)) {
      c.strokeStyle = "white";
      c.lineWidth = 2;
      c.strokeRect(x - 1, y - 1, p.w + 2, p.h + 2);
    }
  }
}
export function chassis(c) {
  const box = (...a) => shape(c, ...a);
  box(-287, -239, 574, 478, 9, "#545560");
  box(-284, -236, 568, 472, 7, "#18191f");
  box(-276, -227, 413, 395, 6, "#0f1016");
  box(-266, -97, 390, 252, 6, "#23242d");
  for (let i = 0; i < 12; i++) {
    box(-130 + i * 5, -94, 2, 40, 1, "#3b3b48");
    box(-253, 65 + i * 7, 87, 3, 1, "#121318");
  }
  for (let i = 0; i < 4; i++) {
    box(-25 + i * 10, -90, 5, 28, 1, "#121216");
    box(130, 1 + i * 24, 9, 15, 2, "#383941");
  }
  box(146, -226, 134, 397, 5, "#0c0d12");
  box(-274, 175, 548, 50, 4, "#25262d");
  for (let i = 0; i < 32; i++) box(-261 + 7 * i, 188, 3, 23, 1, "#111116");
  text(c, "CORSAIR   /   4000D", 164, 200, 13, "#9e9eaa");
  for (let x of [-245, 245]) box(x - 25, 239, 50, 9, 2, "#3a3b43");
}
export function modelData(str) {
  const verts = [],
    tri = [];
  if (str.length > 4000000) throw Error();
  for (let l of str.split(/\r?\n/)) {
    let [tag, ...rest] = l.trim().split(/\s+/);
    if (tag === "v") {
      const v = rest.slice(0, 3).map(Number);
      if (
        v.length !== 3 ||
        v.some((x) => !Number.isFinite(x) || Math.abs(x) > 1e6)
      )
        throw Error();
      verts.push(v);
    }
    if (tag === "f") {
      let f = rest
        .map((n) => parseInt(n.split("/")[0]))
        .map((n) => verts[n < 0 ? verts.length + n : n - 1]);
      for (let j = 2; j < f.length; j++) {
        tri.push(...f[0], ...f[j - 1], ...f[j]);
        if (tri.length > 90000) throw Error();
      }
    }
  }
  if (!tri.length) throw Error();
  return tri;
}
export function create3D(canvas) {
  let renderer = new T.WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.setPixelRatio(Math.min(2, devicePixelRatio));
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(39, 1, 1, 12000),
    controls = new OrbitControls(camera, canvas);
  controls.mouseButtons = {
    LEFT: null,
    MIDDLE: T.MOUSE.PAN,
    RIGHT: T.MOUSE.ROTATE,
  };
  // Reuse the editor's pointer capture so a handle drag cannot begin a box
  // selection or move an object underneath it.
  const gizmo = new TransformControls(camera);
  const pivot = new T.Object3D();
  scene.add(pivot, gizmo.getHelper());
  gizmo.detach();
  gizmo.setSize(0.84);
  const pointer = (x, y, button) => ({
    x: (2 * x) / canvas.clientWidth - 1,
    y: 1 - (2 * y) / canvas.clientHeight,
    button,
  });
  function handles(mode, at) {
    if (gizmo.dragging) return;
    if (!at) {
      if (gizmo.object) gizmo.detach();
      return;
    }
    pivot.position.set(at[0], -at[1], at[2]);
    pivot.quaternion.identity();
    if (mode !== gizmo.mode) {
      gizmo.axis = null;
      gizmo.setMode(mode);
    }
    if (!gizmo.object) gizmo.attach(pivot);
  }
  controls.minDistance = 130;
  controls.maxDistance = 6000;
  const ray = new T.Raycaster(),
    objects = new Map(),
    light = new T.DirectionalLight(0xffffff, 2.6);
  light.position.set(-200, 430, 500);
  scene.add(light, new T.HemisphereLight(0xeeeeff, 0x454557, 1.8));
  const box = (g, x, y, z, w, h, depth, color = 0x25262e, alpha = 1) => {
    let m = new T.Mesh(
      new T.BoxGeometry(w, h, depth),
      new T.MeshStandardMaterial({
        color,
        metalness: 0.33,
        roughness: 0.5,
        transparent: alpha < 1,
        opacity: alpha,
        depthWrite: alpha === 1,
      }),
    );
    m.position.set(x, y, z);
    g.add(m);
    return m;
  };
  let chassisGroup = null;
  function clear(g) {
    scene.remove(g);
    g.traverse((m) => {
      m.geometry?.dispose();
      m.material?.map?.dispose();
      m.material?.dispose();
    });
  }
  function plate(g, w, h, z) {
    let can = document.createElement("canvas");
    can.width = Math.ceil(2 * w);
    can.height = Math.ceil(2 * h);
    let ctx = can.getContext("2d");
    ctx.translate(w, h);
    ctx.scale(2, 2);
    let tex = new T.CanvasTexture(can);
    tex.colorSpace = T.SRGBColorSpace;
    let mesh = new T.Mesh(
      new T.PlaneGeometry(w, h),
      new T.MeshBasicMaterial({
        map: tex,
        transparent: true,
        side: T.DoubleSide,
        alphaTest: 0.1,
      }),
    );
    mesh.position.z = z;
    g.add(mesh);
    return { mesh, ctx, tex };
  }
  function makeCase(glass) {
    let g = new T.Group();
    scene.add(g);
    box(g, 0, 0, -115, 575, 478, 12);
    box(g, 0, 234, -10, 574, 9, 220);
    box(g, 0, -221, -10, 574, 32, 220);
    for (let x of [-284, 284]) {
      box(g, x, 0, -10, 9, 476, 208);
      for (let z of [-110, 94]) box(g, x, 0, z, 11, 478, 12, 0x474853);
    }
    box(g, 0, -202, -14, 552, 54, 186);
    box(g, -67, 20, -80, 385, 306, 18, 0x171820);
    for (let i = 0; i < 8; i++)
      box(g, -223, -46 - i * 13, -62, 65, 8, 14, 0x373942);
    let { ctx } = plate(g, 574, 498, -65);
    chassis(ctx);
    if (glass) box(g, 0, 0, 114, 580, 480, 3, 0x829cbe, 0.15);
    g.userData.glass = glass;
    return g;
  }
  function sync(ds, opt) {
    if (
      chassisGroup &&
      (!opt.case || chassisGroup.userData.glass !== opt.glass)
    ) {
      clear(chassisGroup);
      chassisGroup = null;
    }
    if (!chassisGroup && opt.case) chassisGroup = makeCase(opt.glass);
    for (let [k, e] of objects)
      if (!ds.includes(e.d) || e.dim !== e.d.w + "|" + e.d.h) {
        clear(e.g);
        objects.delete(k);
      }
    for (let d of ds) {
      let e = objects.get(d.id);
      if (!e) {
        let g = new T.Group();
        scene.add(g);
        let depth =
          {
            gpu: 105,
            fan: 26,
            ram: 13,
            pump: 43,
            keyboard: 20,
            mouse: 50,
            mat: 5,
          }[d.kind] || 10;
        if (d.obj) {
          let geom = new T.BufferGeometry();
          geom.setAttribute("position", new T.Float32BufferAttribute(d.obj, 3));
          geom.computeVertexNormals();
          geom.center();
          geom.computeBoundingBox();
          let v = geom.boundingBox.getSize(new T.Vector3());
          geom.scale(d.w / (v.x || 1), d.h / (v.y || 1), 80 / (v.z || 1));
          g.add(
            new T.Mesh(
              geom,
              new T.MeshStandardMaterial({
                color: 0x727483,
                side: T.DoubleSide,
              }),
            ),
          );
          depth = 82;
        } else if (["pump", "mouse", "ring"].includes(d.kind)) {
          let b = new T.Mesh(
            new T.CylinderGeometry(0.47, 0.5, depth, 48),
            new T.MeshStandardMaterial({ color: 0x252632 }),
          );
          b.rotation.x = Math.PI / 2;
          b.scale.set(d.w, 1, d.h);
          g.add(b);
        } else box(g, 0, 0, 0, d.w, d.h, depth, 0x24252c);
        if (d.kind === "gpu")
          for (let i of [-1, 0, 1]) {
            let disk = new T.Mesh(
              new T.CylinderGeometry(45, 45, 5, 40),
              new T.MeshStandardMaterial({ color: 0x11121a }),
            );
            disk.position.set(i * d.w * 0.316, -d.h / 2, 0);
            g.add(disk);
            for (let j = 0; j < 9; j++) {
              let b = box(
                g,
                i * d.w * 0.316 + Math.cos(0.698 * j) * 24,
                -d.h / 2 - 3,
                Math.sin(0.698 * j) * 24,
                33,
                2,
                9,
                0x414451,
              );
              b.rotation.y = -0.698 * j + 0.3;
            }
          }
        let edge = new T.LineSegments(
          new T.EdgesGeometry(new T.BoxGeometry(d.w + 4, d.h + 4, depth + 4)),
          new T.LineBasicMaterial({ color: 0xff485e }),
        );
        g.add(edge);
        e = {
          d,
          g,
          depth,
          edge,
          dim: d.w + "|" + d.h,
          ...plate(g, d.w, d.h, depth / 2 + 0.5),
        };
        objects.set(d.id, e);
      }
      e.edge.material.color.set(/^#[0-9a-f]{6}$/i.test(opt.highlight)?opt.highlight:"#fa4056");
      e.g.position.set(d.x, -d.y, d.z);
      e.g.rotation.set(d.rx * rad, d.ry * rad, -d.rz * rad, "ZYX");
      e.g.updateMatrixWorld(true);
    }
  }
  function resize() {
    let w = canvas.clientWidth || 1,
      h = canvas.clientHeight || 1;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
  }
  function fit(ds, showCase = true) {
    resize();
    let b = new T.Box3();
    for (let d of ds) b.expandByObject(objects.get(d.id).g);
    if (showCase && chassisGroup) b.expandByObject(chassisGroup);
    if (b.isEmpty()) return;
    let v = b.getSize(new T.Vector3()),
      center = b.getCenter(new T.Vector3());
    controls.target.copy(center);
    camera.position
      .copy(center)
      .addScaledVector(
        new T.Vector3(0.43, 0.32, 1).normalize(),
        Math.max(v.y + v.z * 0.32, (v.x + v.z * 0.5) / camera.aspect) * 1.69 +
          100,
      );
    controls.update();
  }
  function setRay(x, y) {
    ray.setFromCamera(
      {
        x: (x * 2) / canvas.clientWidth - 1,
        y: 1 - (y * 2) / canvas.clientHeight,
      },
      camera,
    );
  }
  return {
    sync,
    fit,
    resize,
    controls,
    handles,
    hoverHandle(x, y) {
      const old = gizmo.axis;
      gizmo.pointerHover(pointer(x, y, -1));
      return old !== gizmo.axis;
    },
    beginHandle(x, y) {
      if (!gizmo.object) return false;
      scene.updateMatrixWorld(true);
      gizmo.pointerHover(pointer(x, y, 0));
      if (!gizmo.axis) return false;
      // Update the drag plane for the current axis even on touch-down.
      gizmo.getHelper().updateMatrixWorld(true);
      gizmo.pointerDown(pointer(x, y, 0));
      if (gizmo.dragging) controls.enabled = false;
      return gizmo.dragging;
    },
    moveHandle(x, y, snap) {
      gizmo.setTranslationSnap(snap ? 5 : null);
      gizmo.setRotationSnap(snap ? 15 * rad : null);
      gizmo.pointerMove(pointer(x, y, -1));
      const p = pivot.position;
      return { xyz: [p.x, -p.y, p.z], q: pivot.quaternion.clone() };
    },
    endHandle() {
      gizmo.pointerUp({ button: 0 });
      controls.enabled = true;
    },
    screenPoint([x, y, z]) {
      const v = new T.Vector3(x, -y, z).project(camera);
      return [
        ((v.x + 1) * canvas.clientWidth) / 2,
        ((1 - v.y) * canvas.clientHeight) / 2,
      ];
    },
    pick(x, y) {
      setRay(x, y);
      let pick,
        dist = Infinity;
      for (let e of objects.values()) {
        let hit = ray.intersectObject(e.mesh, false)[0];
        if (!hit) {
          // Also select a part edge-on or from the rear.
          const side = ray
            .intersectObject(e.g, true)
            .find((h) => h.object.isMesh);
          if (side) {
            const point = e.g.worldToLocal(side.point.clone());
            hit = {
              distance: side.distance,
              uv: { x: point.x / e.d.w + 0.5, y: 0.5 + point.y / e.d.h },
            };
          }
        }
        if (hit && hit.distance < dist) {
          dist = hit.distance;
          pick = {
            d: e.d,
            x: (hit.uv.x - 0.5) * e.d.w,
            y: (0.5 - hit.uv.y) * e.d.h,
          };
        }
      }
      return pick;
    },
    plane(x, y, z) {
      setRay(x, y);
      let a = ray.ray.intersectPlane(
        new T.Plane(new T.Vector3(0, 0, 1), -z),
        new T.Vector3(),
      );
      return a ? [a.x, -a.y] : null;
    },
    project(d, p) {
      let e = objects.get(d.id),
        v = new T.Vector3(p.x, -p.y, e.depth / 2 + 0.5)
          .applyMatrix4(e.g.matrixWorld)
          .project(camera);
      return [
        ((v.x + 1) * canvas.clientWidth) / 2,
        ((1 - v.y) * canvas.clientHeight) / 2,
      ];
    },
    render(sel, points, lit, zones) {
      for (let e of objects.values()) {
        e.edge.visible = sel.has(e.d.id);
        e.ctx.clearRect(-e.d.w, -e.d.h, e.d.w * 2, e.d.h * 2);
        body(e.ctx, e.d, points.get(e.d.id), lit, zones);
        e.tex.needsUpdate = true;
      }
      renderer.render(scene, camera);
    },
  };
}
