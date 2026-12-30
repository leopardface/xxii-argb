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
    await field("mode").selectOption("47");
    assert.ok(await field("trueBlack").isChecked());
    await field("speed").fill("75");
    // Full hardware frames must reach zero together for both output sizes.
    const dark = () =>
      p.waitForFunction(() => {
        const frame = window.sent.frame;
        return (
          Object.values(frame).flat().length === 69 &&
          Object.values(frame)
            .flat()
            .every((c) => c === 0)
        );
      });
    const lit = () =>
      p.waitForFunction(
        () =>
          Object.values(window.sent.frame).flat().filter(Boolean).length > 42,
      );
    await lit();
    await dark();
    await lit();
    await dark();
    await field("trueBlack").uncheck();
    await p.waitForFunction(
      () => window.sent.save?.profiles[0].layers[0].trueBlack === false,
    );
    await p.waitForFunction(() =>
      Object.values(window.sent.frame).flat().every(Boolean),
    );
    await field("trueBlack").check();
    await a("page:8");
    await a("probe:0");
    await p.waitForFunction(() =>
      window.sent.frame["usb-0f1f-3-66"].every((c) => c === 0x605030),
    );
    await a("page:2");
    await field("mode").selectOption("1");
    await p.waitForFunction(() =>
      window.sent.frame["usb-0f1f-3-66"].every((c) => c !== 0x605030),
    );
    await dark();
    await field("mode").selectOption("0");
    await lit();
    await p.waitForFunction(
      () => window.sent.save?.profiles[0].layers[0].mode === 0,
    );
    // A conflict after a lit frame should clear that output and leave the GPU alone.
    await p.evaluate(() => {
      const project = structuredClone(window.sent.save);
      const d = project.devices.find((d) => d.out === "usb-0f1f-3-66");
      d.remap = { 1: 0 };
      window.receive({ init: true, project, offline: false });
    });
    await p.waitForFunction(
      () =>
        window.sent.frame["usb-0f1f-3-66"].every((c) => c === 0) &&
        window.sent.frame["gpu-1"].every(Boolean),
    );
    await a("power");
    await dark();
    assert.deepEqual(errors, []);
    console.log(
      "Passed two blackouts, glow opt-out, effect changes, USB and GPU frames, address conflict and master off.",
    );
  } finally {
    await br.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
