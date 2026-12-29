const fs = require("node:fs"),
  path = require("node:path"),
  WS = require("ws");
const args = process.argv.slice(2),
  arg = (k) => args[args.indexOf(k) + 1],
  root = path.join(process.env.LOCALAPPDATA, "XXII-ARGB");
const socket = new WS("ws://127.0.0.1:" + arg("-port"));
const keys = new Map();
let seq = 0;
const send = (o) => {
  if (socket.readyState === 1) socket.send(JSON.stringify(o));
};
socket.on("open", () =>
  send({ event: arg("-registerEvent"), uuid: arg("-pluginUUID") }),
);
socket.on("close", () => process.exit());
socket.on("error", () => process.exit(1));
const indexed = ["profile", "device", "group", "layer", "effect"];
const http = require("node:http");
let cachedState, polling = false;
function request(method, route, body, done) {
  const req = http.request({hostname:"127.0.0.1",port:18766,path:route,method,
    headers:{"X-XXII-Deck":"1","Content-Length":Buffer.byteLength(body || "")}}, res => {
    let data=""; res.on("data", chunk => data += chunk);
    res.on("end", () => done(res.statusCode === 200, data));
    res.on("error", () => done(false));
  });
  req.setTimeout(700, () => req.destroy());
  req.on("error", () => done(false));
  req.end(body || "");
}
function state() { return cachedState; }
function poll() {
  if (polling) return;
  polling=true;
  request("GET", "/state", "", (ok,data) => {
    polling=false;
    try { cachedState=ok ? JSON.parse(data) : undefined; } catch { cachedState=undefined; }
    refresh();
  });
}
function powerStatus(name, s) {
  const match = /^(all|backlight)?(toggle|on|off)$/.exec(name);
  if (!match) return null;
  const state =
    match[1] === "backlight"
      ? s.backlightPower
      : match[1] === "all"
        ? s.allPower
        : s.on
          ? "ON"
          : "OFF";
  if (!state || (name !== "alltoggle" && match[1] && !s.backlightPower))
    return "UPDATE";
  if (state === "SETUP" || match[2] === "toggle") return state;
  return "Now " + state;
}
function refresh() {
  const s = state();
  for (const [context, k] of keys) {
    const name = k.key,
      i = k.index;
    let text = "OFFLINE";
    if (s) {
      const target = s[name + "s"]?.[i - 1];
      text =
        powerStatus(name, s) ??
        (name === "cycleprofile"
          ? s.profileCount
            ? s.slot +
              1 +
              " · " +
              Array.from(s.name || "")
                .slice(0, 7)
                .join("")
            : "UPDATE"
          : name === "gamefps"
            ? s.gameFps == null
              ? "ENABLE"
              : s.gameFps
                ? String(s.gameFps)
                : "—"
            : name.startsWith("profile")
              ? s.slot + 1 === (name === "profile" ? i : +name.slice(-1))
                ? "ACTIVE"
                : name === "profile"
                  ? "P" + i
                  : ""
              : name.includes("br")
                ? s.brightness + "%"
                : name.includes("speed")
                  ? s.speed + "%"
                  : ["next", "previous", "effect"].includes(name)
                    ? s.effect.slice(0, 10)
                    : target
                      ? target[0].slice(0, 9) +
                        "\n" +
                        (target[1] ? "ON" : "OFF")
                      : indexed.includes(name)
                        ? "#" + i
                        : "");
    }
    if (text !== k.last) {
      send({ event: "setTitle", context, payload: { title: text, target: 0 } });
      k.last = text;
    }
  }
}
socket.on("message", (raw) => {
  const m = JSON.parse(String(raw)),
    context = m.context,
    key = m.action?.split(".").pop();
  if (["willAppear", "didReceiveSettings"].includes(m.event)) {
    keys.set(context, {
      key,
      index: Math.max(1, Math.min(999, Number(m.payload.settings?.index) || 1)),
    });
    refresh();
  }
  if (m.event === "willDisappear") keys.delete(context);
  if (m.event !== "keyDown" || !keys.has(context)) return;
  if (key === "gamefps") return refresh();
  const k = keys.get(context);
  try {
    const current = state();
    if (
      !current ||
      !key ||
      key !== k.key ||
      (key === "cycleprofile" && !current.profileCount) ||
      ["UPDATE", "SETUP"].includes(powerStatus(key, current))
    )
      throw Error();
    request("POST", "/command", key + (indexed.includes(key) ? ":" + k.index : ""), ok => {
      send({event:ok ? "showOk" : "showAlert", context});
      if(ok) poll();
    });
  } catch {
    send({ event: "showAlert", context });
  }
});
setInterval(poll, 600);
poll();
