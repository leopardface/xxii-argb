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
    await btn("page:1");
    await p.mouse.click(791, 237);
    await btn("3d");
    await btn("axis:translate");
    const drag = async (x, y, u, v) => {
      await p.mouse.move(x, y);
      await p.mouse.down();
      await p.mouse.move(u, v, { steps: 3 });
      await p.mouse.up();
      await p.waitForTimeout(180);
    };
    const get = async () => {
      const { x, y, z, rx, ry, rz } = (await state()).devices[0];
      return [x, y, z, rx, ry, rz];
    };
    const initial = await get();
    await shot("xyz");
    for (const [axis, coords] of [
      [0, [835, 301, 885, 301]],
      [1, [766, 217, 766, 182]],
      [2, [740, 306, 713, 315]],
    ]) {
      await drag(...coords);
      const after = await get();
      console.log("Move", axis, after);
      assert.ok(Math.abs(initial[axis] - after[axis]) > 2);
      assert.ok(
        after.every((n, i) => i === axis || Math.abs(n - initial[i]) < 1e-4),
      );
      await btn("undo");
      assert.deepEqual(await get(), initial);
    }

    await btn("axis:rotate");
    await shot("rot");
    for (const [axis, coords] of [
      [3, [742, 276, 742, 317]],
      [4, [795, 305, 762, 305]],
      [5, [824, 256, 836, 293]],
    ]) {
      await drag(...coords);
      const after = await get();
      console.log("Rotate", axis, after);
      assert.ok(Math.abs(initial[axis] - after[axis]) > 2);
      assert.ok(
        after.every((n, i) => i === axis || Math.abs(n - initial[i]) < 1e-4),
      );
      await btn("undo");
      assert.deepEqual(await get(), initial);
    }

    await btn("page:2");
    await btn("centre");
    await btn("originAt:selection");
    await shot("origin");
    const current = async () => (await state()).profiles[0].layers[0];
    assert.deepEqual((await current()).centre, [216, -148, 0]);
    await drag(740, 306, 713, 315);
    assert.ok(Math.abs((await current()).centre[2]) > 2);
    assert.deepEqual(await get(), initial);
    await btn("originAt:case");
    assert.deepEqual((await current()).centre, [0, 0, 0]);
    await set("centre.2", 66);
    await field("l.radial").check();
    await btn("2d");
    await p.mouse.click(658, 436);
    await set("centre.0", 11);
    await set("centre.1", -23);
    assert.deepEqual((await current()).centre, [11, -23, 66]);
    assert.equal((await current()).radial, true);
    await btn("centre");
    await btn("page:1");
    for (const [i, k] of ["x", "y", "z", "rx", "ry", "rz"].entries())
      await set("d." + k, 10 * i + 1);
    assert.deepEqual(await get(), [1, 11, 21, 31, 41, 51]);
    await p.reload();
    await p.waitForSelector("#flat");
    assert.deepEqual(await get(), [1, 11, 21, 31, 41, 51]);
    assert.deepEqual((await current()).centre, [11, -23, 66]);
    console.log("Placement, depth, precise transforms and saved state passed");

    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
