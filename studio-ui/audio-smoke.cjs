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
                  models: ["Chroma ARGB Controller"],
                }),
              5,
            );
        },
      };
    });
    await p.goto(pathToFileURL(__dirname + "/index.html").href);
    await a("page:3");
    await a("connectPC");
    await p.check('input[name="peripherals"]');
    await ok();
    const config = await p.evaluate(() => window.sent.config);
    assert.equal(config.usb, true);
    assert.equal(config.usbOnly, false);
    assert.deepEqual(config.vendors, [true, true, false]);
    assert.ok(config.live);
    const k = "usb-0f1f-0-54",
      keyboard = "0-0-key";
    const hw = {
      outputs: [
        { key: k, n: 54, name: "Port 1", vendor: 0, index: 0 },
        { key: keyboard, n: 192, name: "Keyboard", vendor: 0, index: 0 },
      ],
      counts: [54, 0, 0, 0, 0, 0],
      status: [],
    };
    const field = (k) => p.locator('[data-k="' + k + '"]');
    await p.evaluate((hw) => window.receive({ hardware: hw }), hw);
    await a("page:3");
    await a("map:0");
    await p.fill("#fanQty", "6");
    assert.equal(await p.inputValue("#fanSize"), "9");
    await p.click("#makeFans");
    assert.ok(await p.isEnabled("#applyMapping"));
    await p.locator("[data-test='4']").click();
    await p.waitForFunction(
      (k) =>
        window.sent.frame[k].every(
          (v, i) => Boolean(v) === (i >= 36 && i < 45),
        ),
      k,
    );
    if (process.env.SHOTS) await p.screenshot({ path: "/tmp/map.png" });
    await p.locator("[data-field=n]").first().fill("10");
    assert.ok(await p.isDisabled("#applyMapping"));
    await p.locator("[data-field=n]").first().fill("9");
    await p.click("#applyMapping");
    await p.waitForFunction(
      (k) => window.sent.save?.devices.filter((d) => d.out === k).length === 6,
      k,
    );
    const fans = await p.evaluate(
      (k) => window.sent.save.devices.filter((d) => d.out === k),
      k,
    );
    assert.deepEqual(
      fans.map((d) => d.start),
      [0, 9, 18, 27, 36, 45],
    );
    assert.ok(fans.every((d) => d.n === 9 && d.kind === "fan"));
    await a("page:3");
    await a("map:0");
    await p.locator("[data-field=kind]").last().selectOption("pump");
    await p.check("#manual");
    await p.locator("[data-field=start]").last().fill("45");
    assert.ok(await p.isDisabled("#applyMapping"));
    await p.uncheck("#manual");
    assert.ok(await p.isEnabled("#applyMapping"));
    await p.click("#applyMapping");
    await p.waitForFunction(
      (k) =>
        window.sent.save.devices.some(
          (d) => d.out === k && d.kind === "pump" && d.start === 45,
        ),
      k,
    );
    await a("page:2");
    await a("audioAll");
    await a("audioAll");
    assert.equal(await field("l.mode").inputValue(), "34");
    await p.waitForFunction(() => window.sent.config.audio === true);
    await field("l.backdrop").selectOption("2");
    await field("l.flashMode").selectOption("palette");
    await p.evaluate(() => {
      window.bands = Array(17).fill(0);
      window.stream = setInterval(
        () => window.receive({ metrics: { bands: window.bands } }),
        25,
      );
    });
    await field("l.floor").fill("0");
    await field("l.transparentBlack").uncheck(); // isolate the meter from the active layer below
    await field("l.gain").fill("175");
    await p.evaluate(() => (window.bands[0] = 0.25));
    await p.waitForFunction(
      ([k, key]) =>
        window.sent.frame[k]?.every(Boolean) &&
        window.sent.frame[key]?.every((x) => !x),
      [k, keyboard],
    );
    await p.evaluate(
      () =>
        (window.bands = Array.from({ length: 17 }, (_, i) =>
          i ? 0.008 + 0.008 * Math.sin(i * 1.2) : 0,
        )),
    );
    await p.waitForFunction(
      ([k, key]) =>
        window.sent.frame[k].every((x) => !x) &&
        window.sent.frame[key].some(Boolean),
      [k, keyboard],
    );
    if (process.env.SHOTS) {
      await field("l.mode").evaluate((el) =>
        el.scrollIntoView({ block: "start" }),
      );
      await p.screenshot({ path: "/tmp/audio.png" });
    }
    await p.locator('details[data-mixer="Device response"] summary').click();
    await field("audioRoute." + fans[0].id).selectOption("treble");
    await p.waitForFunction(
      (k) =>
        window.sent.frame[k].some(Boolean) &&
        window.sent.frame[k].slice(9).every((v) => !v),
      k,
    );
    await p.waitForFunction(
      () => window.sent.save.profiles[0].layers[1].gain === 175,
    );
    const project = await p.evaluate(() => window.sent.save);
    assert.equal(project.profiles[0].layers.length, 2);
    assert.equal(project.profiles[0].layers[1].backdrop, "2");
    await field("l.mode").selectOption("2");
    await p.waitForFunction(() => window.sent.config.audio === false);
    await p.evaluate((project) => {
      clearInterval(window.stream);
      window.receive({ init: true, offline: false, project });
    }, project);
    await a("layer:1");
    await p.waitForFunction(() => window.sent.config.audio === true);
    assert.equal(await field("l.gain").inputValue(), "175");
    assert.deepEqual(errors, []);
    console.log(
      "Passed 6×9, test isolation, Apply, overflow, playback routing, saved gain, backdrop and device override",
    );
  } finally {
    await br.close();
  }
})();
