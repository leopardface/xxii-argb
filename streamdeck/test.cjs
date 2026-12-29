const os = require("node:os"),
  path = require("node:path"),
  fs = require("node:fs"),
  assert = require("node:assert/strict");
const { test } = require("node:test"),
  { spawn } = require("node:child_process"),
  { WebSocketServer } = require("ws");
for (const [action, title, command] of [
  ["profile", "ACTIVE", "profile:4"],
  ["cycleprofile", "4 · Violet", "cycleprofile"],
  ["gamefps", "144", null],
  ["alltoggle", "MIXED", "alltoggle"],
  ["allon", "Now MIXED", "allon"],
  ["alloff", "Now MIXED", "alloff"],
  ["backlighttoggle", "OFF", "backlighttoggle"],
  ["backlighton", "Now OFF", "backlighton"],
  ["backlightoff", "Now OFF", "backlightoff"],
  ["toggle", "ON", "toggle"],
  ["on", "Now ON", "on"],
  ["off", "Now ON", "off"],
])
  test("plugin registration, status and " + action, async () => {
    const received=[];
    const api=require("node:http").createServer((req,res)=>{
      assert.equal(req.headers["x-xxii-deck"],"1");
      if(req.url==="/state")return res.end(JSON.stringify({slot:3,profileCount:4,name:"Violet",on:true,allPower:"MIXED",backlightPower:"OFF",gameFps:144}));
      let msg="";req.on("data",v=>msg+=v);req.on("end",()=>{received.push(msg);res.end()});
    });
    await new Promise(r=>api.listen(18766,"127.0.0.1",r));
    const server = new WebSocketServer({ host: "127.0.0.1", port: 0 });
    await new Promise((r) => server.once("listening", r));
    let child = spawn(
      process.execPath,
      [
        path.join(__dirname, "com.xxii.argb.sdPlugin/plugin.js"),
        "-port",
        String(server.address().port),
        "-pluginUUID",
        "xxii",
        "-registerEvent",
        "registerPlugin",
      ],
      { env: { ...process.env, LOCALAPPDATA: os.tmpdir() } },
    );
    let t;
    try {
      const response = await new Promise((resolve, reject) => {
        t = setTimeout(() => reject(Error("plugin timed out")), 5000);
        server.on("connection", (s) =>
          s.on("message", (raw) => {
            let m = JSON.parse(String(raw));
            if (m.event === "registerPlugin" && m.uuid === "xxii") {
              for (let event of ["willAppear"])
                s.send(
                  JSON.stringify({
                    event,
                    context: "key1",
                    action: "com.xxii.argb." + action,
                    payload: { settings: { index: 4 } },
                  }),
                );
            }
            if (m.event === "setTitle" && m.payload.title!=="OFFLINE"){
             s.send(JSON.stringify({event:"keyDown",context:"key1",action:"com.xxii.argb."+action}));
             resolve(m.payload.title);
            }
          }),
        );
      });
      assert.equal(response, title);
      await new Promise((r) => setTimeout(r, 130));
      assert.deepEqual(received,command===null?[]:[command]);
    } finally {
      clearTimeout(t);
      child.kill();
      server.close();
      api.close();api.closeAllConnections();
    }
  });
