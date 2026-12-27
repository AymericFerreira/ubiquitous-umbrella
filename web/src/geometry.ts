export type Point = readonly number[];

export const subtract = (a: Point, b: Point): number[] => a.map((v, i) => v - b[i]!);

export const distance = (a: Point, b: Point): number => Math.hypot(...subtract(a, b));

/** Area of a triangle in 2D or 3D. */
export function triangleArea(a: Point, b: Point, c: Point): number {
  const [ux, uy, uz = 0] = subtract(b, a) as [number, number, number?];
  const [vx, vy, vz = 0] = subtract(c, a) as [number, number, number?];
  return Math.hypot(uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx) / 2;
}

/** Twice the area of a 2D triangle. Negative when it turns clockwise. */
export function turn(a: Point, b: Point, c: Point): number {
  return (b[0]! - a[0]!) * (c[1]! - a[1]!) - (b[1]! - a[1]!) * (c[0]! - a[0]!);
}

/** Length of each edge of a closed outline. */
export const edgeLengths = (corners: Point[]): number[] =>
  corners.map((corner, i) => distance(corner, corners[(i + 1) % corners.length]!));

/** Tells if all the numbers are the same, except for rounding. */
export function allEqual(numbers: number[]): boolean {
  const largest = Math.max(...numbers);
  return largest - Math.min(...numbers) <= 1e-9 * largest;
}

/**
 * Cuts a polygon into triangles, with the ear clipping of the polygon lesson.
 *
 * This simple version is only for the preset polygons, which turn
 * counterclockwise. The Rust core has the version for any polygon.
 */
export function cutEars(corners: Point[]): Point[][] {
  const left = [...corners];
  const triangles: Point[][] = [];
  while (left.length > 3) {
    const at = left.findIndex((corner, i) => {
      const before = left[(i + left.length - 1) % left.length]!;
      const after = left[(i + 1) % left.length]!;
      const holds = (p: Point) =>
        p !== before &&
        p !== corner &&
        p !== after &&
        turn(before, corner, p) >= 0 &&
        turn(corner, after, p) >= 0 &&
        turn(after, before, p) >= 0;
      return turn(before, corner, after) > 0 && !left.some(holds);
    });
    if (at < 0) throw new Error("the polygon must turn counterclockwise and not cross itself");
    const before = left[(at + left.length - 1) % left.length]!;
    triangles.push([before, left[at]!, left[(at + 1) % left.length]!]);
    left.splice(at, 1);
  }
  return [...triangles, left];
}

/** The wrong cut of the polygon lesson: all the triangles start at corner 0. */
export const cutFan = (corners: Point[]): Point[][] =>
  corners.slice(1, -1).map((corner, i) => [corners[0]!, corner, corners[i + 2]!]);
