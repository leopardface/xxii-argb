const { chromium } = require("playwright"),
  assert = require("node:assert/strict"),
  { pathToFileURL } = require("node:url");
(async () => {
  const br = await chromium.launch({
    executablePath: process.env.CHROME || undefined,
    args: ["--disable-accelerated-2d-canvas"],
  });
  try {
    const p = await br.newPage({ viewport: { width: 1240, height: 810 } }),
      errors = [];
    p.setDefaultTimeout(6500);
    p.on("pageerror", (e) => errors.push(e.message));
    const a = (k) =>
        p
          .locator('[data-a="' + k + '"]')
          .first()
          .click(),
      f = (k) => p.locator('[data-k="l.' + k + '"]'),
      state = () => p.evaluate(() => JSON.parse(localStorage.xxii));
    await p.goto(pathToFileURL(__dirname + "/index.html").href);
    await a("page:2");
    assert.equal(await f("mode").locator("option").count(), 78);
    await f("mode").selectOption("41");
    await f("stagger").check();
    await f("tailLength").fill("73");
    await p.locator('[data-p="preset"]').selectOption("custom");
    await a("reverse");
    assert.equal(await p.locator('[data-p="colour"]').count(), 1);
    await p.reload();
    await a("page:2");
    assert.equal(await f("mode").inputValue(), "41");
    assert.equal(await f("tailLength").inputValue(), "73");
    assert.equal(await f("stagger").isChecked(), true);
    assert.equal(await p.locator('[data-p="preset"]').inputValue(), "custom");
    assert.ok((await state()).profiles[0].layers[0].reverse);
    for (let i = 42; i <= 55; i++) await f("mode").selectOption(String(i));
    await f("mode").selectOption("34");
    await f("backdrop").selectOption("41");
    assert.ok(await f("stagger").count());
    assert.equal(await f("backdrop").locator('option[value="34"]').count(), 0);
    await a("page:4");
    const old = await state();
    await a("addShows");
    await a("addShows");
    const after = await state();
    assert.equal(after.profiles.length, old.profiles.length + 15);
    assert.deepEqual(after.profiles.slice(0, 3), old.profiles);
    assert.equal(after.slot, old.slot);
    await a("profile:3");
    await a("page:2");
    assert.equal(await f("mode").inputValue(), "41");
    if (process.env.SHOTS) {
      await f("mode").evaluate((el) => el.scrollIntoView({ block: "start" }));
      await p.screenshot({ path: "/tmp/show-UI.png" });
    }
    for (let i = 42; i <= 55; i++) {
      await p.evaluate(() => window.receive({ commands: ["cycleprofile"] }));
      assert.equal(await f("mode").inputValue(), String(i));
    }
    await p.evaluate(() => window.receive({ commands: ["effect:42"] }));
    assert.equal(await f("mode").inputValue(), "41");
    await p.evaluate(() => window.receive({ commands: ["effect:1"] }));
    assert.equal(await f("mode").inputValue(), "0");
    await p.reload();
    assert.equal((await state()).profiles.length, 18);
    await p.evaluate(
      (project) => window.receive({ init: true, offline: true, project }),
      old,
    );
    await a("page:4");
    await a("addNewShows");
    await a("addNewShows");
    const pack = await state();
    assert.deepEqual(
      pack.profiles.slice(3).map((p) => p.layers[0].mode),
      [48, 49, 50, 51, 52, 53, 54, 55],
    );
    assert.deepEqual(pack.profiles.slice(0, 3), old.profiles);
    await a("profile:3");
    await a("page:2");
    for (let i = 48; i <= 55; i++) {
      await p.evaluate(
        (i) => window.receive({ commands: ["effect:" + (i + 1)] }),
        i,
      );
      assert.equal(await f("mode").inputValue(), String(i));
      await p.locator('[data-p="preset"]').selectOption("reef");
    }
    await p.reload();
    await a("page:2");
    assert.equal(await f("mode").inputValue(), "55");
    assert.equal(await p.locator('[data-p="preset"]').inputValue(), "reef");
    assert.deepEqual(errors, []);
    console.log(
      "PASS Showcase controls, persistence, audio backgrounds, optional profiles, Stream Deck cycling and effect selection.",
    );
  } finally {
    await br.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
