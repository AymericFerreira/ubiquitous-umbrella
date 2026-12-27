/**
 * The WRONG methods of the lessons in doc/. Never use them for real work.
 *
 * They are here only to show the mistake next to the right points. Each
 * function follows the wrong code of its lesson, with the same names.
 */
import { cutEars, cutFan, triangleArea, type Point } from "./geometry.ts";
import type { Random } from "./random.ts";

/** Writes one point at `at`. */
export type WritePoint = (out: Float32Array, at: number) => void;
/** Starts a new generator. Each call gives the same numbers again. */
export type Restart = () => Random;

const TAU = 2 * Math.PI;

/** Writes a point from its distance to the z axis, its angle and its height. */
function around(out: Float32Array, at: number, ring: number, angle: number, z: number): void {
  out[at] = ring * Math.cos(angle);
  out[at + 1] = ring * Math.sin(angle);
  out[at + 2] = z;
}

/** Picks a whole number from 0 to count - 1. */
const pick = (random: Random, count: number): number => Math.floor(random() * count);

export function wrongDiskInterior(radius: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const r = radius * random(); // wrong: uniform distance
    const angle = TAU * random();
    out[at] = r * Math.cos(angle);
    out[at + 1] = r * Math.sin(angle);
  };
}

export function wrongDiskSurface(radius: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const x = 2 * random() - 1; // wrong: uniform x
    out[at] = radius * x;
    out[at + 1] = radius * Math.sqrt(1 - x * x) * (random() < 0.5 ? -1 : 1);
  };
}

export function wrongRectangleInterior(size: Point, restart: Restart): WritePoint {
  const forX = restart();
  const forY = restart(); // wrong: same numbers as x
  return (out, at) => {
    out[at] = size[0]! * (forX() - 0.5);
    out[at + 1] = size[1]! * (forY() - 0.5);
  };
}

/** For the outline of a rectangle, a triangle or a polygon. */
export function wrongEdges(corners: Point[], restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const edge = pick(random, corners.length); // wrong: same chance for each edge
    const from = corners[edge]!;
    const to = corners[(edge + 1) % corners.length]!;
    const t = random();
    from.forEach((v, i) => (out[at + i] = (1 - t) * v + t * to[i]!));
  };
}

export function wrongTriangleTowardC([a, b, c]: Point[], restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const s = random();
    const t = random(); // wrong: uniform place on the way to C
    a!.forEach((v, i) => {
      const onAB = v + s * (b![i]! - v);
      out[at + i] = onAB + t * (c![i]! - onAB);
    });
  };
}

/** For a triangle and a tetrahedron. */
export function wrongWeights(corners: Point[], restart: Restart): WritePoint {
  const random = restart();
  const weights = corners.map(() => 0);
  return (out, at) => {
    let sum = 0;
    for (let k = 0; k < weights.length; k++) sum += weights[k] = random();
    for (let i = 0; i < corners[0]!.length; i++) {
      let value = 0;
      // wrong: uniform numbers divided by their sum
      for (let k = 0; k < weights.length; k++) value += (weights[k]! / sum) * corners[k]![i]!;
      out[at + i] = value;
    }
  };
}

/** Writes a uniform point of a triangle, with the folding trick. */
function inTriangle(out: Float32Array, at: number, [a, b, c]: Point[], random: Random): void {
  let s = random();
  let t = random();
  if (s + t > 1) {
    s = 1 - s;
    t = 1 - t;
  }
  for (let i = 0; i < a!.length; i++) {
    out[at + i] = a![i]! + s * (b![i]! - a![i]!) + t * (c![i]! - a![i]!);
  }
}

/** For the triangles of a polygon and the faces of a tetrahedron. */
function sameChance(triangles: Point[][], restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const triangle = triangles[pick(random, triangles.length)]!; // wrong: same chance
    inTriangle(out, at, triangle, random);
  };
}

export const wrongPolygonSameChance = (corners: Point[], restart: Restart): WritePoint =>
  sameChance(cutEars(corners), restart);

export function wrongPolygonFan(corners: Point[], restart: Restart): WritePoint {
  const random = restart();
  const triangles = cutFan(corners); // wrong: some triangles go outside
  let total = 0;
  const limits = triangles.map(([a, b, c]) => (total += triangleArea(a!, b!, c!)));
  return (out, at) => {
    const place = random() * total;
    const picked = limits.findIndex((limit) => place < limit);
    inTriangle(out, at, triangles.at(picked)!, random);
  };
}

export function wrongSphereInterior(radius: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const height = 2 * random() - 1;
    const angle = TAU * random();
    const r = radius * random(); // wrong: uniform distance
    around(out, at, r * Math.sqrt(1 - height * height), angle, r * height);
  };
}

export function wrongSphereSurface(radius: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const angle = TAU * random();
    const fromPole = Math.PI * random(); // wrong: uniform angle from the pole
    around(out, at, radius * Math.sin(fromPole), angle, radius * Math.cos(fromPole));
  };
}

export function wrongCuboidSurface(size: Point, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const axis = pick(random, 3); // wrong: same chance for each pair of faces
    for (let i = 0; i < 3; i++) {
      const unit = random() - 0.5;
      out[at + i] = size[i]! * (i !== axis ? unit : unit < 0 ? -0.5 : 0.5);
    }
  };
}

export function wrongCylinderInterior(
  radius: number,
  height: number,
  restart: Restart,
): WritePoint {
  const random = restart();
  return (out, at) => {
    const r = radius * random(); // wrong: uniform distance
    around(out, at, r, TAU * random(), height * (random() - 0.5));
  };
}

export function wrongCylinderNoEnds(radius: number, height: number, restart: Restart): WritePoint {
  const random = restart();
  // wrong: nothing on the ends
  return (out, at) => around(out, at, radius, TAU * random(), height * (random() - 0.5));
}

export function wrongCylinderSameChance(
  radius: number,
  height: number,
  restart: Restart,
): WritePoint {
  const random = restart();
  return (out, at) => {
    const part = pick(random, 3); // wrong: same chance for the side and each end
    const angle = TAU * random();
    if (part === 0) around(out, at, radius, angle, height * (random() - 0.5));
    else around(out, at, radius * Math.sqrt(random()), angle, (part - 1.5) * height);
  };
}

export function wrongConeInterior(radius: number, height: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const t = random(); // wrong: uniform height
    around(out, at, radius * t * Math.sqrt(random()), TAU * random(), height * (0.5 - t));
  };
}

export function wrongConeUniformHeight(
  radius: number,
  height: number,
  restart: Restart,
): WritePoint {
  const random = restart();
  const slant = Math.hypot(radius, height);
  return (out, at) => {
    const onSide = random() < slant / (slant + radius);
    const angle = TAU * random();
    const t = random(); // wrong on the side: uniform height
    if (onSide) around(out, at, radius * t, angle, height * (0.5 - t));
    else around(out, at, radius * Math.sqrt(t), angle, -height / 2);
  };
}

export function wrongConeNoSlant(radius: number, height: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const onSide = random() < height / (height + radius); // wrong: not the slant length
    const share = Math.sqrt(random());
    const t = onSide ? share : 1;
    around(out, at, radius * share, TAU * random(), height * (0.5 - t));
  };
}

export function wrongCapsuleInterior(
  radius: number,
  height: number,
  restart: Restart,
): WritePoint {
  const random = restart();
  return (out, at) => {
    const inCylinder = random() < height / (height + 2 * radius); // wrong: this is for areas
    const u = random();
    const r = radius * (inCylinder ? Math.sqrt(u) : Math.cbrt(u));
    const angle = TAU * random();
    const level = 2 * random() - 1;
    if (inCylinder) around(out, at, r, angle, (height / 2) * level);
    else {
      const end = level < 0 ? -height / 2 : height / 2;
      around(out, at, r * Math.sqrt(1 - level * level), angle, end + r * level);
    }
  };
}

export function wrongCapsuleSurface(radius: number, height: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const onCylinder = pick(random, 3) === 0; // wrong: same chance for each part
    const angle = TAU * random();
    const level = 2 * random() - 1;
    if (onCylinder) around(out, at, radius, angle, (height / 2) * level);
    else {
      const end = level < 0 ? -height / 2 : height / 2;
      around(out, at, radius * Math.sqrt(1 - level * level), angle, end + radius * level);
    }
  };
}

export function wrongEllipsoidSurface(radii: Point, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const height = 2 * random() - 1;
    const angle = TAU * random();
    const ring = Math.sqrt(1 - height * height);
    // wrong: a stretched sphere
    out[at] = radii[0]! * ring * Math.cos(angle);
    out[at + 1] = radii[1]! * ring * Math.sin(angle);
    out[at + 2] = radii[2]! * height;
  };
}

export function wrongTorusInterior(major: number, minor: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const r = minor * Math.sqrt(random());
    const tube = TAU * random(); // wrong: uniform angle around the tube
    around(out, at, major + r * Math.cos(tube), TAU * random(), r * Math.sin(tube));
  };
}

export function wrongTorusSurface(major: number, minor: number, restart: Restart): WritePoint {
  const random = restart();
  return (out, at) => {
    const tube = TAU * random(); // wrong: uniform angle around the tube
    around(out, at, major + minor * Math.cos(tube), TAU * random(), minor * Math.sin(tube));
  };
}

export function tetrahedronFaces([a, b, c, d]: Point[]): Point[][] {
  return [
    [b!, c!, d!],
    [a!, c!, d!],
    [a!, b!, d!],
    [a!, b!, c!],
  ];
}

export const wrongTetrahedronSurface = (corners: Point[], restart: Restart): WritePoint =>
  sameChance(tetrahedronFaces(corners), restart);
