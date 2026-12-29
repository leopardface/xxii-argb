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

    const field = (key) => p.locator('[data-k="l.' + key + '"]');
    await field("mode").selectOption("0");
    await a("new");
    await field("brightness").fill("0");
    const check = field("transparentBlack");
    assert.ok(await check.isChecked());
    const expectFrame = lit => p.waitForFunction(lit => {
      const pixels = Object.values(window.sent.frame).flat();
      return pixels.length === 69 && pixels.every(c => Boolean(c) === lit);
    }, lit);
    await expectFrame(true);
    await check.uncheck();
    await expectFrame(false);
    await check.check();
    await expectFrame(true);
    await p.waitForFunction(() => window.sent.save?.profiles[0].layers[1]?.transparentBlack === true);
    assert.deepEqual(errors, []);
    console.log("69 LED overlay and blackout passed");
  } finally {
    await br.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
