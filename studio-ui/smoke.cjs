const { chromium } = require("playwright"),
  assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
(async () => {
  const br = await chromium.launch({
    executablePath: process.env.CHROME || undefined,
    args: [
      "--disable-accelerated-2d-canvas",
      "--enable-unsafe-swiftshader",
      "--use-angle=swiftshader",
    ],
  });
  try {
    const p = await br.newPage({ viewport: { width: 1440, height: 900 } }),
      errors = [];
    p.setDefaultTimeout(20000);
    p.on("pageerror", (e) => {
      errors.push(e.message);
      console.error(e);
    });
    const url = pathToFileURL(__dirname + "/index.html").href;
    const a = (k) =>
        p
          .locator('[data-a="' + k + '"]')
          .first()
          .evaluate((e) => e.click()),
      field = (k) => p.locator('[data-k="' + k + '"]'),
      state = async () => {
        await p.waitForTimeout(450);
        return p.evaluate(() => JSON.parse(localStorage.xxii));
      },
      ok = () => p.locator("dialog[open] .primary").click();
    await p.goto(url);
    let original = await state();
    assert.equal(original.devices.length, 15);
    for (const i of [0, 2, 3, 4, 5, 6, 1]) await a("page:" + i);
    console.log("Navigation OK");
    await p.mouse.click(791, 237);
    await p.keyboard.down("Control");
    await p.mouse.click(791, 335);
    await p.keyboard.up("Control");
    await p.keyboard.press("Control+g");
    await ok();
    await p.keyboard.press("Shift+ArrowRight");
    let s = await state();
    assert.equal(Object.keys(s.groups).length, 1);
    assert.deepEqual(
      s.devices.slice(0, 3).map((d) => d.x),
      [226, 226, 216],
    );
    await a("undo");
    assert.equal((await state()).devices[0].x, 216);
    await a("redo");
    await a("ungroup");
    assert.equal(Object.keys((await state()).groups).length, 0);
    console.log("Group, movement, undo and redo OK");
    await a("tool:LED");
    await p.mouse.move(735, 173);
    await p.mouse.down();
    await p.mouse.move(864, 283, { steps: 4 });
    await p.mouse.up();
    await a("zoneSave");
    await ok();
    await p.keyboard.press("ArrowRight");
    await a("clear");
    await a("zone:0");
    await a("page:2");
    await a("new");
    s = await state();
    assert.equal(s.profiles[0].layers[1].target.length, 22);
    assert.equal(Object.keys(s.devices[0].offsets).length, 22);
    await field("l.mode").selectOption("31");
    await a("power");
    assert.equal((await state()).on, false);
    await a("power");
    await p.reload();
    s = await state();
    assert.equal(s.profiles[0].layers[1].mode, 31);
    await a("page:4");
    await a("addProfile");
    await ok();
    await a("profile:3");
    assert.equal((await state()).slot, 3);
    await a("page:6");
    let promise = p.waitForEvent("download");
    await a("export");
    let dl = await promise;
    await a("pref:3");
    await a("reset");
    await ok();
    await a("pref:0");
    await a("import");
    await p.locator("#import").setInputFiles(await dl.path());
    await ok();
    assert.equal((await state()).zones[0].keys.length, 22);
    console.log(
      "LED groups, layer targets, power, profiles and backup/restore OK",
    );
    await a("page:1");
    await a("3d");
    await p.waitForTimeout(350);
    assert.ok(await p.locator("#three").isVisible());
    await a("2d");
    await p.setViewportSize({ width: 780, height: 520 });
    await p.waitForTimeout(250);
    assert.ok(
      await p.evaluate(
        () =>
          document.body.scrollWidth <= 780 &&
          document.querySelector("#surface").clientHeight > 270,
      ),
    );
    console.log("WebGL and small window OK");
    await p.addInitScript(() => {
      window.sent = {};
      window.ipc = {
        postMessage(raw) {
          let { cmd, data } = JSON.parse(raw);
          window.sent[cmd] = data;
          if (cmd === "ready")
            setTimeout(
              () =>
                window.receive({
                  init: true,
                  offline: false,
                  models: ["Huntsman V2 Analog", "Basilisk V3 Pro Wireless"],
                }),
              5,
            );
        },
      };
    });
    await p.setViewportSize({ width: 1200, height: 760 });
    await p.reload();
    await a("page:3");
    await field("vendor.0").check();
    await field("s.usb").check();
    assert.equal(await p.evaluate(() => window.sent.config.live), true);
    await p.evaluate(() =>
      window.receive({
        hardware: {
          outputs: [
            { name: "Keyboard", vendor: 0, index: 0, key: "0-0-test", n: 192 },
            { name: "Mouse", vendor: 0, index: 1, key: "0-1-test", n: 63 },
            {
              name: "Port 1",
              vendor: 0,
              index: 5,
              key: "usb-0f1f-0-66",
              n: 66,
            },
          ],
          counts: [66, 0, 0, 0, 0, 0],
          status: [],
        },
      }),
    );
    await a("map:2");
    await ok();
    await p.waitForTimeout(300);
    let f = await p.evaluate(() => window.sent.frame);
    assert.deepEqual(
      Object.values(f)
        .map((arr) => arr.length)
        .sort((a, b) => a - b),
      [63, 66, 192],
    );
    assert.equal(f["usb-0f1f-0-66"].filter(Boolean).length, 66);
    assert.equal(f["0-1-test"].filter(Boolean).length, 13);
    await p.evaluate(() =>
      window.receive({ commands: ["profile2", "brdown", "off"] }),
    );
    await p.waitForTimeout(250);
    const sent = await p.evaluate(() => window.sent);
    assert.equal(sent.status.slot, 1);
    assert.equal(sent.status.brightness, 80);
    assert.equal(Object.values(sent.frame).flat().filter(Boolean).length, 0);
    assert.deepEqual(errors, []);
    console.log(
      "Mock desktop bridge, USB 66, keyboard, mouse and Stream Deck commands OK",
    );
  } finally {
    await br.close();
  }
})();
