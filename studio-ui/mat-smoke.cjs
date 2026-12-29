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
                  models: ["Razer Firefly V2"],
                }),
              5,
            );
        },
      };
    });
    await p.goto(pathToFileURL(__dirname + "/index.html").href);
    await p.waitForFunction(() => window.sent.save);
    const saved = () => p.evaluate(() => window.sent.save);
    const old = await saved();
    assert.equal(old.devices.pop().name, "Razer Firefly V2");
    delete old.matAdded;
    old.settings.usb = true;
    old.settings.usbOnly = true;
    old.settings.vendors[0] = true;
    old.profiles.push({ ...old.profiles[0], name: "Custom 4" });
    await p.evaluate(
      (project) =>
        window.receive({
          init: true,
          project,
          models: ["Razer Firefly"],
          offline: false,
        }),
      old,
    );
    await p.waitForFunction(
      () => window.sent.save.devices.at(-1).name === "Razer Firefly",
    );
    assert.deepEqual((await saved()).devices.slice(0, -1), old.devices);
    await a("page:3");
    await a("enableMat");
    assert.equal(await p.evaluate(() => window.sent.config.usbOnly), false);
    const o = {
      vendor: 0,
      index: 2,
      key: "0-2-4d6f757365206d6174-15",
      name: "Mouse mat",
      n: 15,
    };
    const hw = () =>
      p.evaluate(
        (o) => window.receive({ hardware: { outputs: [o], status: [] } }),
        o,
      );
    await hw();
    await hw();
    await p.waitForFunction(
      (key) => window.sent.frame?.[key]?.filter(Boolean).length === 15,
      o.key,
    );
    await p.waitForFunction(
      (key) => window.sent.save.devices.at(-1).out === key,
      o.key,
    );
    assert.equal((await saved()).devices.length, 15);
    await a("probe:0");
    await p.waitForFunction(
      (key) => window.sent.frame[key].every((c) => c === 0x605030),
      o.key,
    );
    await a("showMat");
    assert.equal(
      await p.locator('[data-k="d.name"]').inputValue(),
      "Razer Firefly",
    );
    const mat = (await saved()).devices.at(-1);
    await a("visibility:" + mat.id);
    await a("page:3");
    assert.equal(await p.locator('[data-a="showMat"]').innerText(), "Show mat");
    await a("showMat");
    await p.waitForFunction(
      () => window.sent.save.devices.at(-1).hidden === false,
    );
    await a("page:5");
    await a("cycleprofile");
    const state = () => p.evaluate(() => window.sent.status);
    assert.equal((await state()).slot, 1);
    assert.equal((await state()).profileCount, 4);
    for (const i of [2, 3, 0]) {
      await p.evaluate(() => window.receive({ commands: ["cycleprofile"] }));
      assert.equal((await state()).name, old.profiles[i].name);
      await p.waitForFunction((i) => window.sent.save.slot === i, i);
    }
    await p.evaluate(() =>
      window.receive({ commands: ["off", "cycleprofile", "cycleprofile"] }),
    );
    assert.equal((await state()).slot, 2);
    assert.equal((await state()).on, false);
    assert.deepEqual(errors, []);
    console.log(
      "PASS Firefly, V2, saved layout, USB + Chroma, 15-zone test, hidden mat, 4-profile cycle, wrap, power preservation",
    );
  } finally {
    await br.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
