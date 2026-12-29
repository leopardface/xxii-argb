const fs = require("fs"),
  folder = "./com.xxii.argb.sdPlugin/",
  m = require(folder + "manifest.json");
m.Version = "2.3.1.0";
m.UUID = "com.xxii.argb";
m.Software.MinimumVersion = "6.6";
const profiles = m.Actions.filter((a) => /\.profile[1-3]$/.test(a.UUID));
if (profiles.length !== 3) throw Error("Missing original profile actions");
m.Actions = [];
for (const [prefix, scope, label, accent] of [
  ["all", "All Lights", "ALL", "#63e7d5"],
  ["", "PC Lights", "PC", "#84baff"],
  ["backlight", "PC Backlight", "BACKLIGHT", "#eb91ff"],
]) {
  for (const [op, verb] of [
    ["toggle", "Toggle"],
    ["on", "On"],
    ["off", "Off"],
  ]) {
    const key = prefix + op,
      name = op === "toggle" ? "Toggle " + scope : scope + " " + verb;
    const icon = "power-" + key;
    const glyph =
      op === "toggle"
        ? '<path stroke="white" stroke-width="7" stroke-linecap="round" fill="none" d="M72 49v21 M56 55a24 24 0 1 0 32 0"/>'
        : '<text x="72" y="90" fill="white" font-size="43">' +
          verb.toUpperCase() +
          "</text>";
    const svg =
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 144 144" width="144" height="144"><rect width="144" height="144" rx="18" fill="#13141c"/><g text-anchor="middle" font-family="Arial" font-weight="bold"><text x="72" y="32" fill="' +
      accent +
      '" font-size="' +
      (prefix === "backlight" ? 19 : 25) +
      '">' +
      label +
      "</text>" +
      glyph +
      "</g></svg>";
    fs.writeFileSync(folder + icon + ".svg", svg);
    m.Actions.push({
      UUID: m.UUID + "." + key,
      Name: name,
      Tooltip: name,
      Icon: icon,
      Controllers: ["Keypad"],
      States: [{ Image: icon, TitleAlignment: "bottom", FontSize: 10 }],
    });
  }
}
m.Actions.push(...profiles);
for (let [key, name, legend] of [
  ["cycleprofile", "Cycle Profile", "P›"],
  ["gamefps", "Game FPS", "FPS"],
  ["brup", "Brightness up", "B+"],
  ["brdown", "Brightness down", "B−"],
  ["speedup", "Speed up", "S+"],
  ["speeddown", "Speed down", "S−"],
  ["next", "Next effect", "▶"],
  ["previous", "Previous effect", "◀"],
  ["profile", "Custom profile", "P"],
  ["effect", "Select effect", "FX"],
  ["group", "Toggle group", "G"],
  ["layer", "Toggle layer", "L"],
  ["device", "Toggle device", "D"],
]) {
  let action = {
    UUID: m.UUID + "." + key,
    Name: name,
    Tooltip: name,
    Icon: key,
    Controllers: ["Keypad"],
    States: [{ Image: key, TitleAlignment: "bottom", FontSize: 11 }],
  };
  if (["profile", "effect", "group", "layer", "device"].includes(key))
    action.PropertyInspectorPath = "inspector.html";
  fs.writeFileSync(
    folder + key + ".svg",
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 144 144" width="144" height="144"><rect fill="#15151c" width="144" height="144" rx="18"/><path stroke="#ff334d" stroke-width="7" d="M38 15h68"/><text x="72" y="73" text-anchor="middle" font-family="Arial" font-size="44" font-weight="bold" fill="white">' +
      legend +
      "</text></svg>",
  );
  m.Actions.push(action);
}
fs.writeFileSync(folder + "manifest.json", JSON.stringify(m, null, 2));
require("esbuild").buildSync({
  entryPoints: ["plugin-src.cjs"],
  bundle: true,
  platform: "node",
  target: "node20",
  external: ["bufferutil", "utf-8-validate"],
  outfile: folder + "plugin.js",
});
