/** The page that `plot` writes in Python. It has its points inside. */
import "./plot.css";
import type { Point } from "./geometry.ts";
import { usualSize } from "./size.ts";
import { LARGEST_SIZE, SMALLEST_SIZE } from "./state.ts";
import { Viewer } from "./viewer.ts";

/** Written by _plot.py. */
interface Info {
  count: number;
  dimensions: 2 | 3;
  /** Lowest and highest value of each axis, as in the array. */
  low: number[];
  high: number[];
  /** Half of the size of each axis in the file, where the largest is 1. */
  half: number[];
}

const element = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;
const cover = element("cover");
const say = (text: string): void => {
  cover.textContent = text;
};

/** Writes the bytes of a base64 text into `bytes`, and returns their number. */
function decode(text: string, bytes: Uint8Array): number {
  // This is new and fast, but some browsers do not have it yet.
  if ("setFromBase64" in bytes) {
    const { written } = (
      bytes as Uint8Array & { setFromBase64(text: string): { written: number } }
    ).setFromBase64(text);
    return written;
  }
  const binary = atob(text);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return binary.length;
}

function readPoints(info: Info): Float32Array {
  const bytes = new Uint8Array(info.count * info.dimensions * 4);
  let at = 0;
  for (const block of document.querySelectorAll("script[type='text/base64']")) {
    at += decode(block.textContent!, bytes.subarray(at));
    // Large files have many blocks, so free each one now.
    block.remove();
  }
  if (at !== bytes.length) throw new RangeError("the file is not complete");
  return new Float32Array(bytes.buffer);
}

/** Writes two numbers with enough digits to see that they are different. */
function ends(low: number, high: number): string[] {
  const largest = Math.max(Math.abs(low), Math.abs(high));
  const lost = low < high ? Math.log10(largest / (high - low)) : 0;
  const digits = Math.min(Math.max(Math.ceil(lost) + 4, 4), 17);
  return [low, high].map((v) => String(Number(v.toPrecision(digits))));
}

/**
 * Places on the smallest box and the smallest ball around the points, where
 * they overlap. The box alone would leave much room around a ball.
 */
function placesAround(coordinates: Float32Array, half: number[]): Point[] {
  const dimensions = half.length;
  let largest = 0;
  for (let at = 0; at < coordinates.length; at += dimensions) {
    let square = 0;
    for (let i = at; i < at + dimensions; i++) square += coordinates[i]! ** 2;
    if (square > largest) largest = square;
  }
  const radius = Math.sqrt(largest);
  const steps = 32;
  const places: Point[] = [];
  for (let i = 0; i < 2 * steps; i++) {
    for (let j = 0; j <= (dimensions === 3 ? steps : 0); j++) {
      const around = (Math.PI * i) / steps;
      const above = dimensions === 3 ? Math.PI * (j / steps - 0.5) : 0;
      const direction = [
        Math.cos(above) * Math.cos(around),
        Math.cos(above) * Math.sin(around),
        Math.sin(above),
      ].slice(0, dimensions);
      const toBox = Math.min(...direction.map((v, k) => half[k]! / Math.max(Math.abs(v), 1e-9)));
      places.push(direction.map((v) => v * Math.min(toBox, radius)));
    }
  }
  // The rays above can miss the corners of the box.
  for (let k = 0; k < 2 ** dimensions; k++) {
    const corner = half.map((v, i) => ((k >> i) & 1 ? v : -v));
    const share = Math.min(1, radius / (Math.hypot(...corner) || 1));
    places.push(corner.map((v) => v * share));
  }
  return places;
}

function start(): void {
  const info = JSON.parse(element("info").textContent!) as Info;
  const { count, dimensions, low, high, half } = info;
  element("facts").textContent =
    `${count.toLocaleString("en-US")} ${count === 1 ? "point" : "points"} in ${dimensions}D`;
  if (count === 0) {
    element("controls").hidden = true;
    say("The array is empty, so there are no points to show.");
    return;
  }
  element("ranges").textContent = low
    .map((v, i) => `${"xyz"[i]} from ${ends(v, high[i]!).join(" to ")}`)
    .join(", ");

  let viewer: Viewer;
  try {
    viewer = new Viewer(element<HTMLCanvasElement>("canvas"));
  } catch {
    say("This page needs WebGL 2, and this browser does not have it or turned it off.");
    return;
  }
  const slice = element<HTMLInputElement>("slice");
  const size = element<HTMLInputElement>("size");
  size.min = String(Math.log2(SMALLEST_SIZE));
  size.max = String(Math.log2(LARGEST_SIZE));
  let chosen: number | null = null;
  const pointSize = (side: number) =>
    chosen ?? usualSize(dimensions === 2 ? "area" : "volume", count * (slice.checked ? 0.08 : 1), side);
  const refresh = () => {
    const { clientWidth, clientHeight } = element("canvas");
    size.value = String(Math.log2(pointSize(Math.min(clientWidth, clientHeight))));
    size.setAttribute("aria-valuetext", `${(2 ** Number(size.value)).toFixed(1)} pixels`);
    viewer.setLook({ size: pointSize, slice: slice.checked });
  };
  size.addEventListener("input", () => {
    chosen = 2 ** Number(size.value);
    refresh();
  });
  slice.addEventListener("change", () => {
    viewer.place = null;
    refresh();
  });
  element("reset").addEventListener("click", () => (viewer.place = null));
  element("slice-field").hidden = dimensions === 2;
  element("canvas").setAttribute("aria-label", `${element("facts").textContent}`);
  new ResizeObserver(refresh).observe(element("canvas"));

  const coordinates = readPoints(info);
  const extent = placesAround(coordinates, half);
  viewer.onLost = () => say("The browser lost the graphics card. Load the page again.");
  const isShown = viewer.show([{ coordinates, color: "--right" }], {
    dimensions,
    hasDepth: true,
    extent,
    lines: [],
    view: [-60, 25],
    slice: "y",
  });
  say(isShown ? "" : "The graphics card has not enough memory for so many points.");
}

// Lets the browser show the text about loading first.
setTimeout(() => {
  try {
    start();
  } catch (error) {
    say(`The points could not be read: ${error instanceof Error ? error.message : error}.`);
  }
  element("stage").setAttribute("aria-busy", "false");
});
