const { chromium } = require("playwright"),
  assert = require("node:assert/strict"),
  { pathToFileURL } = require("node:url");
(async () => {
  const br = await chromium.launch({
    executablePath: process.env.CHROME || undefined,
    args: ["--disable-accelerated-2d-canvas"],
  });
  try {
    const p = await br.newPage({ viewport: { width: 1120, height: 720 } }),
      errors = [];
    p.setDefaultTimeout(10000);
    p.on("pageerror", (e) => {
      errors.push(e.message);
      console.error(e);
    });
    const a = (k) =>
        p
          .locator('[data-a="' + k + '"]')
          .first()
          .click(),
      ok = () => p.locator("dialog[open] .primary").click();
    await p.addInitScript(() => {
      window.sent = {};
      window.lampCommands = [];
      window.roomFixture = {
        selected: 0,
        items: ["Desk strip", "Floor lamp"].map((name, i) => ({
          name,
          ip: "192.168.1." + (50 + i),
          id: "example-" + i,
          version: 3.4,
          hasKey: true,
          ready: true,
          color: "#50D8BE",
          brightness: 75,
          power: i === 0,
          effect: "Rainbow",
          speed: 45,
          shortcuts: [],
          presets: ["Red", "Teal", "Purple", "Warm"].map((name, i) => ({
            name,
            color: ["#ff3050", "#41efc7", "#9060ff", "#ffbd75"][i],
          })),
        })),
      };
      window.ipc = {
        postMessage(raw) {
          let { cmd, data } = JSON.parse(raw);
          window.sent[cmd] = data;
          if (cmd === "room") window.lampCommands.push(data);
          if (cmd === "ready")
            setTimeout(
              () =>
                window.receive({
                  init: true,
                  offline: false,
                  room: window.roomFixture,
                  models: ["Chroma ARGB Controller"],
                }),
              5,
            );
        },
      };
    });
    await p.goto(pathToFileURL(__dirname + "/index.html").href);

    const key = async () =>
      p.evaluate(() => window.receive({ commands: ["alltoggle"] }));
    const data = async () => p.evaluate(() => window.sent);
    const shot = async (n) => {
      if (process.env.SHOTS)
        await p.screenshot({ path: "/tmp/room-" + n + ".png" });
    };
    await p.waitForSelector("nav button");
    assert.equal((await data()).config.live, true);
    assert.equal(
      await p
        .locator(
          '[data-a^="tab:"], [data-a="live"],[data-a="centre"],[data-k="l.mode"]',
        )
        .count(),
      0,
    );
    for (const width of [1400, 810]) {
      await p.setViewportSize({ width, height: 720 });
      const brand = await p.locator(".brand .mark").evaluate(async (el) => {
        const logo = new Image();
        logo.src = getComputedStyle(el).backgroundImage.slice(5, -2);
        await logo.decode();
        const nav = el.closest("nav");
        return [logo.naturalWidth, nav.scrollWidth === nav.clientWidth];
      });
      assert.deepEqual(brand, [144, true]);
    }
    await p.setViewportSize({ width: 1120, height: 720 });
    await shot("layout");
    await a("page:2");
    assert.ok(await p.locator("#work").isVisible());
    assert.ok(await p.locator("#flat").isVisible());
    assert.equal(
      await p
        .locator(
          '[data-a^="axis:"], [data-a^="tab:"], [data-a="add"],[data-k="d.x"]',
        )
        .count(),
      0,
    );
    assert.ok(await p.locator('[data-k="l.mode"]').isVisible());
    await shot("effects");
    await a("page:8");
    await p.locator("#fxTarget").selectOption("d0");
    await p.waitForFunction(
      () => window.sent.save?.profiles[0].layers[0].target?.length,
    );
    await a("page:6");
    const setting = (k) => p.locator('[data-k="s.' + k + '"]');
    assert.equal(await setting("minTray").isChecked(), true);
    assert.equal(await setting("closeTray").isChecked(), true);
    await setting("closeTray").uncheck();
    assert.equal((await data()).config.closeTray, false);
    assert.equal((await data()).config.minTray, true);
    await setting("closeTray").check();
    await a("pref:2");
    await setting("gaming").check();
    assert.equal((await data()).config.fps, 20);
    assert.equal((await data()).config.showFps, true);
    await p.evaluate(() => window.receive({ gameFps: 144 }));
    assert.ok((await p.locator("footer").innerText()).includes("144 game FPS"));
    await shot("gaming");
    await setting("gaming").uncheck();
    assert.equal((await data()).config.fps, 20);
    await a("pref:1");
    await setting("live").uncheck();
    assert.equal((await data()).config.live, false);
    await setting("live").check();
    assert.equal((await data()).config.live, true);
    await a("page:3");
    await p.locator('[data-k="vendor.1"]').check();
    await a("page:7");
    assert.equal(await p.locator("header h1").textContent(), "PC Backlight");
    await shot("genio");
    assert.equal((await data()).status.allPower, "MIXED");
    await key();
    assert.deepEqual((await data()).room, { op: "all", on: false });
    assert.equal((await data()).status.on, false);
    await key();
    assert.deepEqual((await data()).room, { op: "all", on: true });
    assert.equal((await data()).status.allPower, "ON");
    await a("power");
    assert.equal((await data()).status.allPower, "MIXED");
    await a("alltoggle");
    assert.equal((await data()).status.allPower, "OFF");
    await a("page:5");
    await shot("deck");
    assert.equal(await p.locator(".powerRow button").count(), 9);
    const run = async (key, pc, backlight, combined, sendRoom) => {
      const count = await p.evaluate(() => window.lampCommands.length);
      await p.evaluate((cmd) => window.receive({ commands: [cmd] }), key);
      const v = await data();
      assert.deepEqual(
        [v.status.on, v.status.backlightPower, v.status.allPower],
        [pc, backlight, combined],
        key,
      );
      assert.equal(
        await p.evaluate(() => window.lampCommands.length),
        count + Number(sendRoom),
        key,
      );
      if (sendRoom)
        assert.deepEqual(v.room, { op: "all", on: backlight === "ON" });
    };
    await run("backlighttoggle", false, "ON", "MIXED", true);
    await run("backlighton", false, "ON", "MIXED", true);
    await run("on", true, "ON", "ON", false);
    await run("backlightoff", true, "OFF", "MIXED", true);
    await run("toggle", false, "OFF", "OFF", false);
    await run("allon", true, "ON", "ON", true);
    await run("off", false, "ON", "MIXED", false);
    await run("alltoggle", false, "OFF", "OFF", true);
    await run("alloff", false, "OFF", "OFF", true);
    await a("switch:backlighttoggle");
    assert.equal((await data()).status.on, false);
    assert.equal((await data()).status.backlightPower, "ON");
    await a("switch:toggle");
    assert.equal((await data()).status.allPower, "ON");
    await a("switch:alloff");
    await a("page:7");
    const lamp = (op) => p.locator('[data-room="' + op + '"]').click();
    await lamp("edit");
    await p.locator('input[name="key"]').fill("example-test-key");
    await lamp("scan");
    assert.equal((await data()).room.op, "scan");
    await p.evaluate(() => {
      window.receive({ room: roomFixture, roomReply: { scanning: true } });
      window.receive({
        room: {
          ...roomFixture,
          scan: { ip: "192.168.1.100", id: "example-0", message: "found" },
        },
      });
    });
    await ok();
    const v = await data();
    assert.equal(v.room.ip, "192.168.1.100");
    assert.equal(v.room.op, "save");
    assert.ok(!JSON.stringify([v.status, v.save]).includes("example-test-key"));
    await p.evaluate(() =>
      window.receive({ room: roomFixture, roomReply: { ok: "save" } }),
    );
    await lamp("timer:30");
    assert.equal((await data()).room.minutes, 30);
    await p.locator('[data-lamp="effect"]').selectOption("Pulse");
    assert.equal((await data()).room.effect, "Pulse");
    const sent = await data();
    await p.evaluate((project) => {
      project.settings.minTray = false;
      delete project.settings.closeTray;
      window.receive({
        init: true,
        project,
        offline: false,
        room: { items: [], selected: 0 },
      });
    }, sent.save);
    assert.equal((await data()).config.minTray, true);
    assert.equal((await data()).config.closeTray, true);
    assert.equal((await data()).status.backlightPower, "SETUP");
    await run(
      "backlighttoggle",
      (await data()).status.on,
      "SETUP",
      (await data()).status.allPower,
      false,
    );
    assert.deepEqual(errors, []);
    console.log(
      "PASS: Layout, Effects, output settings, FPS, tray migration, all 9 power keys, Genio discovery, key separation and effects",
    );
  } finally {
    await br.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
