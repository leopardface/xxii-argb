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

    const choose = (i) => f("mode").selectOption(String(i));
    const paint = (k) => p.locator('[data-p="' + k + '"]');
    const active = async () => (await state()).profiles[0].layers[0];
    const saved = async (i) => (await active()).colourMaps?.[i];
    assert.equal(await f("mode").locator("optgroup").count(), 9);
    await choose(30);
    const rail = p.locator(".paintRail");
    await rail.scrollIntoViewIfNeeded();
    let bounds = await rail.boundingBox();
    await p.mouse.click(bounds.x + bounds.width * 0.5, bounds.y + 6);
    assert.equal((await saved(30)).stops.length, 3);
    await paint("hex").fill("#7Affc1");
    await paint("hex").press("Tab");
    assert.equal((await saved(30)).stops[1][1].toLowerCase(), "#7affc1");
    const mid = p.locator('[data-stop="1"]');
    const rect = await mid.boundingBox();
    await p.mouse.move(rect.x + 7, rect.y + 7);
    await p.mouse.down();
    await p.mouse.move(rect.x + 7 + bounds.width * 0.18, rect.y + 7, {
      steps: 8,
    });
    await p.mouse.up();
    assert.equal((await saved(30)).stops[1][0], 68);
    await a("undo");
    assert.equal((await saved(30)).stops[1][0], 50);
    await a("redo");
    assert.equal((await saved(30)).stops[1][0], 68);
    await paint("position").fill("56");
    await paint("position").press("Tab");
    await paint("blend").selectOption("smooth");
    await paint("flip").click();
    const map = await saved(30);
    assert.equal(map.stops[1][0], 44);
    await choose(47);
    await paint("preset").selectOption("lagoon");
    await paint("accent").fill("#d92048");
    await paint("accent").press("Tab");
    assert.equal((await saved(47)).accent, "#d92048");
    await choose(41);
    await paint("preset").selectOption("custom");
    await paint("blend").selectOption("linear");
    await paint("add").click();
    await paint("hex").fill("20B8FF");
    await paint("hex").press("Tab");
    const spin = await saved(41);
    assert.equal(spin.stops[1][1].toLowerCase(), "#20b8ff");
    await choose(30);
    assert.deepEqual(await saved(30), map);
    await p.reload();
    await a("page:2");
    assert.deepEqual(await saved(30), map);
    assert.deepEqual(await saved(41), spin);
    assert.equal((await saved(47)).accent, "#d92048");
    await paint("delete").click();
    assert.equal((await saved(30)).stops.length, 2);
    await paint("reset").click();
    assert.equal(await saved(30), undefined);
    await choose(34);
    await f("backdrop").selectOption("47");
    await f("flashMode").selectOption("rainbow");
    assert.equal(await p.locator(".paintBox").count(), 2);
    await p
      .locator('[data-paint="34"] [data-p="preset"]')
      .selectOption("ember");
    assert.equal((await saved(34)).source, "ember");
    assert.equal((await saved(47)).accent, "#d92048");
    await choose(47);
    await a("page:4");
    await a("profile:1");
    await a("page:2");
    await choose(47);
    assert.equal(await paint("preset").inputValue(), "auto");
    await a("page:4");
    await a("profile:0");
    await a("page:2");
    assert.equal(await paint("preset").inputValue(), "edited");
    for (const width of [810, 1440]) {
      await p.setViewportSize({ width, height: 730 });
      await f("mode").evaluate((el) => el.scrollIntoView({ block: "start" }));
      await p.waitForTimeout(180);
      if (process.env.SHOTS)
        await p.screenshot({ path: "/tmp/gradient-" + width + ".png" });
      assert.ok(
        await p
          .locator(".paintBox")
          .evaluate((el) => el.scrollWidth <= el.clientWidth),
      );
    }
    assert.deepEqual(errors, []);
    console.log(
      "PASS menu, colour stops, drag, undo, redo, hex, reverse, custom highlight, gradient persistence, audio maps, profile isolation and narrow UI.",
    );
  } finally {
    await br.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
