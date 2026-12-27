import type { Point } from "./geometry.ts";

/** Points on an arc, from one angle to another, in degrees. */
function arc(x: number, y: number, radius: number, from: number, to: number, steps: number) {
  return Array.from({ length: steps + 1 }, (_, i): Point => {
    const angle = ((from + ((to - from) * i) / steps) * Math.PI) / 180;
    return [x + radius * Math.cos(angle), y + radius * Math.sin(angle)];
  });
}

/** Starts at the bottom right of the canopy, then goes over the top. */
function umbrella(): Point[] {
  return [
    ...arc(0, 0, 3, 0, 180, 16),
    ...arc(-2, 0, 1, 180, 0, 6).slice(1),
    ...arc(0, 0, 1, 180, 98, 3).slice(1),
    ...arc(-0.64, -2.4, 0.5, 0, -180, 6),
    ...arc(-0.64, -2.4, 0.78, -180, 0, 8),
    ...arc(0, 0, 1, 82, 0, 3),
    ...arc(2, 0, 1, 180, 0, 6).slice(1, -1),
  ];
}

const star = Array.from({ length: 10 }, (_, i): Point => {
  const radius = i % 2 === 0 ? 3 : 1.2;
  const angle = ((90 + 36 * i) * Math.PI) / 180;
  return [radius * Math.cos(angle), radius * Math.sin(angle)];
});

/** The corners turn counterclockwise. */
export const POLYGONS: { id: string; name: string; corners: Point[] }[] = [
  {
    // The polygon of the lesson.
    id: "crown",
    name: "Crown",
    corners: [
      [0, 0],
      [6, 0],
      [6, 3],
      [3, 0.6],
      [0, 3],
    ],
  },
  {
    id: "corner",
    name: "L shape",
    corners: [
      [0, 0],
      [5, 0],
      [5, 1],
      [1.5, 1],
      [1.5, 4],
      [0, 4],
    ],
  },
  { id: "star", name: "Star", corners: star },
  { id: "umbrella", name: "Umbrella", corners: umbrella() },
  {
    id: "hexagon",
    name: "Regular hexagon",
    corners: arc(0, 0, 2, 0, 300, 5),
  },
];
