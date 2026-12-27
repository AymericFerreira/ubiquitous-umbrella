/**
 * Checks each wrong method with numbers: it must make the mistake that its
 * lesson describes, as large as the formulas say. The right points must pass
 * the same measure.
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { cutEars, turn, type Point } from "../src/geometry.ts";
import { POLYGONS } from "../src/polygons.ts";
import { createRandom } from "../src/random.ts";
import { findShape, PARTS, SHAPES, startValues, type Part, type Values } from "../src/shapes.ts";
import { initSync, samplePoints } from "../wasm/umbrella_wasm.js";

initSync({ module: readFileSync(join(import.meta.dirname, "../wasm/umbrella_wasm_bg.wasm")) });

const N = 200_000;
type Inside = (p: number[]) => boolean;

interface Case {
  shape: string;
  part: Part;
  method: number;
  /** The points that we count. */
  counts: string;
  test: Inside;
  /** Part of the points that must be there. */
  wrong: number;
  right: number;
  values?: Values;
}

const near = (value: number, wanted: number) => Math.abs(value - wanted) < 1e-6;
const hypot = Math.hypot;
/** Part of an edge or a triangle: tells if p is on the segment from a to b. */
const onEdge =
  (a: Point, b: Point): Inside =>
  (p) =>
    Math.abs(hypot(...a.map((v, i) => p[i]! - v)) + hypot(...b.map((v, i) => p[i]! - v)) - hypot(...a.map((v, i) => b[i]! - v))) < 1e-6;
const inTriangle =
  ([a, b, c]: Point[]): Inside =>
  (p) =>
    turn(a!, b!, p) >= 0 && turn(b!, c!, p) >= 0 && turn(c!, a!, p) >= 0;

const crown = POLYGONS[0]!.corners;
const lessonCut = [
  [6, 0, 6, 3, 3, 0.6],
  [0, 0, 6, 0, 3, 0.6],
  [0, 0, 3, 0.6, 0, 3],
];
const inCrown: Inside = (p) => cutEars(crown).some((t) => inTriangle(t)(p));
const [e1, e2, e3] = [4, hypot(3.5, 2), hypot(0.5, 2)];
const slant = hypot(1, 2);
const f3 = [hypot(3, 4, 12) / 2, 1.5, 2, 6]; // BCD, ACD, ABD, ABC
const area = f3.reduce((a, b) => a + b);

const CASES: Case[] = [
  // "Half of the points", and "one quarter of the area".
  { shape: "disk", part: "interior", method: 0, counts: "in half the radius", test: ([x, y]) => hypot(x!, y!) < 0.5, wrong: 0.5, right: 0.25 },
  // |x| > cos(45 degrees) is half of the circle.
  { shape: "disk", part: "surface", method: 0, counts: "at the left and right", test: ([x]) => Math.abs(x!) > Math.SQRT1_2, wrong: 1 - Math.SQRT1_2, right: 0.5 },
  { shape: "rectangle", part: "interior", method: 0, counts: "on the diagonal", test: ([x, y]) => near(x! / 4, y!), wrong: 1, right: 0 },
  { shape: "rectangle", part: "surface", method: 0, counts: "on the short sides", test: ([x]) => near(Math.abs(x!), 2), wrong: 0.5, right: 0.2 },
  { shape: "triangle", part: "interior", method: 0, counts: "in the half near C", test: ([, y]) => y! > 1, wrong: 0.5, right: 0.25 },
  // Near A means that A has more than half of the weight: a > b + c, which has
  // the chance 1/6 for 3 uniform numbers. The area there is 1/4.
  { shape: "triangle", part: "interior", method: 1, counts: "near C", test: ([, y]) => y! > 1, wrong: 1 / 6, right: 0.25 },
  { shape: "triangle", part: "surface", method: 0, counts: "on the short edge", test: onEdge([0.5, 2], [0, 0]), wrong: 1 / 3, right: e3 / (e1 + e2 + e3) },
  { shape: "polygon", part: "interior", method: 0, counts: "in the thin triangle", test: inTriangle([[0, 0], [6, 0], [3, 0.6]]), wrong: 1 / 3, right: 1.8 / 10.8 },
  { shape: "polygon", part: "surface", method: 0, counts: "on the two sides", test: ([x]) => near(x!, 0) || near(x!, 6), wrong: 0.4, right: 6 / (12 + 2 * hypot(3, 2.4)) },
  { shape: "sphere", part: "interior", method: 0, counts: "in half the radius", test: (p) => hypot(...p) < 0.5, wrong: 0.5, right: 1 / 8 },
  // "about 13% of the area. They get 33% of the points."
  { shape: "sphere", part: "surface", method: 0, counts: "30 degrees from a pole", test: ([, , z]) => Math.abs(z!) > Math.cos(Math.PI / 6), wrong: 1 / 3, right: 1 - Math.cos(Math.PI / 6) },
  { shape: "cuboid", part: "surface", method: 0, counts: "on the end faces", test: ([x]) => near(Math.abs(x!), 2), wrong: 1 / 3, right: 1.2 / 11.6 },
  { shape: "cylinder", part: "interior", method: 0, counts: "in half the radius", test: ([x, y]) => hypot(x!, y!) < 0.5, wrong: 0.5, right: 0.25 },
  { shape: "cylinder", part: "surface", method: 0, counts: "on the ends", test: ([, , z]) => near(Math.abs(z!), 1.5), wrong: 0, right: 0.25 },
  { shape: "cylinder", part: "surface", method: 1, counts: "on the ends", test: ([, , z]) => near(Math.abs(z!), 1.5), wrong: 2 / 3, right: 0.25 },
  { shape: "cone", part: "interior", method: 0, counts: "in the upper half", test: ([, , z]) => z! > 0, wrong: 0.5, right: 1 / 8 },
  { shape: "cone", part: "surface", method: 0, counts: "in the upper half", test: ([, , z]) => z! > 0, wrong: slant / (slant + 1) / 2, right: slant / (slant + 1) / 4 },
  { shape: "cone", part: "surface", method: 1, counts: "on the base", test: ([, , z]) => near(z!, -0.5), wrong: 2 / 3, right: 2 / (hypot(2, 1) + 2), values: { radius: [2], height: [1] } },
  { shape: "capsule", part: "interior", method: 0, counts: "in the round ends", test: ([, , z]) => Math.abs(z!) > 1.5, wrong: 2 / 5, right: 4 / 13 },
  { shape: "capsule", part: "surface", method: 0, counts: "on the round ends", test: ([, , z]) => Math.abs(z!) > 1.5, wrong: 2 / 3, right: 2 / 5 },
  { shape: "torus", part: "interior", method: 0, counts: "on the inner half", test: ([x, y]) => hypot(x!, y!) < 1.5, wrong: 0.5, right: 0.5 - 2 / (3 * Math.PI * 1.5) },
  { shape: "torus", part: "surface", method: 0, counts: "on the inner half", test: ([x, y]) => hypot(x!, y!) < 1.5, wrong: 0.5, right: 0.5 - 1 / (Math.PI * 1.5) },
  // d > a + b + c has the chance 1/24. The volume there is 1/8.
  { shape: "tetrahedron", part: "interior", method: 0, counts: "near D", test: ([, , z]) => z! > 0.5, wrong: 1 / 24, right: 1 / 8 },
  { shape: "tetrahedron", part: "surface", method: 0, counts: "on the face ACD", test: ([x]) => near(x!, 0), wrong: 1 / 4, right: f3[1]! / area },
  { shape: "triangle3d", part: "interior", method: 0, counts: "in the half near C", test: ([, y]) => y! > 1.5, wrong: 0.5, right: 0.25 },
  { shape: "triangle3d", part: "interior", method: 1, counts: "near C", test: ([, y]) => y! > 1.5, wrong: 1 / 6, right: 0.25 },
  {
    shape: "triangle3d", part: "surface", method: 0, counts: "on the short edge", test: onEdge([0, 0, 0], [1, 0, 0]),
    wrong: 1 / 3, right: 1 / (1 + 4 + Math.sqrt(17)), values: { a: [0, 0, 0], b: [1, 0, 0], c: [0, 0, 4] },
  },
];

const toPoints = (list: Float32Array, dimensions: number): number[][] =>
  Array.from({ length: list.length / dimensions }, (_, i) => [
    ...list.subarray(i * dimensions, (i + 1) * dimensions),
  ]);

function makeWrong(id: string, part: Part, method: number, values?: Values): number[][] {
  const shape = findShape(id)!;
  const list = new Float32Array(N * shape.dimensions);
  const write = shape.wrong[part][method]!.start(values ?? startValues(shape), () => createRandom(7));
  for (let at = 0; at < list.length; at += shape.dimensions) write(list, at);
  return toPoints(list, shape.dimensions);
}

function makeRight(id: string, part: Part, values?: Values): number[][] {
  const shape = findShape(id)!;
  const parameters = Float64Array.from(shape.parameters(values ?? startValues(shape)));
  return toPoints(samplePoints(id, parameters, part === "surface", N, 7), shape.dimensions);
}

const share = (points: number[][], isCounted: Inside) =>
  points.filter(isCounted).length / points.length;
/** Five times the usual random error, so a correct method almost never fails. */
const error = (p: number) => 5 * Math.sqrt((p * (1 - p)) / N) + 1e-9;

for (const { shape, part, method, counts, test: isCounted, wrong, right, values } of CASES) {
  test(`${shape} ${part}, method ${method + 1}: points ${counts}`, (t) => {
    const found = share(makeWrong(shape, part, method, values), isCounted);
    const good = share(makeRight(shape, part, values), isCounted);
    t.diagnostic(`wrong ${found.toFixed(4)} (${wrong.toFixed(4)}), right ${good.toFixed(4)} (${right.toFixed(4)})`);
    assert.ok(Math.abs(found - wrong) < error(wrong), `wrong: ${found}, expected ${wrong}`);
    assert.ok(Math.abs(good - right) < error(right), `right: ${good}, expected ${right}`);
    assert.ok(Math.abs(wrong - right) > 0.03, "the two methods must be easy to tell apart");
  });
}

test("polygon interior, method 2: some points are outside", () => {
  // The triangles of the fan have the areas 9, 2.7 and 4.5. The first two both
  // cover this place above the outline, up to the line from (0, 0) to (6, 3).
  const above = turn([3, 0.6], [6, 3], [30 / 13, 15 / 13]) / 2;
  const wanted = (2 * above) / (9 + 2.7 + 4.5);
  const outside = share(makeWrong("polygon", "interior", 1), (p) => !inCrown(p));
  assert.ok(Math.abs(outside - wanted) < error(wanted), `${outside}, expected ${wanted}`);
  assert.ok(share(makeRight("polygon", "interior"), (p) => !inCrown(p)) < 1e-4);
});

test("ellipsoid surface: the ends of the long axis are crowded", () => {
  // The part of the skin beyond x = 3 for the radii 4, 1, 1. Stretching keeps
  // the share of the sphere: (1 - 3/4) / 2 on each end.
  const end: Inside = ([x]) => Math.abs(x!) > 3;
  const steps = 100_000;
  let [ends, all] = [0, 0];
  for (let i = 0; i < steps; i++) {
    const x = (4 * (i + 0.5)) / steps;
    const ring = Math.sqrt(1 - (x / 4) ** 2);
    const piece = ring * hypot(1, x / 16 / ring);
    all += piece;
    if (x > 3) ends += piece;
  }
  const wrong = share(makeWrong("ellipsoid", "surface", 0), end);
  const right = share(makeRight("ellipsoid", "surface"), end);
  assert.ok(Math.abs(wrong - 0.25) < error(0.25), `wrong: ${wrong}`);
  assert.ok(Math.abs(right - ends / all) < error(ends / all), `right: ${right}, ${ends / all}`);
  assert.ok(wrong > 1.3 * right);
});

test("every wrong method has a test", () => {
  const tested = new Set(CASES.map((c) => `${c.shape} ${c.part} ${c.method}`));
  tested.add("polygon interior 1").add("ellipsoid surface 0");
  const all = SHAPES.flatMap((s) => PARTS.flatMap((p) => s.wrong[p].map((_, i) => `${s.id} ${p} ${i}`)));
  assert.deepEqual([...tested].sort(), all.sort());
});

test("the same seed gives the same wrong points, another seed does not", () => {
  const make = (seed: number) => {
    const list = new Float32Array(30);
    const write = findShape("sphere")!.wrong.interior[0]!.start({ radius: [1] }, () => createRandom(seed));
    for (let at = 0; at < 30; at += 3) write(list, at);
    return list;
  };
  assert.deepEqual(make(1), make(1));
  assert.notDeepEqual(make(1), make(2));
  assert.notDeepEqual(make(1), make(1 + 2 ** 32));
});

test("the cut of the crown is the cut of the lesson", () => {
  const sorted = (cut: number[][]) =>
    cut.map((t) => [t.slice(0, 2), t.slice(2, 4), t.slice(4)].map(String).sort().join(" ")).sort();
  assert.deepEqual(sorted(cutEars(crown).map((t) => t.flat())), sorted(lessonCut));
});

test("the cut covers every polygon, and the core accepts it", () => {
  for (const { id, corners } of POLYGONS) {
    const outline = corners.reduce((sum, p, i) => sum + turn([0, 0], p, corners[(i + 1) % corners.length]!), 0);
    const cut = cutEars(corners).map(([a, b, c]) => turn(a!, b!, c!));
    assert.ok(cut.every((v) => v > 0), id);
    assert.ok(near(cut.reduce((a, b) => a + b), outline), id);
    assert.equal(samplePoints("polygon", Float64Array.from(corners.flat()), false, 5, 1).length, 10);
  }
});

test("the page says when the wrong method is right", () => {
  const cases: [string, Part, number, Values, boolean][] = [
    ["rectangle", "surface", 0, { size: [2, 2] }, true],
    ["rectangle", "surface", 0, { size: [2, 1] }, false],
    ["cuboid", "surface", 0, { size: [3, 3, 3] }, true],
    ["cylinder", "surface", 1, { radius: [2], height: [1] }, true],
    ["capsule", "surface", 0, { radius: [2], height: [2] }, true],
    ["ellipsoid", "surface", 0, { radii: [2, 2, 2] }, true],
    ["polygon", "interior", 1, { polygon: [4] }, true],
    ["polygon", "interior", 1, { polygon: [0] }, false],
    ["polygon", "surface", 0, { polygon: [4] }, true],
    ["tetrahedron", "surface", 0, { a: [1, 1, 1], b: [1, -1, -1], c: [-1, 1, -1], d: [-1, -1, 1] }, true],
  ];
  for (const [id, part, method, values, isRight] of cases) {
    assert.equal(findShape(id)!.wrong[part][method]!.isRight!(values), isRight, `${id} ${JSON.stringify(values)}`);
  }
});
