/** Uses the built page in a real browser, like a reader. Build it first. */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { pathToFileURL } from "node:url";
import type { Browser, BrowserContextOptions, Page } from "playwright-core";
import { PARTS, SHAPES } from "../src/shapes.ts";
import { openBrowser, rendererName, servePage, waitForPoints, watchProblems } from "./browser.ts";

let browser: Browser;
let site: Awaited<ReturnType<typeof servePage>>;
before(async () => {
  browser = await openBrowser();
  site = await servePage();
});
after(async () => {
  await browser.close();
  site.close();
});

/** Opens the page, and fails at the end if the console has a problem. */
async function withPage(
  hash: string,
  use: (page: Page) => Promise<void>,
  options: BrowserContextOptions = {},
): Promise<void> {
  const context = await browser.newContext({ viewport: { width: 1100, height: 760 }, ...options });
  try {
    const page = await context.newPage();
    const problems = watchProblems(page);
    page.on("request", (request) => {
      const isLocal = /^(data|blob):/.test(request.url()) || request.url().startsWith(site.url);
      if (!isLocal) problems.push(`asked another site: ${request.url()}`);
    });
    await page.goto(`${site.url}#${hash}`);
    await waitForPoints(page);
    await use(page);
    assert.deepEqual(problems, []);
  } finally {
    await context.close();
  }
}

/** Counts the orange and the blue pixels in each half of the picture. */
async function countColors(page: Page): Promise<{ left: number[]; right: number[] }> {
  const picture = await page.locator("#canvas").screenshot();
  return page.evaluate(async (data) => {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
    const context = new OffscreenCanvas(image.width, image.height).getContext("2d")!;
    context.drawImage(image, 0, 0);
    const pixels = context.getImageData(0, 0, image.width, image.height).data;
    const count = { left: [0, 0], right: [0, 0] };
    for (let i = 0; i < pixels.length; i += 4) {
      const half = (i / 4) % image.width < image.width / 2 ? count.left : count.right;
      const redder = pixels[i]! - pixels[i + 2]!;
      if (redder > 40) half[0]!++;
      if (redder < -40) half[1]!++;
    }
    return count;
  }, picture.toString("base64"));
}

test("the graphics card", async (t) => {
  await withPage("", async (page) => t.diagnostic(await rendererName(page)));
});

for (const shape of SHAPES) {
  test(`${shape.id}: interior, surface and every comparison`, async () => {
    for (const part of PARTS) {
      const base = `shape=${shape.id}&part=${part}`;
      await withPage(base, async (page) => {
        const { left, right } = await countColors(page);
        assert.ok(left[1]! > 200 && right[1]! > 200, `${base}: ${left} ${right}`);
        assert.equal(left[0]! + right[0]!, 0, "no wrong points without a comparison");
        assert.equal(await page.locator("#error").isVisible(), false);
        assert.match((await page.textContent("#lesson"))!, /lesson/);
      });
      for (const [method, { title, why }] of shape.wrong[part].entries()) {
        await withPage(`${base}&compare=1&slice=1&method=${method + 1}`, async (page) => {
          const { left, right } = await countColors(page);
          assert.ok(left[0]! > 200 && right[1]! > 200, `${base}: ${left} ${right}`);
          assert.equal(left[1]! + right[0]!, 0, "wrong is left, right is right");
          assert.match((await page.textContent("#wrong-title"))!, new RegExp(`Wrong: ${title}$`));
          assert.match((await page.textContent("#right-title"))!, /Right: /);
          assert.equal(await page.textContent("#why"), `Why it is wrong: ${why}`);
        });
      }
      if (shape.wrong[part].length === 0) {
        await withPage(`${base}&compare=1`, async (page) => {
          assert.equal(await page.locator("#nothing-wrong").isVisible(), true);
          assert.equal(await page.locator("#wrong-title").isVisible(), false);
        });
      }
    }
  });
}

test("a link shows the same picture again", async () => {
  let link = "";
  let picture: Buffer;
  await withPage("", async (page) => {
    await page.selectOption("#shape", "torus");
    await page.getByLabel("Inside").check();
    await page.getByLabel("Major radius").fill("2");
    await page.getByLabel("Minor radius").fill("0.5");
    await page.getByLabel("Compare with a wrong method").check();
    await page.getByLabel("Number of points", { exact: true }).fill("12345");
    await page.getByRole("button", { name: "New seed" }).click();
    await page.locator("#size").press("PageDown");
    await page.focus("#canvas");
    for (const key of ["ArrowLeft", "ArrowUp", "+", "Shift+ArrowRight"]) await page.keyboard.press(key);
    await page.waitForTimeout(700);
    await waitForPoints(page);
    link = await page.evaluate(() => location.hash.slice(1));
    // Without the line that shows the focus.
    await page.locator("#canvas").blur();
    picture = await page.locator("#canvas").screenshot();
  });
  for (const word of ["major=2", "minor=0.5", "points=12345", "compare=1", "slice=1", "camera=", "pointsize="]) {
    assert.ok(link.includes(word), `${word} in ${link}`);
  }
  await withPage(link, async (page) => {
    await page.waitForTimeout(200);
    const again = await page.locator("#canvas").screenshot();
    // The camera in the link is rounded, so a few pixels can move.
    const different = await page.evaluate(
      async ([a, b]) => {
        const read = async (data: string) => {
          const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
          const context = new OffscreenCanvas(image.width, image.height).getContext("2d")!;
          context.drawImage(image, 0, 0);
          return context.getImageData(0, 0, image.width, image.height).data;
        };
        const [one, two] = [await read(a!), await read(b!)];
        return one.reduce((n, v, i) => n + (Math.abs(v - two[i]!) > 60 ? 1 : 0), 0) / one.length;
      },
      [picture.toString("base64"), again.toString("base64")],
    );
    assert.ok(different < 0.005, `${different} of the picture is different`);
    // Another link in the same tab must work too.
    await page.evaluate(() => (location.hash = "shape=disk&part=interior"));
    await page.waitForFunction(() => document.querySelector("#facts")!.textContent!.startsWith("3,000"));
    assert.equal(await page.inputValue("#shape"), "disk");
  });
});

test("bad values show a message, and good ones bring the points back", async () => {
  await withPage("shape=torus&part=surface", async (page) => {
    const error = page.locator("#error");
    await page.getByLabel("Minor radius").fill("3");
    await error.filter({ hasText: "The minor radius of a torus must not be larger" }).waitFor();
    assert.equal((await countColors(page)).left[1], 0, "no old points");
    await page.getByLabel("Minor radius").fill("");
    await error.filter({ hasText: "Radius must be a finite number" }).waitFor();
    await page.getByLabel("Minor radius").fill("1");
    await error.waitFor({ state: "hidden" });
    await waitForPoints(page);
    assert.ok((await countColors(page)).left[1]! > 200);
    await page.getByLabel("Number of points", { exact: true }).fill("1.5");
    await error.filter({ hasText: "The number of points must be a whole number" }).waitFor();
    await page.getByLabel("Number of points", { exact: true }).fill("100");
    await page.getByLabel("Seed", { exact: true }).fill("-1");
    await error.filter({ hasText: "The seed must be a whole number" }).waitFor();
  });
  await withPage("shape=cube&radius=2", async (page) => {
    assert.match((await page.textContent("#error"))!, /not valid.*: shape\./);
  });
});

test("a large number of points needs a yes first", async () => {
  await withPage("shape=sphere&part=surface&points=6000000", async (page) => {
    assert.match((await page.textContent("#cover"))!, /6,000,000 points need 72 MB/);
    await page.getByRole("button", { name: "Make them anyway" }).click();
    await page.locator("#facts").filter({ hasText: "6,000,000 points" }).waitFor();
    assert.equal(await page.textContent("#cover"), "");
    assert.ok((await countColors(page)).left[1]! > 200);
  });
});

test("it draws only after a change, and frees the old points", async () => {
  const context = await browser.newContext();
  await context.addInitScript(() => {
    const counts = ((window as unknown as { counts: object }).counts = { draws: 0, buffers: 0 });
    const gl = WebGL2RenderingContext.prototype;
    const { drawArrays, createBuffer, deleteBuffer } = gl;
    gl.drawArrays = function (...values) {
      counts.draws++;
      drawArrays.apply(this, values);
    };
    gl.createBuffer = function () {
      counts.buffers++;
      return createBuffer.call(this);
    };
    gl.deleteBuffer = function (buffer) {
      counts.buffers--;
      deleteBuffer.call(this, buffer);
    };
  });
  const page = await context.newPage();
  const counts = () =>
    page.evaluate(() => ({ ...(window as unknown as { counts: { draws: number; buffers: number } }).counts }));
  await page.goto(`${site.url}#shape=cuboid&part=surface&compare=1`);
  await waitForPoints(page);
  await page.waitForTimeout(300);
  const first = await counts();
  await page.waitForTimeout(500);
  assert.equal((await counts()).draws, first.draws, "nothing changed, so nothing is drawn");
  for (let i = 0; i < 5; i++) {
    await page.getByRole("button", { name: "New seed" }).click();
    await page.waitForTimeout(100);
    await waitForPoints(page);
  }
  assert.equal((await counts()).buffers, first.buffers);
  await context.close();
});

test("a flat shape does not turn, a solid does", async () => {
  for (const [shape, turns] of [["disk", false], ["cuboid", true]] as const) {
    await withPage(`shape=${shape}&part=interior`, async (page) => {
      await page.mouse.move(300, 300);
      await page.mouse.down();
      await page.mouse.move(380, 320, { steps: 4 });
      await page.mouse.up();
      await page.waitForTimeout(400);
      const link = await page.evaluate(() => location.hash);
      const [around, above, , x] = link.match(/camera=([^&]*)/)![1]!.split(",").map(Number);
      if (turns) assert.ok(x === 0 && around !== -58);
      else assert.ok(x !== 0 && Math.abs(around! + 90) < 0.1 && above! > 89.9, link);
      await page.getByRole("button", { name: "Reset view" }).click();
      await page.waitForTimeout(400);
      assert.ok(!(await page.evaluate(() => location.hash)).includes("camera"));
    });
  }
});

test("nothing is cut or wider than the screen", async () => {
  for (const width of [320, 390, 768, 1280]) {
    for (const shape of SHAPES) {
      const options = { viewport: { width, height: 800 } };
      await withPage(`shape=${shape.id}&part=surface&compare=1`, async (page) => {
        const cut = await page.evaluate(() =>
          [document.documentElement, ...document.querySelectorAll("p, label, button, legend, h1, h2, input")]
            .filter((e) => !(e instanceof HTMLInputElement && e.type !== "number"))
            .filter((e) => e.clientWidth > 0 && e.scrollWidth > e.clientWidth + 1)
            .map((e) => e.id || e.textContent),
        );
        assert.deepEqual(cut, [], `${shape.id} at ${width}`);
      }, options);
    }
  }
});

test("every control has a name", async () => {
  await withPage("shape=tetrahedron&part=interior&compare=1&points=5&pointsize=3", async (page) => {
    for (const control of await page.locator("input, select, button").all()) {
      if (!(await control.isVisible())) continue;
      const name = await control.evaluate(
        (e) => e.getAttribute("aria-label") ?? ("labels" in e ? (e as HTMLInputElement).labels?.[0]?.textContent : "") ?? "",
      );
      assert.ok(name || (await control.textContent()), await control.evaluate((e) => e.outerHTML));
    }
  });
});

test("the page of plot shows its points", async () => {
  const folder = mkdtempSync(join(tmpdir(), "umbrella-"));
  const template = readFileSync(
    join(import.meta.dirname, "../../python/ubiquitous_umbrella/_plot.html"),
    "utf8",
  );
  const file = join(folder, "points.html");
  const open = async (dimensions: number, blocks: number[][]) => {
    const info = {
      count: blocks.flat().length / dimensions,
      dimensions,
      low: Array(dimensions).fill(1e9 - 1),
      high: Array(dimensions).fill(1e9 + 1),
      half: Array(dimensions).fill(1),
    };
    const data = blocks.map(
      (b) => `<script type="text/base64">${Buffer.from(new Float32Array(b).buffer).toString("base64")}</script>`,
    );
    const inside = `<script type="application/json" id="info">${JSON.stringify(info)}</script>${data.join("")}`;
    writeFileSync(file, template.replace("<!--POINTS-->", () => inside));
    const context = await browser.newContext({ viewport: { width: 900, height: 700 }, offline: true });
    const page = await context.newPage();
    const problems = watchProblems(page);
    await page.goto(pathToFileURL(file).href);
    await waitForPoints(page);
    return { page, problems, context };
  };
  try {
    const many = Array.from({ length: 3000 }, (_, i) => Math.sin(i * i));
    for (const [dimensions, blocks] of [[3, [many, many]], [2, [many]]] as const) {
      const { page, problems, context } = await open(dimensions, blocks as unknown as number[][]);
      assert.equal(await page.textContent("#cover"), "");
      assert.match((await page.textContent("#ranges"))!, /x from 999999999 to 1000000001/);
      const { left, right } = await countColors(page);
      assert.ok(left[1]! > 200 && right[1]! > 200, `${left} ${right}`);
      assert.deepEqual(problems, []);
      await context.close();
    }
    const { page, context } = await open(3, []);
    assert.match((await page.textContent("#cover"))!, /empty/);
    await context.close();
  } finally {
    rmSync(folder, { recursive: true });
  }
});
