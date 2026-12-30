const { chromium } = require("playwright"),
  assert = require("node:assert/strict"),
  { pathToFileURL } = require("node:url");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROME || undefined,
    args: [
      "--enable-unsafe-swiftshader",
      "--use-angle=swiftshader",
      "--disable-accelerated-2d-canvas",
    ],
  });
  try {
    const p = await browser.newPage({ viewport: { width: 1440, height: 900 } }),
      errors = [];
    p.on("pageerror", (e) => {
      errors.push(e.message);
      console.log(e.message);
    });
    p.setDefaultTimeout(15000);
    const btn = (a) =>
      p
        .locator('[data-a="' + a + '"]')
        .first()
        .click();
    const field = (k) => p.locator('[data-k="' + k + '"]');
    const set = async (k, v) => {
      await field(k).fill(String(v));
      await field(k).press("Tab");
    };
    const state = async () => p.evaluate(() => JSON.parse(localStorage.xxii));
    const shot = async (name) => {
      await p.waitForTimeout(400);
      if (process.env.SHOTS)
        await p.screenshot({ path: "/tmp/" + name + ".png" });
    };
    await p.goto(pathToFileURL(__dirname + "/index.html").href);

    await btn("page:2");
    const preview = p.locator("#flat"),
      three = p.locator("#three");
    const capture = async (canvas) => {
      await p.waitForTimeout(350);
      return canvas.screenshot();
    };
    assert.ok(await preview.isVisible());
    const poses = async () =>
      (await state()).devices.map(({ x, y, z, rx, ry, rz }) => [
        x,
        y,
        z,
        rx,
        ry,
        rz,
      ]);
    const initial = await poses();
    const drag = async (x, y, u, v, button = "left") => {
      await p.mouse.move(x, y);
      await p.mouse.down({ button });
      await p.mouse.move(u, v, { steps: 4 });
      await p.mouse.up({ button });
    };
    await shot("Effects-2D");
    const a = await capture(preview),
      b = await capture(preview);
    assert.ok(!a.equals(b), "2D preview should animate");
    await drag(791, 237, 862, 300);
    await btn("page:8");
    await btn("target");
    const layer = async () => (await state()).profiles[0].layers[0];
    assert.equal((await layer()).target.length, 22);
    await btn("tool:LED");
    await drag(735, 173, 864, 283);
    assert.ok(
      (await p.locator("aside section").first().innerText()).includes(
        "22 LEDs selected",
      ),
    );
    await btn("new");
    assert.equal((await state()).profiles[0].layers[1].target.length, 22);
    await btn("undo");
    await btn("global");
    await btn("clear");
    await btn("tool:Device");
    await btn("3d");
    assert.ok(await three.isVisible());
    await shot("Effects-3D");
    assert.ok(
      !(await capture(three)).equals(await capture(three)),
      "3D LEDs should animate",
    );
    await btn("page:2");
    await field("l.mode").selectOption("0");
    await p.waitForTimeout(700);
    await drag(766, 267, 830, 309);
    await p.keyboard.press("w");
    await p.keyboard.press("e");
    await p.keyboard.press("r");
    assert.equal(
      await p
        .locator(
          '[data-a^="axis:"], [data-a^="tab:"], [data-a="rotate"], [data-k="d.x"]',
        )
        .count(),
      0,
    );
    assert.deepEqual(await poses(), initial);
    const front = await capture(three);
    await drag(675, 424, 765, 390, "right");
    const orbit = await capture(three);
    assert.ok(!orbit.equals(front), "right drag orbits");
    await field("l.brightness").fill("30");
    await field("l.brightness").press("Tab");
    assert.ok(!(await capture(three)).equals(orbit), "LED changes are visible");
    await btn("undo");
    assert.ok(
      (await capture(three)).equals(orbit),
      "editing should retain the camera angle",
    );
    await btn("2d");
    await btn("page:1");
    await btn("3d");
    assert.ok(await p.locator('[data-a="axis:translate"]').isVisible());
    await btn("page:2");
    await p.setViewportSize({ width: 780, height: 520 });
    await p.waitForTimeout(250);
    assert.ok(await three.isVisible());
    assert.ok(
      await p.evaluate(
        () =>
          document.querySelector("aside").scrollWidth <=
          document.querySelector("aside").clientWidth + 1,
      ),
    );
    assert.deepEqual(errors, []);
    console.log(
      "2D/3D animation, LED selection, fixed layout, orbit, camera persistence, effect adjustment and narrow view passed",
    );
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
