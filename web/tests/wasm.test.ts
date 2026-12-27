/** Compares the points of the WebAssembly file with the core on this computer. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, rmSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { initSync, samplePoints } from "../wasm/umbrella_wasm.js";

const root = join(import.meta.dirname, "../..");
initSync({ module: readFileSync(join(import.meta.dirname, "../wasm/umbrella_wasm_bg.wasm")) });

const N = 40_000;
const crown = [0, 0, 6, 0, 6, 3, 3, 0.6, 0, 3];
// The same shapes as in crates/wasm/examples/reference.rs, in the same order.
const SHAPES: [string, 2 | 3, number[]][] = [
  ["disk", 2, [2.5, 3, -7]],
  ["rectangle", 2, [5, 0.8, 3, -7]],
  ["triangle", 2, [0, 0, 4, 0, 1, 3]],
  ["polygon", 2, crown],
  ["sphere", 3, [2.5, 3, -7, 11]],
  ["cuboid", 3, [4, 2, 0.6, 3, -7, 11]],
  ["cylinder", 3, [1, 3, 3, -7, 11]],
  ["cone", 3, [2.5, 1.5, 3, -7, 11]],
  ["capsule", 3, [1.5, 2.5, 3, -7, 11]],
  ["ellipsoid", 3, [4, 2, 1, 3, -7, 11]],
  ["torus", 3, [1.5, 1, 3, -7, 11]],
  ["tetrahedron", 3, [0, 0, 0, 4, 0, 0, 0, 3, 0, 0, 0, 1]],
  ["triangle3d", 3, [0, 0, 0, 4, 0, 1, 1, 3, 2]],
];

function reference(): Float64Array {
  const folder = mkdtempSync(join(tmpdir(), "umbrella-"));
  try {
    const file = join(folder, "points");
    execFileSync(
      "cargo",
      ["run", "-q", "--release", "-p", "ubiquitous-umbrella-wasm", "--example", "reference", file],
      { cwd: root, stdio: "inherit" },
    );
    return new Float64Array(new Uint8Array(readFileSync(file)).buffer);
  } finally {
    rmSync(folder, { recursive: true });
  }
}

test("the points are the same as in the core, rounded to f32", (t) => {
  const wanted = reference();
  let at = 0;
  for (const [shape, dimensions, parameters] of SHAPES) {
    for (const surface of [false, true]) {
      const found = samplePoints(shape, Float64Array.from(parameters), surface, N, 42);
      assert.equal(found.length, N * dimensions);
      let different = 0;
      let largest = 0;
      for (const value of found) {
        const gap = Math.abs(value - Math.fround(wanted[at++]!));
        if (gap > 0) different++;
        largest = Math.max(largest, gap);
      }
      t.diagnostic(
        `${shape} ${surface ? "surface" : "interior"}: ${different} of ${found.length} numbers differ, by ${largest.toExponential(1)} at most`,
      );
      // sin and cos can differ in the last digit of f64. After rounding, this
      // is one step of f32 for a few numbers: 2^-20 for numbers up to 16.
      assert.ok(largest <= 2 ** -20, `${shape}: ${largest}`);
      assert.ok(different <= found.length / 10_000, `${shape}: ${different} differ`);
    }
  }
  assert.equal(at, wanted.length);
});

test("one block more or less keeps the first points", () => {
  const ball = Float64Array.from([1, 0, 0, 0]);
  const long = samplePoints("sphere", ball, false, 100_000, 7);
  for (const n of [0, 1, 16_384, 16_385]) {
    assert.deepEqual(samplePoints("sphere", ball, false, n, 7), long.slice(0, 3 * n));
  }
});

test("bad values give a readable error, and the next call still works", () => {
  const bad: [string, number[], number, number, RegExp][] = [
    ["sphere", [-1, 0, 0, 0], 10, 1, /radius must be/],
    ["sphere", [NaN, 0, 0, 0], 10, 1, /radius must be/],
    ["sphere", [1], 10, 1, /needs 4 numbers, not 1/],
    ["sphere", [1, 0, 0, 0], -1, 1, /number of points must be a whole number/],
    ["sphere", [1, 0, 0, 0], 1.5, 1, /number of points/],
    ["sphere", [1, 0, 0, 0], NaN, 1, /number of points/],
    ["sphere", [1, 0, 0, 0], 1e15, 1, /number of points/],
    ["sphere", [1, 0, 0, 0], 10, -1, /seed must be/],
    ["sphere", [1, 0, 0, 0], 10, 2 ** 53, /seed must be/],
    ["sphere", [1e300, 0, 0, 0], 10, 1, /too large to show/],
    ["torus", [1, 2, 0, 0, 0], 10, 1, /minor radius/],
    ["polygon", [0, 0, 1], 10, 1, /two numbers for each vertex/],
    ["polygon", [], 10, 1, /at least 3/],
    ["polygon", [0, 0, 1, 1, 1, 0, 0, 1], 10, 1, /cross/],
    ["triangle", [0, 0, 1, 1, 2, 2], 10, 1, /one line/],
    ["umbrella", [], 10, 1, /no shape named/],
  ];
  for (const [shape, parameters, n, seed, message] of bad) {
    assert.throws(
      () => samplePoints(shape, Float64Array.from(parameters), false, n, seed),
      (error: Error) => error.constructor === Error && message.test(error.message),
      `${shape} ${parameters}`,
    );
  }
  assert.equal(samplePoints("sphere", Float64Array.from([1, 0, 0, 0]), true, 5, 1).length, 15);
});
