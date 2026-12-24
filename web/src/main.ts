import { PointMaker } from "./maker.ts";
import { POLYGONS } from "./polygons.ts";
import { canSlice, findShape, SHAPES, startValues, type Field, type Shape } from "./shapes.ts";
import { usualSize, type Fills } from "./size.ts";
import {
  LARGEST_SIZE,
  readState,
  SMALLEST_SIZE,
  usualPoints,
  writeState,
  type State,
} from "./state.ts";
import { Viewer, type Cloud } from "./viewer.ts";
import type { Answer } from "./worker.ts";

const LESSONS = "https://github.com/AymericFerreira/ubiquitous-umbrella/blob/master/doc/";
/** The slider goes from 10 to 10 million. The box next to it takes any number. */
const SLIDER = { low: 1, high: 7 };
/** Above this many points in total, some browsers refuse, so ask first. */
const ASK_ABOVE = 5_000_000;

const element = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;
const input = (id: string) => element<HTMLInputElement>(id);
const button = (id: string) => element<HTMLButtonElement>(id);
const select = (id: string) => element<HTMLSelectElement>(id);

const shapeBox = select("shape");
const methodBox = select("method");
const parts = document.querySelectorAll<HTMLInputElement>("input[name=part]");
const cover = element("cover");
const anyway = button("anyway");

const format = (value: number): string => value.toLocaleString("en-US");
const show = (node: HTMLElement, text: string): void => {
  node.textContent = text;
  node.hidden = text === "";
};

let { state, problems } = readState(location.hash);
/** True when the reader said yes to a very large number of points. */
let isLargeFine = false;
let viewer: Viewer | null = null;
let waiting = 0;

const pointCount = (): number => state.points ?? usualPoints(state.shape, state.part);
const methods = () => state.shape.wrong[state.part];
const method = () => (state.compare ? methods()[state.method] : undefined);
const isSliced = (): boolean => state.slice && canSlice(state.shape, state.part);

function fills(): Fills {
  const { shape, part } = state;
  if (shape.isFlat) return part === "surface" ? "line" : "area";
  // Only the points near the surface, or in the slice, are easy to see.
  return part === "surface" || isSliced() ? "area" : "volume";
}

/** Point size for a view with this smallest side, in pixels. */
function pointSize(side: number): number {
  // A slice shows about this part of the points.
  const seen = isSliced() ? 0.08 : 1;
  return state.size ?? usualSize(fills(), pointCount() * seen, side);
}

// Points

const maker = new PointMaker(receive);

function makePoints(): void {
  clearTimeout(waiting);
  show(element("error"), "");
  const count = pointCount();
  const total = count * (method() ? 2 : 1);
  if (total > ASK_ABOVE && total <= 1e12 && !isLargeFine) {
    maker.cancel();
    viewer?.clear();
    const megabytes = Math.ceil((total * state.shape.dimensions * 4) / 1e6);
    show(
      cover,
      `${format(total)} points need ${format(megabytes)} MB on the graphics card, and up to 3 times more to make them. Your browser may refuse or become slow.`,
    );
    anyway.hidden = false;
    setReady(true);
    return;
  }
  anyway.hidden = true;
  setReady(false);
  // For a short wait, a message would only flash.
  waiting = window.setTimeout(() => show(cover, `Making ${format(total)} points...`), 250);
  maker.order({
    shape: state.shape.id,
    part: state.part,
    values: state.values,
    points: count,
    seed: state.seed,
    method: method() ? state.method : null,
  });
}

function receive(answer: Answer): void {
  clearTimeout(waiting);
  setReady(true);
  if ("error" in answer) {
    fail(answer.error);
    return;
  }
  show(cover, "");
  const { shape, values } = state;
  const clouds: Cloud[] = [{ coordinates: answer.right, color: "--right" }];
  if (answer.wrong) clouds.unshift({ coordinates: answer.wrong, color: "--wrong" });
  const isShown = viewer?.show(clouds, {
    dimensions: shape.dimensions,
    hasDepth: !shape.isFlat,
    extent: shape.extent(values),
    lines: shape.lines(values),
    view: shape.view,
    slice: shape.slice,
  });
  element("stage").classList.toggle("compare", clouds.length > 1);
  if (isShown === false) {
    fail("The graphics card has not enough memory for so many points.");
    return;
  }
  const count = format(pointCount());
  element("facts").textContent =
    clouds.length > 1
      ? `${count} points in each picture.`
      : `${count} ${pointCount() === 1 ? "point" : "points"}, made in ${format(Math.ceil(answer.milliseconds))} ms.`;
}

/** Shows a problem, without old points that do not match the settings. */
function fail(message: string): void {
  viewer?.clear();
  element("facts").textContent = "";
  show(cover, "No points to show.");
  show(element("error"), message);
}

/** Tells the tests that the picture matches the settings. */
function setReady(isReady: boolean): void {
  element("stage").setAttribute("aria-busy", String(!isReady));
}

// Controls

function option(value: string, text: string): HTMLOptionElement {
  return new Option(text, value);
}

for (const dimensions of [2, 3]) {
  const group = document.createElement("optgroup");
  group.label = `In ${dimensions}D`;
  for (const shape of SHAPES) {
    if (shape.dimensions === dimensions) group.append(option(shape.id, shape.name));
  }
  shapeBox.append(group);
}

function fieldInput(field: Field, index: number, name?: string): HTMLInputElement {
  const box = document.createElement("input");
  box.type = "number";
  box.step = "any";
  box.id = `${field.key}-${index}`;
  box.value = String(state.values[field.key]![index]);
  if (name) box.setAttribute("aria-label", `${field.label}, ${name}`);
  box.addEventListener("input", () => {
    state.values[field.key]![index] = box.value.trim() === "" ? NaN : Number(box.value);
    changeSoon();
  });
  return box;
}

/** Builds the boxes for the parameters of the shape. */
function buildFields(): void {
  const all = state.shape.fields.map((field) => {
    if (field.names) {
      const group = document.createElement("fieldset");
      group.className = "field";
      const legend = document.createElement("legend");
      legend.textContent = field.label;
      const numbers = document.createElement("div");
      numbers.className = "numbers";
      field.names.forEach((name, i) => {
        const label = document.createElement("label");
        label.append(name, fieldInput(field, i, name));
        numbers.append(label);
      });
      group.append(legend, numbers);
      return group;
    }
    const block = document.createElement("div");
    block.className = "field";
    const label = document.createElement("label");
    label.textContent = field.label;
    label.htmlFor = `${field.key}-0`;
    if (!field.isPolygon) {
      block.append(label, fieldInput(field, 0));
      return block;
    }
    const list = document.createElement("select");
    list.id = label.htmlFor;
    list.append(...POLYGONS.map(({ name }, i) => option(String(i), name)));
    list.value = String(state.values[field.key]![0]);
    list.addEventListener("change", () => {
      state.values[field.key] = [Number(list.value)];
      change();
    });
    block.append(label, list);
    return block;
  });
  element("fields").replaceChildren(...all);
}

/** Makes every control and every text match the state. */
function refresh(): void {
  const { shape, part } = state;
  shapeBox.value = shape.id;
  for (const box of parts) box.checked = box.value === part;
  element("surface-name").textContent = shape.isFlat ? "On the outline" : "On the surface";

  const count = pointCount();
  const points = input("points");
  if (document.activeElement !== points) points.value = String(count);
  const slider = input("points-slider");
  slider.value = String(Math.log10(Math.max(count || 1, 1)));
  slider.setAttribute("aria-valuetext", `${format(count)} points`);
  button("points-usual").hidden = state.points === null;
  const seed = input("seed");
  if (document.activeElement !== seed) seed.value = String(state.seed);

  const list = methods();
  if (state.method >= list.length) state.method = 0;
  input("compare").checked = state.compare;
  element("method-field").hidden = !state.compare || list.length < 2;
  methodBox.replaceChildren(...list.map(({ title }, i) => option(String(i), title)));
  methodBox.value = String(state.method);
  show(
    element("nothing-wrong"),
    state.compare && list.length === 0
      ? `${shape.nothingWrong} Choose "On the surface" to see a common mistake.`
      : "",
  );

  const wrong = method();
  // A word and a sign, so the color is not needed.
  show(element("wrong-title"), wrong ? `✗ Wrong: ${wrong.title}` : "");
  show(element("right-title"), wrong ? `✓ Right: ${wrong.right}` : "");
  let why = "";
  if (wrong) {
    let isRight = false;
    try {
      isRight = wrong.isRight?.(state.values) ?? false;
    } catch {
      // Bad corners. The core gives the message.
    }
    why = isRight
      ? `Here both pictures are right, because ${wrong.rightBecause}. Change the shape to see the mistake.`
      : `Why it is wrong: ${wrong.why}`;
  }
  show(element("why"), why);
  const lesson = element<HTMLAnchorElement>("lesson");
  lesson.href = LESSONS + shape.lesson;
  lesson.textContent = `Read the ${shape.lesson.replace(".md", "").toLowerCase()} lesson`;

  element("slice-field").hidden = !canSlice(shape, part);
  input("slice").checked = state.slice;
  button("size-usual").hidden = state.size === null;
  const isFlat = shape.dimensions === 2;
  const place = part === "interior" ? "inside" : shape.isFlat ? "on the outline of" : "on";
  element("canvas").setAttribute(
    "aria-label",
    `${format(count)} points ${place} this shape: ${shape.name}` +
      (wrong ? ". Wrong points on the left, right points on the right" : ""),
  );
  element("help").textContent = helpText(isFlat);
  refreshSize();
}

function helpText(isFlat: boolean): string {
  if (matchMedia("(pointer: coarse)").matches) {
    return isFlat
      ? "One finger moves the shape. Two fingers zoom."
      : "One finger turns the shape. Two fingers zoom and move it.";
  }
  return isFlat
    ? "Drag to move, scroll to zoom. Keys on the picture: arrows, + and -, 0 to reset."
    : "Drag to turn, scroll to zoom, right-drag to move. Keys on the picture: arrows, Shift + arrows, + and -, 0 to reset.";
}

function refreshSize(): void {
  const { clientWidth, clientHeight } = element("canvas");
  const size = pointSize(Math.min(clientWidth / (method() ? 2 : 1), clientHeight));
  const slider = input("size");
  slider.value = String(Math.log2(size));
  const text = size.toFixed(1);
  slider.setAttribute("aria-valuetext", `${text} pixels`);
  element("size-value").textContent = `${text} px`;
  viewer?.setLook({ size: pointSize, slice: isSliced() });
}

// Changes

let saving = 0;
/** Writes the address. Browsers refuse too many changes in a short time. */
function save(): void {
  clearTimeout(saving);
  saving = window.setTimeout(saveNow, 250);
}

function saveNow(): void {
  clearTimeout(saving);
  if (viewer) state.camera = viewer.place;
  history.replaceState(null, "", `#${writeState(state)}`);
}

/** For a change that needs new points. */
function change(): void {
  clearTimeout(typing);
  isLargeFine = false;
  show(element("copied"), "");
  refresh();
  makePoints();
  save();
}

let typing = 0;
/** Waits for the end of the number that the reader types. */
function changeSoon(): void {
  clearTimeout(typing);
  typing = window.setTimeout(change, 300);
}

/** Goes back to the usual place of the camera. */
function resetView(): void {
  state.camera = null;
  if (viewer) viewer.place = null;
}

/** For a new shape or part: starts from a view that shows it well. */
function startShape(shape: Shape): void {
  if (shape !== state.shape) state.values = startValues(shape);
  state.shape = shape;
  state.method = 0;
  resetView();
}

shapeBox.addEventListener("change", () => {
  startShape(findShape(shapeBox.value)!);
  buildFields();
  change();
});
for (const box of parts) {
  box.addEventListener("change", () => {
    state.part = box.value as State["part"];
    // Without a slice, both pictures of a volume look the same.
    if (state.compare) state.slice = true;
    startShape(state.shape);
    change();
  });
}
input("compare").addEventListener("change", () => {
  state.compare = input("compare").checked;
  if (state.compare && !state.slice) {
    state.slice = true;
    resetView();
  }
  change();
});
methodBox.addEventListener("change", () => {
  state.method = Number(methodBox.value);
  change();
});

input("points").addEventListener("input", () => {
  const text = input("points").value.trim();
  state.points = text === "" ? NaN : Number(text);
  changeSoon();
});
const slider = input("points-slider");
slider.min = String(SLIDER.low);
slider.max = String(SLIDER.high);
slider.addEventListener("input", () => {
  // Two digits are enough, and the numbers are easier to read.
  state.points = Number((10 ** Number(slider.value)).toPrecision(2));
  refresh();
  changeSoon();
});
button("points-usual").addEventListener("click", () => {
  state.points = null;
  change();
  input("points").focus();
});
input("seed").addEventListener("input", () => {
  const text = input("seed").value.trim();
  state.seed = text === "" ? NaN : Number(text);
  changeSoon();
});
button("new-seed").addEventListener("click", () => {
  state.seed = Math.floor(Math.random() * 1_000_000);
  change();
});
anyway.addEventListener("click", () => {
  isLargeFine = true;
  makePoints();
  element("canvas").focus();
});

const sizeSlider = input("size");
sizeSlider.min = String(Math.log2(SMALLEST_SIZE));
sizeSlider.max = String(Math.log2(LARGEST_SIZE));
sizeSlider.addEventListener("input", () => {
  state.size = Number((2 ** Number(sizeSlider.value)).toFixed(2));
  state.size = Math.min(Math.max(state.size, SMALLEST_SIZE), LARGEST_SIZE);
  button("size-usual").hidden = false;
  refreshSize();
  save();
});
button("size-usual").addEventListener("click", () => {
  state.size = null;
  button("size-usual").hidden = true;
  refreshSize();
  save();
  sizeSlider.focus();
});
input("slice").addEventListener("change", () => {
  state.slice = input("slice").checked;
  resetView();
  refreshSize();
  save();
});
button("reset").addEventListener("click", () => {
  resetView();
  save();
});
button("copy").addEventListener("click", async () => {
  saveNow();
  try {
    await navigator.clipboard.writeText(location.href);
    show(element("copied"), "Link copied.");
  } catch {
    show(element("copied"), "The browser refused. Copy the address from the address bar.");
  }
});
element("panel").addEventListener("submit", (event) => event.preventDefault());

/** Shows the state of the address. */
function open(): void {
  ({ state, problems } = readState(location.hash));
  isLargeFine = false;
  buildFields();
  refresh();
  if (viewer) viewer.place = state.camera;
  makePoints();
  if (problems.length > 0) {
    show(
      element("error"),
      `This part of the link is not valid, so the page uses its own value: ${problems.join(", ")}.`,
    );
  }
}

try {
  viewer = new Viewer(element<HTMLCanvasElement>("canvas"));
  viewer.onMove = save;
  viewer.onLost = () => show(cover, "The browser lost the graphics card. Try fewer points.");
  viewer.onBack = makePoints;
  new ResizeObserver(refreshSize).observe(element("canvas"));
  addEventListener("hashchange", open);
  open();
} catch {
  setReady(true);
  show(cover, "This page needs WebGL 2, and this browser does not have it or turned it off.");
}
