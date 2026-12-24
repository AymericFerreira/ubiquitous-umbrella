import { POLYGONS } from "./polygons.ts";
import { findShape, PARTS, SHAPES, startValues, type Part, type Shape, type Values } from "./shapes.ts";

/** Where the camera is. All of it is relative to the size of the shape. */
export interface CameraPlace {
  /** Degrees around the z axis. */
  around: number;
  /** Degrees above the ground. */
  above: number;
  /** 1 shows the whole shape. 2 is twice as close. */
  zoom: number;
  target: [number, number, number];
}

/** Everything that a link to a view holds. */
export interface State {
  shape: Shape;
  part: Part;
  values: Values;
  /** Without a number, it depends on the shape. */
  points: number | null;
  seed: number;
  /** In pixels. Without a number, it depends on the number of points. */
  size: number | null;
  slice: boolean;
  compare: boolean;
  /** Which wrong method, from 0. */
  method: number;
  camera: CameraPlace | null;
}

export const LARGEST_SEED = Number.MAX_SAFE_INTEGER;
export const SMALLEST_SIZE = 0.2;
export const LARGEST_SIZE = 12;

export function startState(shape: Shape = findShape("sphere")!): State {
  return {
    shape,
    part: "surface",
    values: startValues(shape),
    points: null,
    seed: 42,
    size: null,
    slice: false,
    compare: false,
    method: 0,
    camera: null,
  };
}

/** The number of points that shows this part well. */
export function usualPoints(shape: Shape, part: Part): number {
  if (!shape.isFlat) return part === "interior" ? 40_000 : 10_000;
  return part === "interior" ? 3000 : 200;
}

const short = (value: number): string => String(Number(value.toFixed(4)));

/** Writes the state for the end of the address, after the "#". */
export function writeState(state: State): string {
  const words = new URLSearchParams({ shape: state.shape.id, part: state.part });
  for (const field of state.shape.fields) {
    const numbers = state.values[field.key]!;
    const text = field.isPolygon ? POLYGONS[numbers[0]!]?.id : numbers.join(",");
    words.set(field.key, text ?? "");
  }
  if (state.points !== null) words.set("points", String(state.points));
  words.set("seed", String(state.seed));
  if (state.size !== null) words.set("pointsize", short(state.size));
  if (state.slice) words.set("slice", "1");
  if (state.compare) words.set("compare", "1");
  if (state.method > 0) words.set("method", String(state.method + 1));
  if (state.camera) {
    const { around, above, zoom, target } = state.camera;
    words.set("camera", [around, above, zoom, ...target].map(short).join(","));
  }
  // Commas are safe here, and they are easier to read as they are.
  return words.toString().replaceAll("%2C", ",");
}

/** An empty text is not the number 0. */
const toNumber = (text: string | undefined): number =>
  text === undefined || text.trim() === "" ? NaN : Number(text);

const toNumbers = (text: string): number[] => text.split(",").map(toNumber);

/**
 * Reads the end of an address.
 *
 * A bad parameter stays in the state, so the page can show the message of the
 * Rust core. Other bad values are replaced, and `problems` says so.
 */
export function readState(text: string): { state: State; problems: string[] } {
  const words = new URLSearchParams(text.replace(/^#/, ""));
  const problems: string[] = [];
  const read = <T>(key: string, other: T, parse: (text: string) => T | undefined): T => {
    const word = words.get(key);
    if (word === null) return other;
    const value = parse(word);
    if (value === undefined) problems.push(key);
    return value ?? other;
  };

  const start = startState(read("shape", SHAPES.find((s) => s.id === "sphere")!, findShape));
  const { shape } = start;
  const part = read("part", start.part, (word) => PARTS.find((p) => p === word));
  const values = Object.fromEntries(
    shape.fields.map(({ key, start, isPolygon }) => [
      key,
      read(key, [...start], (word) => {
        if (isPolygon) {
          const index = POLYGONS.findIndex((p) => p.id === word);
          return index < 0 ? undefined : [index];
        }
        const numbers = toNumbers(word);
        return numbers.length === start.length ? numbers : undefined;
      }),
    ]),
  );
  const flag = (key: string) =>
    read(key, false, (word) => (word === "1" ? true : word === "0" ? false : undefined));
  return {
    state: {
      shape,
      part,
      values,
      points: read("points", start.points, toNumber),
      seed: read("seed", start.seed, toNumber),
      size: read("pointsize", start.size, (word) => {
        const size = toNumber(word);
        return size >= SMALLEST_SIZE && size <= LARGEST_SIZE ? size : undefined;
      }),
      slice: flag("slice"),
      compare: flag("compare"),
      method: read("method", 0, (word) => {
        const method = toNumber(word) - 1;
        return method === 0 || shape.wrong[part][method] ? method : undefined;
      }),
      camera: read("camera", start.camera, (word) => {
        const [around, above, zoom, x, y, z, ...rest] = toNumbers(word);
        const place = [around, above, zoom, x, y, z] as number[];
        if (rest.length > 0 || !place.every((v) => Number.isFinite(v)) || !(zoom! > 0)) {
          return undefined;
        }
        return { around: around!, above: above!, zoom: zoom!, target: [x!, y!, z!] };
      }),
    },
    problems,
  };
}
