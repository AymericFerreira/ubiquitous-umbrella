/**
 * Builds the page of the Python function `plot`: one file, with the code and
 * the style inside. With --check, it only tells if the file is up to date.
 */
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { build, type Rollup } from "vite";

const root = join(import.meta.dirname, "..");
const target = join(root, "../python/ubiquitous_umbrella/_plot.html");

async function bundle(): Promise<{ code: string; style: string }> {
  const result = (await build({
    root,
    configFile: false,
    logLevel: "warn",
    build: {
      write: false,
      target: "es2022",
      rollupOptions: { input: "src/plot.ts" },
    },
  })) as Rollup.RollupOutput;
  const code = result.output.filter((file) => file.type === "chunk");
  const styles = result.output.filter((file) => file.fileName.endsWith(".css"));
  if (code.length !== 1 || styles.length !== 1) throw new Error("expected one script and one style");
  return {
    code: (code[0] as Rollup.OutputChunk).code,
    style: String((styles[0] as Rollup.OutputAsset).source),
  };
}

const { code, style } = await bundle();
if (/<\/script|<!--/i.test(code) || /<\/style/i.test(style)) {
  throw new Error("the code would end its own HTML element");
}
// Its license must go with the code.
const license = (await readFile(join(root, "node_modules/three/LICENSE"), "utf8")).trim();
const page = (await readFile(join(root, "plot.html"), "utf8"))
  .replace("<!doctype html>", () => `<!doctype html>\n<!-- This page contains three.js.\n\n${license}\n-->`)
  .replace("<!--STYLE-->", () => `<style>${style.trim()}</style>`)
  .replace("<!--CODE-->", () => `<script type="module">${code.trim()}</script>`);

if (process.argv.includes("--check")) {
  if ((await readFile(target, "utf8").catch(() => "")) !== page) {
    console.error("_plot.html is not up to date. Run: npm run build:plot");
    process.exit(1);
  }
  console.log("_plot.html is up to date.");
} else {
  await writeFile(target, page);
  console.log(`_plot.html: ${Math.round(page.length / 1000)} KB`);
}
