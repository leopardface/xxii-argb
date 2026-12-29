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
    await ok();
    const config = await p.evaluate(() => window.sent.config);
    assert.equal(config.usb, true);
    assert.equal(config.usbOnly, true);
    assert.deepEqual(config.vendors, [true, true, false]);
    assert.ok(config.live);
    const usb = {
        name: "Port 4",
        vendor: 0,
        index: 0,
        key: "usb-0f1f-3-66",
        n: 66,
      },
      gpu = {
        name: "ROG Strix RTX 4070 Ti",
        vendor: 1,
        kind: 0x20000,
        index: 0,
        key: "gpu-1",
        n: 3,
      };
    const hw = (outputs) =>
      p.evaluate(
        (outputs) =>
          window.receive({
            hardware: { outputs, counts: [0, 0, 0, 66, 0, 0], status: [] },
          }),
        outputs,
      );
    await hw([usb, gpu]);
    await p.waitForFunction(
      () => window.sent.frame?.["gpu-1"]?.filter(Boolean).length === 3,
    );
    assert.equal(
      await p.evaluate(
        () => window.sent.frame["usb-0f1f-3-66"].filter(Boolean).length,
      ),
      66,
    );
    await a("page:2");
    const advanced = p.locator('aside [data-a="advanced"]');
    assert.equal(await advanced.getAttribute("aria-expanded"), "false");
    assert.equal(await p.locator("aside #fxTarget,aside .route").count(), 0);
    if (process.env.SHOTS) await p.screenshot({ path: "/tmp/simple13.png" });
    await a("advanced");
    assert.ok(await p.locator("#advancedEffects #fxTarget").isVisible());
    assert.equal(await p.locator("#advancedEffects .route").count(), 2);
    if (process.env.SHOTS) await p.screenshot({ path: "/tmp/advanced13.png" });
    await a("probe:0");
    await p.waitForFunction(() =>
      window.sent.frame["usb-0f1f-3-66"].every((c) => c === 0x605030),
    );
    assert.ok(
      await p.evaluate(() =>
        window.sent.frame["gpu-1"].every((c) => c !== 0x605030),
      ),
    );
    await a("effectFor:1");
    await p.waitForFunction(
      () => window.sent.save?.profiles[0].layers.length === 2,
    );
    assert.equal(
      await p.evaluate(
        () => window.sent.save.profiles[0].layers[1].target.length,
      ),
      3,
    );
    await a("effectFor:0");
    await p.waitForFunction(
      () => window.sent.save?.profiles[0].layers.length === 3,
    );
    assert.equal(
      await p.evaluate(
        () => window.sent.save.profiles[0].layers[2].target.length,
      ),
      66,
    );
    await hw([usb]);
    await p.waitForFunction(() => Object.keys(window.sent.frame).length === 1);
    await hw([gpu, usb]);
    await p.waitForFunction(() => window.sent.frame["gpu-1"]?.length === 3);
    await a("effectFor:1");
    assert.equal(
      await p.evaluate(() => window.sent.save.profiles[0].layers.length),
      3,
    );
    assert.equal(await advanced.getAttribute("aria-expanded"), "true");
    await a("advanced");
    assert.equal(await p.locator("aside #fxTarget,aside .route").count(), 0);
    await a("power");
    await p.waitForFunction(() =>
      Object.values(window.sent.frame)
        .flat()
        .every((c) => c === 0),
    );
    assert.deepEqual(errors, []);
    console.log(
      "Passed connection, 66 LED port 4, 3 zone GPU, test output isolation, layers, reconnect and power",
    );
  } finally {
    await br.close();
  }
})();
