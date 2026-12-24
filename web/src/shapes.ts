import {
  allEqual,
  cutEars,
  cutFan,
  edgeLengths,
  triangleArea,
  turn,
  type Point,
} from "./geometry.ts";
import { POLYGONS } from "./polygons.ts";
import {
  tetrahedronFaces,
  wrongCapsuleInterior,
  wrongCapsuleSurface,
  wrongConeInterior,
  wrongConeNoSlant,
  wrongConeUniformHeight,
  wrongCuboidSurface,
  wrongCylinderInterior,
  wrongCylinderNoEnds,
  wrongCylinderSameChance,
  wrongDiskInterior,
  wrongDiskSurface,
  wrongEdges,
  wrongEllipsoidSurface,
  wrongPolygonFan,
  wrongPolygonSameChance,
  wrongRectangleInterior,
  wrongSphereInterior,
  wrongSphereSurface,
  wrongTetrahedronSurface,
  wrongTorusInterior,
  wrongTorusSurface,
  wrongTriangleTowardC,
  wrongWeights,
  type Restart,
  type WritePoint,
} from "./wrong.ts";

export type Part = "interior" | "surface";
export const PARTS: Part[] = ["interior", "surface"];

/** One parameter of a shape: a number, a point, or a polygon from the list. */
export interface Field {
  /** Its name in the link. */
  key: string;
  label: string;
  /** One name per number, when there are several. */
  names?: string[];
  start: number[];
  /** The number is a place in the list of polygons. */
  isPolygon?: boolean;
}

/** The numbers of each field, by key. */
export type Values = Record<string, number[]>;

export interface WrongMethod {
  title: string;
  /** Title of the right method that repairs this mistake. */
  right: string;
  /** One sentence that says why it is wrong. */
  why: string;
  start(values: Values, restart: Restart): WritePoint;
  /** Tells if these parameters hide the mistake, and says why. */
  isRight?(values: Values): boolean;
  rightBecause?: string;
}

export interface Shape {
  id: string;
  name: string;
  dimensions: 2 | 3;
  /** The interior is an area and not a volume. */
  isFlat: boolean;
  lesson: string;
  fields: Field[];
  /** The numbers for the Rust core. The center is always 0. */
  parameters(values: Values): number[];
  /** Points that show how much space the shape takes. */
  extent(values: Values): Point[];
  /** Lines to draw: the outline or the edges. */
  lines(values: Values): Point[][];
  /** Degrees around the z axis, then degrees above the ground. */
  view: [number, number];
  /** The axis that goes through the slice. */
  slice: "y" | "z";
  wrong: Record<Part, WrongMethod[]>;
  /** Why there is nothing to compare, for a part without a wrong method. */
  nothingWrong?: string;
}

const one = (key: string, label: string, start: number): Field => ({ key, label, start: [start] });
const xy = (key: string, label: string, ...start: number[]): Field => ({
  key,
  label,
  names: ["x", "y"],
  start,
});
const xyz = (key: string, label: string, ...start: number[]): Field => ({
  key,
  label,
  names: ["x", "y", "z"],
  start,
});

const number = (values: Values, key: string): number => values[key]![0]!;
const corners = (...keys: string[]) => (values: Values): Point[] => keys.map((k) => values[k]!);
const closed = (points: Point[]): Point[] => [...points, points[0]!];

const polygon = (values: Values): Point[] =>
  // An unknown polygon gives no corners. The core then explains the problem.
  POLYGONS[number(values, "polygon")]?.corners ?? [];

/** A circle around the z axis. */
function ring(radiusX: number, radiusY = radiusX, z?: number): Point[] {
  return Array.from({ length: 96 }, (_, i) => {
    const angle = (2 * Math.PI * i) / 96;
    const flat = [radiusX * Math.cos(angle), radiusY * Math.sin(angle)];
    return z === undefined ? flat : [...flat, z];
  });
}

function stretchedSphere(a: number, b: number, c: number, lift = 0): Point[] {
  return Array.from({ length: 17 }, (_, i) => {
    const level = Math.cos((Math.PI * i) / 16);
    const width = Math.sin((Math.PI * i) / 16);
    return ring(a * width, b * width, c * level + Math.sign(level) * lift);
  }).flat();
}

function boxCorners(size: Point): Point[] {
  return [0, 1, 2, 3, 4, 5, 6, 7].map((k) => size.map((s, i) => s * (((k >> i) & 1) - 0.5)));
}

function boxEdges(size: Point): Point[][] {
  const all = boxCorners(size);
  return all.flatMap((corner, k) =>
    [1, 2, 4].filter((bit) => !(k & bit)).map((bit) => [corner, all[k | bit]!]),
  );
}

/** The wrong methods of a flat triangle, in 2D or 3D. */
const triangleWrong: Record<Part, WrongMethod[]> = {
  interior: [
    {
      title: "from the edge AB to C",
      right: "fold a parallelogram",
      why: "Half of the points go to the half near the corner C, but this small part has only one quarter of the area.",
      start: (v, restart) => wrongTriangleTowardC(corners("a", "b", "c")(v), restart),
    },
    {
      title: "weights divided by their sum",
      right: "fold a parallelogram",
      why: "Three uniform numbers are often close to each other, so the center is crowded and the corners are almost empty.",
      start: (v, restart) => wrongWeights(corners("a", "b", "c")(v), restart),
    },
  ],
  surface: [
    {
      title: "same chance for each edge",
      right: "long edges get more points",
      why: "Each edge gets one third of the points, so the short edges are too crowded.",
      start: (v, restart) => wrongEdges(corners("a", "b", "c")(v), restart),
      isRight: (v) => allEqual(edgeLengths(corners("a", "b", "c")(v))),
      rightBecause: "all the edges have the same length",
    },
  ],
};

export const SHAPES: Shape[] = [
  {
    id: "disk",
    name: "Disk",
    dimensions: 2,
    isFlat: true,
    lesson: "Disk.md",
    fields: [one("radius", "Radius", 1)],
    parameters: (v) => [number(v, "radius"), 0, 0],
    extent: (v) => ring(number(v, "radius")),
    lines: (v) => [closed(ring(number(v, "radius")))],
    view: [0, 0],
    slice: "y",
    wrong: {
      interior: [
        {
          title: "uniform distance",
          right: "square root",
          why: "Half of the points are closer to the center than half the radius, but this small disk has only one quarter of the area.",
          start: (v, restart) => wrongDiskInterior(number(v, "radius"), restart),
        },
      ],
      surface: [
        {
          title: "uniform x",
          right: "uniform angle",
          why: "The same step in x covers a longer piece of the circle at the left and right, so the points there are too far apart.",
          start: (v, restart) => wrongDiskSurface(number(v, "radius"), restart),
        },
      ],
    },
  },
  {
    id: "rectangle",
    name: "Rectangle",
    dimensions: 2,
    isFlat: true,
    lesson: "Rectangle.md",
    fields: [xy("size", "Size", 4, 1)],
    parameters: (v) => [...v.size!, 0, 0],
    extent: (v) => boxCorners(v.size!),
    lines: (v) => {
      const [a, b, c, d] = boxCorners(v.size!) as [Point, Point, Point, Point];
      return [closed([a, b, d, c])];
    },
    view: [0, 0],
    slice: "y",
    wrong: {
      interior: [
        {
          title: "same seed for x and y",
          right: "two independent numbers",
          why: "The same seed gives the same numbers again, so y always follows x and all the points are on one diagonal line.",
          start: (v, restart) => wrongRectangleInterior(v.size!, restart),
        },
      ],
      surface: [
        {
          title: "same chance for each side",
          right: "long sides get more points",
          why: "Each side gets one quarter of the points, so the short sides are too crowded.",
          start: (v, restart) => {
            const [a, b, c, d] = boxCorners(v.size!) as [Point, Point, Point, Point];
            return wrongEdges([a, b, d, c], restart);
          },
          isRight: (v) => allEqual(v.size!),
          rightBecause: "all the sides have the same length",
        },
      ],
    },
  },
  {
    id: "triangle",
    name: "Triangle",
    dimensions: 2,
    isFlat: true,
    lesson: "Triangle.md",
    fields: [xy("a", "Corner A", 0, 0), xy("b", "Corner B", 4, 0), xy("c", "Corner C", 0.5, 2)],
    parameters: (v) => corners("a", "b", "c")(v).flat(),
    extent: corners("a", "b", "c"),
    lines: (v) => [closed(corners("a", "b", "c")(v))],
    view: [0, 0],
    slice: "y",
    wrong: triangleWrong,
  },
  {
    id: "polygon",
    name: "Polygon",
    dimensions: 2,
    isFlat: true,
    lesson: "Polygon.md",
    fields: [{ key: "polygon", label: "Polygon", start: [0], isPolygon: true }],
    parameters: (v) => polygon(v).flat(),
    extent: polygon,
    lines: (v) => [closed(polygon(v))],
    view: [0, 0],
    slice: "y",
    wrong: {
      interior: [
        {
          title: "same chance for each triangle",
          right: "triangles picked by area",
          why: "Each triangle of the cut gets the same number of points, so the small triangles are too crowded.",
          start: (v, restart) => wrongPolygonSameChance(polygon(v), restart),
          isRight: (v) => allEqual(cutEars(polygon(v)).map(([a, b, c]) => turn(a!, b!, c!))),
          rightBecause: "all the triangles have the same area",
        },
        {
          title: "all the triangles start at one corner",
          right: "cut that stays inside",
          why: "This corner cannot see the whole polygon, so some triangles go outside or overlap.",
          start: (v, restart) => wrongPolygonFan(polygon(v), restart),
          isRight: (v) => cutFan(polygon(v)).every(([a, b, c]) => turn(a!, b!, c!) >= 0),
          rightBecause: "the first corner sees the whole polygon",
        },
      ],
      surface: [
        {
          title: "same chance for each edge",
          right: "long edges get more points",
          why: "Each edge gets the same number of points, so the short edges are too crowded.",
          start: (v, restart) => wrongEdges(polygon(v), restart),
          isRight: (v) => allEqual(edgeLengths(polygon(v))),
          rightBecause: "all the edges have the same length",
        },
      ],
    },
  },
  {
    id: "sphere",
    name: "Sphere",
    dimensions: 3,
    isFlat: false,
    lesson: "Sphere.md",
    fields: [one("radius", "Radius", 1)],
    parameters: (v) => [number(v, "radius"), 0, 0, 0],
    extent: (v) => stretchedSphere(number(v, "radius"), number(v, "radius"), number(v, "radius")),
    lines: () => [],
    view: [-60, 25],
    slice: "y",
    wrong: {
      interior: [
        {
          title: "uniform distance",
          right: "cube root",
          why: "Half of the points are closer to the center than half the radius, but this small ball has only 1/8 of the volume.",
          start: (v, restart) => wrongSphereInterior(number(v, "radius"), restart),
        },
      ],
      surface: [
        {
          title: "uniform angle from the pole",
          right: "uniform height",
          why: "The rings near the poles are tiny, but they get as many points as the long rings near the equator.",
          start: (v, restart) => wrongSphereSurface(number(v, "radius"), restart),
        },
      ],
    },
  },
  {
    id: "cuboid",
    name: "Cuboid",
    dimensions: 3,
    isFlat: false,
    lesson: "Cuboid.md",
    fields: [xyz("size", "Size", 4, 2, 0.6)],
    parameters: (v) => [...v.size!, 0, 0, 0],
    extent: (v) => boxCorners(v.size!),
    lines: (v) => boxEdges(v.size!),
    view: [-58, 32],
    slice: "y",
    wrong: {
      interior: [],
      surface: [
        {
          title: "same chance for each face",
          right: "large faces get more points",
          why: "Each face gets the same number of points, so the small faces are too crowded.",
          start: (v, restart) => wrongCuboidSurface(v.size!, restart),
          isRight: (v) => allEqual(v.size!),
          rightBecause: "all the faces have the same area",
        },
      ],
    },
    nothingWrong: "The formula for the inside of a cuboid has no trap.",
  },
  {
    id: "cylinder",
    name: "Cylinder",
    dimensions: 3,
    isFlat: false,
    lesson: "Cylinder.md",
    fields: [one("radius", "Radius", 1), one("height", "Height", 3)],
    parameters: (v) => [number(v, "radius"), number(v, "height"), 0, 0, 0],
    extent: (v) => {
      const top = number(v, "height") / 2;
      return [-top, top].flatMap((z) => ring(number(v, "radius"), undefined, z));
    },
    lines: () => [],
    view: [-60, 28],
    slice: "z",
    wrong: {
      interior: [
        {
          title: "uniform distance",
          right: "square root",
          why: "Half of the points are closer to the axis than half the radius, but this inner cylinder has only one quarter of the volume.",
          start: (v, restart) =>
            wrongCylinderInterior(number(v, "radius"), number(v, "height"), restart),
        },
      ],
      surface: [
        {
          title: "no points on the ends",
          right: "share by area",
          why: "The two flat ends get no points, so this is an open tube and not a closed cylinder.",
          start: (v, restart) =>
            wrongCylinderNoEnds(number(v, "radius"), number(v, "height"), restart),
        },
        {
          title: "same chance for each part",
          right: "share by area",
          why: "The side, the top and the bottom get the same number of points, but they do not have the same area.",
          start: (v, restart) =>
            wrongCylinderSameChance(number(v, "radius"), number(v, "height"), restart),
          isRight: (v) => allEqual([number(v, "radius"), 2 * number(v, "height")]),
          rightBecause: "the side and each end have the same area",
        },
      ],
    },
  },
  {
    id: "cone",
    name: "Cone",
    dimensions: 3,
    isFlat: false,
    lesson: "Cone.md",
    fields: [one("radius", "Radius", 1), one("height", "Height", 2)],
    parameters: (v) => [number(v, "radius"), number(v, "height"), 0, 0, 0],
    extent: (v) => {
      const top = number(v, "height") / 2;
      return [...ring(number(v, "radius"), undefined, -top), [0, 0, top]];
    },
    lines: () => [],
    view: [-60, 14],
    slice: "y",
    wrong: {
      interior: [
        {
          title: "uniform height",
          right: "cube root",
          why: "The upper half gets half of the points, but it has only 1/8 of the volume.",
          start: (v, restart) => wrongConeInterior(number(v, "radius"), number(v, "height"), restart),
        },
      ],
      surface: [
        {
          title: "uniform height on the side",
          right: "square root",
          why: "The short rings near the tip get as many points as the long rings near the base.",
          start: (v, restart) =>
            wrongConeUniformHeight(number(v, "radius"), number(v, "height"), restart),
        },
        {
          title: "height in place of the slant",
          right: "slant length",
          why: "The side is longer than the height of the cone, so the side gets too few points and the base too many.",
          start: (v, restart) => wrongConeNoSlant(number(v, "radius"), number(v, "height"), restart),
        },
      ],
    },
  },
  {
    id: "capsule",
    name: "Capsule",
    dimensions: 3,
    isFlat: false,
    lesson: "Capsule.md",
    fields: [one("radius", "Radius", 1), one("height", "Height", 3)],
    parameters: (v) => [number(v, "radius"), number(v, "height"), 0, 0, 0],
    extent: (v) => {
      const radius = number(v, "radius");
      return stretchedSphere(radius, radius, radius, number(v, "height") / 2);
    },
    lines: () => [],
    view: [-60, 14],
    slice: "y",
    wrong: {
      interior: [
        {
          title: "shares of the surface",
          right: "shares of the volume",
          why: "The share of each part follows its area and not its volume, so the round ends are too crowded.",
          start: (v, restart) =>
            wrongCapsuleInterior(number(v, "radius"), number(v, "height"), restart),
        },
      ],
      surface: [
        {
          title: "same chance for each part",
          right: "share by area",
          why: "The side and the two round ends get the same number of points, but they do not have the same area.",
          start: (v, restart) =>
            wrongCapsuleSurface(number(v, "radius"), number(v, "height"), restart),
          isRight: (v) => allEqual([number(v, "radius"), number(v, "height")]),
          rightBecause: "the side and each round end have the same area",
        },
      ],
    },
  },
  {
    id: "ellipsoid",
    name: "Ellipsoid",
    dimensions: 3,
    isFlat: false,
    lesson: "Ellipsoid.md",
    fields: [xyz("radii", "Radii", 4, 1, 1)],
    parameters: (v) => [...v.radii!, 0, 0, 0],
    extent: (v) => stretchedSphere(...(v.radii as [number, number, number])),
    lines: () => [],
    view: [-90, 15],
    slice: "y",
    wrong: {
      interior: [],
      surface: [
        {
          title: "stretched sphere",
          right: "keep points by area",
          why: "Stretching makes some pieces of the skin grow more than others, so the points crowd where the skin grows the least.",
          start: (v, restart) => wrongEllipsoidSurface(v.radii!, restart),
          isRight: (v) => allEqual(v.radii!),
          rightBecause: "this ellipsoid is a sphere",
        },
      ],
    },
    nothingWrong: "Stretching a ball is right for the inside of an ellipsoid. It is wrong only for the surface.",
  },
  {
    id: "torus",
    name: "Torus",
    dimensions: 3,
    isFlat: false,
    lesson: "Torus.md",
    fields: [one("major", "Major radius", 1.5), one("minor", "Minor radius", 1)],
    parameters: (v) => [number(v, "major"), number(v, "minor"), 0, 0, 0],
    extent: (v) => {
      const [major, minor] = [number(v, "major"), number(v, "minor")];
      return Array.from({ length: 16 }, (_, i) => {
        const tube = (Math.PI * i) / 8;
        return ring(major + minor * Math.cos(tube), undefined, minor * Math.sin(tube));
      }).flat();
    },
    lines: () => [],
    view: [-60, 50],
    slice: "z",
    wrong: {
      interior: [
        {
          title: "uniform disk in the tube",
          right: "mirror trick",
          why: "The points near the hole make short rings, but they get as many points as the long rings outside.",
          start: (v, restart) =>
            wrongTorusInterior(number(v, "major"), number(v, "minor"), restart),
        },
      ],
      surface: [
        {
          title: "uniform angles",
          right: "more points outside",
          why: "The inner side of the ring is shorter than the outer side, but it gets the same number of points.",
          start: (v, restart) => wrongTorusSurface(number(v, "major"), number(v, "minor"), restart),
        },
      ],
    },
  },
  {
    id: "tetrahedron",
    name: "Tetrahedron",
    dimensions: 3,
    isFlat: false,
    lesson: "Tetrahedron.md",
    fields: [
      xyz("a", "Corner A", 0, 0, 0),
      xyz("b", "Corner B", 4, 0, 0),
      xyz("c", "Corner C", 0, 3, 0),
      xyz("d", "Corner D", 0, 0, 1),
    ],
    parameters: (v) => corners("a", "b", "c", "d")(v).flat(),
    extent: corners("a", "b", "c", "d"),
    lines: (v) => {
      const [a, b, c, d] = corners("a", "b", "c", "d")(v) as [Point, Point, Point, Point];
      return [
        [a, b, c, a, d, b],
        [d, c],
      ];
    },
    view: [35, 35],
    slice: "z",
    wrong: {
      interior: [
        {
          title: "weights divided by their sum",
          right: "sorted cuts",
          why: "Four uniform numbers are often close to each other, so the center is crowded and the corners are almost empty.",
          start: (v, restart) => wrongWeights(corners("a", "b", "c", "d")(v), restart),
        },
      ],
      surface: [
        {
          title: "same chance for each face",
          right: "large faces get more points",
          why: "Each face gets one quarter of the points, so the small faces are too crowded.",
          start: (v, restart) =>
            wrongTetrahedronSurface(corners("a", "b", "c", "d")(v), restart),
          isRight: (v) =>
            allEqual(
              tetrahedronFaces(corners("a", "b", "c", "d")(v)).map(([a, b, c]) =>
                triangleArea(a!, b!, c!),
              ),
            ),
          rightBecause: "all the faces have the same area",
        },
      ],
    },
  },
  {
    id: "triangle3d",
    name: "Triangle in 3D",
    dimensions: 3,
    isFlat: true,
    lesson: "Triangle.md",
    fields: [
      xyz("a", "Corner A", 0, 0, 0),
      xyz("b", "Corner B", 4, 0, 1),
      xyz("c", "Corner C", 1, 3, 2),
    ],
    parameters: (v) => corners("a", "b", "c")(v).flat(),
    extent: corners("a", "b", "c"),
    lines: (v) => [closed(corners("a", "b", "c")(v))],
    view: [-75, 50],
    slice: "y",
    wrong: triangleWrong,
  },
];

export const findShape = (id: string): Shape | undefined => SHAPES.find((s) => s.id === id);

export const startValues = (shape: Shape): Values =>
  Object.fromEntries(shape.fields.map((field) => [field.key, [...field.start]]));

/** Only a volume has an inside that we cannot see. */
export const canSlice = (shape: Shape, part: Part): boolean =>
  !shape.isFlat && part === "interior";
