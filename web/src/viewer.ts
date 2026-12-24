import {
  BufferAttribute,
  BufferGeometry,
  Color,
  ColorManagement,
  Group,
  LineBasicMaterial,
  LineSegments,
  LinearSRGBColorSpace,
  PerspectiveCamera,
  Points,
  Scene,
  ShaderMaterial,
  Vector2,
  Vector3,
  Vector4,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { Point } from "./geometry.ts";
import type { CameraPlace } from "./state.ts";

// All the colors here are plain CSS colors, so three.js must not convert them.
ColorManagement.enabled = false;

/** Points to show in one view. */
export interface Cloud {
  /** Packed coordinates. The viewer frees them after the upload. */
  coordinates: Float32Array;
  /** The CSS variable that holds the color. */
  color: string;
}

/** The space that the points take. */
export interface Frame {
  dimensions: 2 | 3;
  /** Far points are paler. It would only confuse on a flat shape. */
  hasDepth: boolean;
  extent: Point[];
  lines: Point[][];
  /** Degrees around the z axis and above the ground. */
  view: [number, number];
  slice: "y" | "z";
}

export interface Look {
  /** Point size in pixels, for a view with this smallest side. */
  size: (side: number) => number;
  slice: boolean;
}

/** Part of the shape that a slice shows, along the axis of the slice. */
const SLICE_SHARE = 0.06;
const FIELD_OF_VIEW = 20;
const MARGIN = 1.08;
const DEGREE = Math.PI / 180;

const vertexShader = /* glsl */ `
  uniform float size;
  uniform float fade;
  uniform vec2 depths;
  uniform vec3 color;
  uniform vec3 background;
  uniform vec4 slice;
  varying vec3 tint;

  void main() {
    vec4 place = modelMatrix * vec4(position, 1.0);
    if (slice.w > 0.0 && abs(dot(place.xyz, slice.xyz)) > slice.w) {
      // Outside of the screen, so the graphics card drops it.
      gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
      gl_PointSize = 1.0;
      return;
    }
    vec4 seen = viewMatrix * place;
    gl_Position = projectionMatrix * seen;
    #ifdef ROUND
      // Room for the soft edge.
      gl_PointSize = size + 1.0;
    #else
      gl_PointSize = size;
    #endif
    // Far points are paler.
    float share = clamp((-seen.z - depths.x) / (depths.y - depths.x), 0.0, 1.0);
    tint = mix(color, background, fade * share);
  }
`;

const fragmentShader = /* glsl */ `
  uniform float size;
  uniform float opacity;
  varying vec3 tint;

  void main() {
    float cover = opacity;
    #ifdef ROUND
      float edge = (0.5 - length(gl_PointCoord - 0.5)) * (size + 1.0);
      if (edge <= 0.0) discard;
      cover *= min(edge, 1.0);
    #endif
    gl_FragColor = vec4(tint, cover);
  }
`;

/**
 * Shows one or two sets of points, side by side, with one camera for both.
 *
 * It draws only when something changes. Inside, every shape has the size 1, so
 * very large and very small shapes work too.
 */
export class Viewer {
  /** Called when the reader moved the camera. */
  onMove: () => void = () => {};
  /** Called when the browser lost the graphics card, then when it is back. */
  onLost: () => void = () => {};
  onBack: () => void = () => {};

  readonly #canvas: HTMLCanvasElement;
  readonly #renderer: WebGLRenderer;
  readonly #scene = new Scene();
  readonly #camera = new PerspectiveCamera(FIELD_OF_VIEW);
  readonly #controls: OrbitControls;
  readonly #world = new Group();
  /** One for each view. Keeping them saves the time to prepare them again. */
  readonly #materials = [newMaterial(), newMaterial()];
  readonly #lineMaterial = new LineBasicMaterial({ depthWrite: false });
  #lines: LineSegments | null = null;
  #clouds: { points: Points<BufferGeometry, ShaderMaterial>; color: string }[] = [];
  #frame: Frame | null = null;
  #fitted: Point[] = [];
  #sliceAt = new Vector4();
  #look: Look = { size: () => 2, slice: false };
  #place: CameraPlace | null = null;
  #isPlacing = false;
  #drawing = 0;

  /** Throws when the browser has no WebGL 2. */
  constructor(canvas: HTMLCanvasElement) {
    this.#canvas = canvas;
    // The points have soft edges of their own. Also, with "antialias" and
    // OpenGL on an NVIDIA card, some draws of a new program show nothing.
    this.#renderer = new WebGLRenderer({
      canvas,
      antialias: false,
      powerPreference: "high-performance",
    });
    this.#renderer.outputColorSpace = LinearSRGBColorSpace;
    this.#renderer.setScissorTest(true);
    // To sort, three.js would read all the points again. The lines come first
    // because they are added first.
    this.#renderer.sortObjects = false;
    this.#scene.add(this.#world);
    this.#camera.up.set(0, 0, 1);
    this.#controls = new OrbitControls(this.#camera, canvas);
    this.#controls.minDistance = 0.02;
    this.#controls.maxDistance = 60;
    this.#controls.addEventListener("change", () => {
      if (this.#isPlacing) return;
      this.#place = this.#readPlace();
      this.draw();
      this.onMove();
    });
    new ResizeObserver(() => this.#resize()).observe(canvas);
    matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => this.draw());
    canvas.addEventListener("keydown", (event) => this.#useKey(event));
    canvas.addEventListener("webglcontextlost", () => this.onLost());
    canvas.addEventListener("webglcontextrestored", () => this.onBack());
    this.#resize();
  }

  /** The place that the reader chose, or null for the usual place. */
  get place(): CameraPlace | null {
    return this.#place;
  }

  set place(place: CameraPlace | null) {
    this.#place = place;
    this.#moveCamera();
  }

  setLook(look: Look): void {
    this.#look = look;
    this.#moveCamera();
  }

  /**
   * Replaces the points. Returns false when the graphics card has not enough
   * memory for them.
   */
  show(clouds: Cloud[], frame: Frame): boolean {
    this.clear();
    this.#frame = frame;
    this.#fitWorld(frame);
    clouds.forEach(({ coordinates, color }, index) => {
      const place = new BufferAttribute(coordinates, frame.dimensions);
      // The graphics card has its own copy, so do not keep a second one here.
      place.onUpload(function (this: BufferAttribute) {
        (this as { array: unknown }).array = null;
      });
      const geometry = new BufferGeometry().setAttribute("position", place);
      const points = new Points(geometry, this.#materials[index]!);
      points.frustumCulled = false;
      this.#world.add(points);
      this.#clouds.push({ points, color });
    });
    this.#moveCamera();
    const gl = this.#renderer.getContext();
    while (gl.getError() !== gl.NO_ERROR && !gl.isContextLost());
    this.#drawNow();
    if (gl.getError() !== gl.OUT_OF_MEMORY) return true;
    this.clear();
    return false;
  }

  clear(): void {
    for (const { points } of this.#clouds) {
      points.geometry.dispose();
      this.#world.remove(points);
    }
    this.#clouds = [];
    this.#lines?.geometry.dispose();
    this.#lines?.removeFromParent();
    this.#lines = null;
    this.draw();
  }

  /** Draws before the next picture of the screen, once for many calls. */
  draw(): void {
    this.#drawing ||= requestAnimationFrame(() => this.#drawNow());
  }

  /** Moves the middle of the shape to 0, and gives it the size 1. */
  #fitWorld(frame: Frame): void {
    const to3 = (p: Point) => [p[0]!, p[1]!, p[2] ?? 0];
    const extent = frame.extent.map(to3);
    const low = [0, 1, 2].map((i) => extent.reduce((m, p) => Math.min(m, p[i]!), Infinity));
    const high = [0, 1, 2].map((i) => extent.reduce((m, p) => Math.max(m, p[i]!), -Infinity));
    const middle = low.map((v, i) => v / 2 + high[i]! / 2);
    const radius =
      extent.reduce((m, p) => Math.max(m, Math.hypot(...p.map((v, i) => v - middle[i]!))), 0) || 1;
    this.#world.scale.setScalar(1 / radius);
    this.#world.position.set(...(middle.map((v) => -v / radius) as [number, number, number]));
    this.#fitted = extent.map((p) => p.map((v, i) => (v - middle[i]!) / radius));

    const axis = frame.slice === "y" ? 1 : 2;
    const mean = this.#fitted.reduce((sum, p) => sum + p[axis]!, 0) / this.#fitted.length;
    const thickness = ((high[axis]! - low[axis]!) / radius) * SLICE_SHARE;
    this.#sliceAt.set(0, axis === 1 ? 1 : 0, axis === 2 ? 1 : 0, thickness / 2);
    // The shader compares with a plane through 0, so move the shape onto it.
    const shift = axis === 1 ? new Vector3(0, -mean, 0) : new Vector3(0, 0, -mean);
    this.#world.position.add(shift);
    this.#fitted = this.#fitted.map((p) => p.map((v, i) => v + shift.getComponent(i)));

    const ends = frame.lines.flatMap((line) =>
      line.slice(1).flatMap((to, i) => [...to3(line[i]!), ...to3(to)]),
    );
    if (ends.length > 0) {
      const geometry = new BufferGeometry();
      geometry.setAttribute("position", new BufferAttribute(new Float32Array(ends), 3));
      this.#lines = new LineSegments(geometry, this.#lineMaterial);
      this.#lines.frustumCulled = false;
      this.#world.add(this.#lines);
    }
  }

  /** The direction from the shape to the usual place of the camera. */
  #usualView(): [number, number] {
    const frame = this.#frame;
    if (!frame) return [0, 0];
    // A flat shape is on the ground, so look from above.
    if (frame.dimensions === 2) return [-90, 90];
    if (this.#look.slice) return frame.slice === "y" ? [-90, 0] : [-90, 90];
    return frame.view;
  }

  /** The distance that shows the whole shape from the usual place. */
  #usualDistance(): number {
    const toEye = direction(...this.#usualView());
    const [around] = this.#usualView();
    const right = direction(around + 90, 0);
    const up = new Vector3().crossVectors(toEye, right);
    const tall = Math.tan((FIELD_OF_VIEW / 2) * DEGREE);
    const wide = tall * this.#camera.aspect;
    const p = new Vector3();
    let distance = 0.1;
    for (const point of this.#fitted) {
      p.fromArray(point);
      const near = p.dot(toEye);
      distance = Math.max(
        distance,
        near + (MARGIN * Math.abs(p.dot(right))) / wide,
        near + (MARGIN * Math.abs(p.dot(up))) / tall,
      );
    }
    return distance;
  }

  #moveCamera(): void {
    const isFlat = this.#frame?.dimensions === 2;
    const [around, above] = this.#usualView();
    const place = this.#place ?? { around, above, zoom: 1, target: [0, 0, 0] as const };
    this.#isPlacing = true;
    this.#controls.enableRotate = !isFlat;
    // One finger or the left button turns a solid, and moves a flat shape.
    this.#controls.mouseButtons.LEFT = isFlat ? 2 : 0;
    this.#controls.touches.ONE = isFlat ? 1 : 0;
    this.#controls.target.set(...place.target);
    const toEye = isFlat ? direction(-90, 90) : direction(place.around, place.above);
    this.#camera.position
      .copy(toEye)
      .multiplyScalar(this.#usualDistance() / place.zoom)
      .add(this.#controls.target);
    this.#controls.update();
    this.#isPlacing = false;
    this.draw();
  }

  #readPlace(): CameraPlace {
    const { target } = this.#controls;
    return {
      around: this.#controls.getAzimuthalAngle() / DEGREE - 90,
      above: 90 - this.#controls.getPolarAngle() / DEGREE,
      zoom: this.#usualDistance() / this.#controls.getDistance(),
      target: [target.x, target.y, target.z],
    };
  }

  #useKey(event: KeyboardEvent): void {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const controls = this.#controls;
    // Like a move of the mouse: the front of the shape follows the arrow.
    const arrow = {
      ArrowLeft: [-1, 0],
      ArrowRight: [1, 0],
      ArrowUp: [0, -1],
      ArrowDown: [0, 1],
    }[event.key];
    if (arrow) {
      const [x, y] = arrow as [number, number];
      if (event.shiftKey || !controls.enableRotate) controls.pan(40 * x, 40 * y);
      else {
        controls.rotateLeft(10 * DEGREE * x);
        controls.rotateUp(10 * DEGREE * y);
      }
    } else if (event.key === "+" || event.key === "=") controls.dollyIn(1.2);
    else if (event.key === "-") controls.dollyOut(1.2);
    else if (event.key === "0") {
      this.place = null;
      this.onMove();
    } else return;
    event.preventDefault();
  }

  #resize(): void {
    const { clientWidth, clientHeight } = this.#canvas;
    if (clientWidth === 0 || clientHeight === 0) return;
    // More than 2 pixels per pixel costs time, and nobody sees it.
    this.#renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.#renderer.setSize(clientWidth, clientHeight, false);
    this.#moveCamera();
    // A new size empties the canvas, so waiting would show a flash.
    this.#drawNow();
  }

  #drawNow(): void {
    cancelAnimationFrame(this.#drawing);
    this.#drawing = 0;
    const renderer = this.#renderer;
    const { clientWidth, clientHeight } = this.#canvas;
    const views = Math.max(this.#clouds.length, 1);
    const width = clientWidth / views;
    if (this.#camera.aspect !== width / clientHeight) {
      this.#camera.aspect = width / clientHeight;
      this.#moveCamera();
      cancelAnimationFrame(this.#drawing);
      this.#drawing = 0;
    }
    const distance = this.#camera.position.length();
    this.#camera.near = Math.max(distance - 1.5, distance / 1000, 0.001);
    this.#camera.far = distance + 1.5;
    this.#camera.updateProjectionMatrix();

    const style = getComputedStyle(this.#canvas);
    const background = new Color(style.getPropertyValue("--stage").trim());
    this.#lineMaterial.color.set(style.getPropertyValue("--line").trim());
    renderer.setClearColor(background);
    renderer.setScissor(0, 0, clientWidth, clientHeight);
    renderer.setViewport(0, 0, clientWidth, clientHeight);
    renderer.clear();

    // How far the nearest and the farthest part of the shape are.
    const ahead = this.#camera.getWorldDirection(new Vector3());
    const depths = this.#fitted.map((p) =>
      new Vector3().fromArray(p).sub(this.#camera.position).dot(ahead),
    );
    const [nearest, farthest] = [Math.min(...depths), Math.max(...depths)];

    const size = this.#look.size(Math.min(width, clientHeight)) * renderer.getPixelRatio();
    const isSliced = this.#look.slice && this.#frame?.dimensions === 3;
    this.#clouds.forEach(({ points, color }, index) => {
      this.#clouds.forEach((other) => (other.points.visible = other.points === points));
      const { material } = points;
      const { uniforms } = material;
      uniforms.color!.value.set(style.getPropertyValue(color).trim());
      uniforms.background!.value.copy(background);
      uniforms.fade!.value = this.#frame?.hasDepth && !isSliced ? 0.75 : 0;
      // The graphics card divides by the difference, so it must not be 0.
      uniforms.depths!.value.set(nearest, Math.max(farthest, nearest + 0.01));
      uniforms.slice!.value.copy(this.#sliceAt);
      if (!isSliced) uniforms.slice!.value.w = 0;
      // A point cannot be smaller than one pixel. So a smaller one is paler.
      const isTiny = size < 1;
      uniforms.size!.value = Math.max(size, 1);
      uniforms.opacity!.value = isTiny ? Math.max(size * size, 0.04) : 1;
      const isRound = size > 1;
      material.transparent = isTiny || isRound;
      material.depthTest = material.depthWrite = !isTiny;
      if (isRound !== "ROUND" in material.defines || material.version === 0) {
        material.defines = isRound ? { ROUND: "" } : {};
        material.needsUpdate = true;
      }
      renderer.setViewport(index * width, 0, width, clientHeight);
      renderer.setScissor(index * width, 0, width, clientHeight);
      renderer.render(this.#scene, this.#camera);
    });
  }
}

function newMaterial(): ShaderMaterial {
  return new ShaderMaterial({
    vertexShader,
    fragmentShader,
    uniforms: {
      size: { value: 1 },
      fade: { value: 0 },
      depths: { value: new Vector2(0, 1) },
      opacity: { value: 1 },
      color: { value: new Color() },
      background: { value: new Color() },
      slice: { value: new Vector4() },
    },
  });
}

/** The direction with these angles, in degrees. */
function direction(around: number, above: number): Vector3 {
  const flat = Math.cos(above * DEGREE);
  return new Vector3(
    flat * Math.cos(around * DEGREE),
    flat * Math.sin(around * DEGREE),
    Math.sin(above * DEGREE),
  );
}
