// Layout Y grows down and Z comes towards the viewer. Three uses Y up.
import { Euler, Quaternion, Vector3 } from "three";
const rad = Math.PI / 180;
const quaternion = (d) =>
  new Quaternion().setFromEuler(
    new Euler(d.rx * rad, d.ry * rad, -d.rz * rad, "ZYX"),
  );
export function centroid(ds) {
  return ["x", "y", "z"].map(
    (key) => ds.reduce((sum, d) => sum + d[key], 0) / ds.length,
  );
}
export function pose(d) {
  const { x, y, z, rx, ry, rz } = d;
  return { x, y, z, rx, ry, rz };
}
// Apply one rigid transform to the saved starting poses, never incremental
// Euler angles. The same rotation moves each part and its individual axes.
export function rotateAround(ds, start, pivot, q) {
  const [x, y, z] = pivot;
  ds.forEach((d, i) => {
    const s = start[i];
    const v = new Vector3(s.x - x, y - s.y, s.z - z).applyQuaternion(q);
    const a = new Euler().setFromQuaternion(
      quaternion(s).premultiply(q),
      "ZYX",
    );
    Object.assign(d, {
      x: x + v.x,
      y: y - v.y,
      z: z + v.z,
      rx: a.x / rad,
      ry: a.y / rad,
      rz: -a.z / rad,
    });
  });
}
export function editPose(ds, key, value) {
  const ref = ds[0];
  if (key.length === 1) {
    const shift = value - ref[key];
    for (const d of ds) d[key] += shift;
  } else {
    const target = { ...pose(ref), [key]: value % 360 };
    if (ds.length > 1) {
      const q = quaternion(target).multiply(quaternion(ref).invert());
      rotateAround(ds, ds.map(pose), centroid(ds), q);
    }
    Object.assign(ref, { rx: target.rx, ry: target.ry, rz: target.rz });
  }
}
