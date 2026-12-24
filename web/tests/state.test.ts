import assert from "node:assert/strict";
import { test } from "node:test";
import { POLYGONS } from "../src/polygons.ts";
import { PARTS, SHAPES } from "../src/shapes.ts";
import { readState, startState, writeState, type State } from "../src/state.ts";

function checkRoundTrip(state: State): void {
  assert.deepEqual(readState(`#${writeState(state)}`), { state, problems: [] });
}

test("a link gives back the same state, for every shape", () => {
  for (const shape of SHAPES) {
    for (const part of PARTS) {
      checkRoundTrip({ ...startState(shape), part });
      const state: State = {
        ...startState(shape),
        part,
        points: 1_200_000,
        seed: Number.MAX_SAFE_INTEGER,
        size: 0.35,
        slice: true,
        compare: true,
        method: Math.max(shape.wrong[part].length - 1, 0),
        camera: { around: -31.25, above: 12, zoom: 1.5, target: [0.1, -0.2, 0] },
      };
      for (const field of shape.fields) {
        state.values[field.key] = field.isPolygon ? [1] : field.start.map((_, i) => -0.1 * i + 1e-7);
      }
      checkRoundTrip(state);
    }
  }
});

test("every polygon has its own name in a link", () => {
  for (const [index] of POLYGONS.entries()) {
    const state = startState(SHAPES.find((s) => s.id === "polygon"));
    state.values.polygon = [index];
    checkRoundTrip(state);
  }
});

test("a number that is not typed yet survives", () => {
  const state = startState();
  state.values.radius = [NaN];
  state.points = NaN;
  checkRoundTrip(state);
});

test("bad parts of a link are named and replaced", () => {
  const bad = "shape=cube&part=skin&seed=1&pointsize=99&slice=yes&method=7&camera=1,2,0,0,0,0&radius=1,2";
  const { state, problems } = readState(bad);
  assert.deepEqual(problems.sort(), ["camera", "method", "part", "pointsize", "radius", "shape", "slice"]);
  assert.deepEqual(state, { ...startState(), seed: 1 });
  assert.deepEqual(readState("shape=polygon&polygon=circle").problems, ["polygon"]);
  assert.deepEqual(readState(""), { state: startState(), problems: [] });
});
