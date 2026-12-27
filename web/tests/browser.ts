/** Opens the built page in the Chromium of this computer. */
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import type { AddressInfo } from "node:net";
import { chromium, type Browser, type Page } from "playwright-core";

const DIST = join(import.meta.dirname, "../dist");
/** The page must work in a folder of a site, like on GitHub Pages. */
const FOLDER = "/some/folder/";
const TYPES: Record<string, string> = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".wasm": "application/wasm",
};

export async function openBrowser(extra: string[] = []): Promise<Browser> {
  return chromium.launch({
    executablePath: process.env.CHROMIUM ?? "/usr/bin/chromium",
    // The real graphics card, also without a screen.
    args: ["--ignore-gpu-blocklist", process.env.ANGLE ?? "--use-angle=gl-egl", ...extra],
  });
}

export async function servePage(): Promise<{ url: string; close: () => void }> {
  const server = createServer(async (request, response) => {
    const path = new URL(request.url!, "http://localhost").pathname;
    const file = path === FOLDER ? "index.html" : path.replace(FOLDER, "");
    try {
      const content = await readFile(join(DIST, normalize(`/${file}`)));
      response.writeHead(200, { "content-type": TYPES[extname(file)] ?? "text/plain" });
      response.end(content);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  const { port } = server.address() as AddressInfo;
  return { url: `http://127.0.0.1:${port}${FOLDER}`, close: () => server.close() };
}

/** Collects every error and warning of the page. */
export function watchProblems(page: Page): string[] {
  const problems: string[] = [];
  page.on("pageerror", (error) => problems.push(String(error)));
  page.on("console", (message) => {
    if (message.type() === "error" || message.type() === "warning") problems.push(message.text());
  });
  page.on("requestfailed", (request) => problems.push(`failed: ${request.url()}`));
  return problems;
}

/** Waits until the picture matches the settings. */
export async function waitForPoints(page: Page, timeout = 30_000): Promise<void> {
  await page.waitForSelector("#stage[aria-busy=false]", { timeout });
}

/** Name of the graphics card that draws. */
export const rendererName = (page: Page): Promise<string> =>
  page.evaluate(() => {
    const gl = document.createElement("canvas").getContext("webgl2")!;
    const info = gl.getExtension("WEBGL_debug_renderer_info")!;
    return gl.getParameter(info.UNMASKED_RENDERER_WEBGL) as string;
  });
