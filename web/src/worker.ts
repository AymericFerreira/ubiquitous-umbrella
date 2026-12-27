/** Makes the points away from the page, so the page does not freeze. */
import init, { samplePoints } from "../wasm/umbrella_wasm.js";
import { createRandom } from "./random.ts";
import { findShape, type Part, type Values } from "./shapes.ts";

export interface Order {
  shape: string;
  part: Part;
  values: Values;
  points: number;
  seed: number;
  /** Also makes the points of this wrong method. */
  method: number | null;
}

export type Answer =
  | { right: Float32Array; wrong: Float32Array | null; milliseconds: number; memory: number }
  /** `isBroken` means that this worker cannot be used again. */
  | { error: string; isBroken: boolean };

const ready = init();

async function make(order: Order): Promise<Answer> {
  let wasm;
  try {
    wasm = await ready;
  } catch {
    return { error: "The page could not load its WebAssembly file.", isBroken: true };
  }
  const start = performance.now();
  const shape = findShape(order.shape)!;
  let right: Float32Array;
  try {
    right = samplePoints(
      shape.id,
      Float64Array.from(shape.parameters(order.values)),
      order.part === "surface",
      order.points,
      order.seed,
    );
  } catch (error) {
    // The core gives a normal Error for a bad value. The browser gives other
    // kinds, such as a RangeError, when the memory is full.
    if (error instanceof Error && error.constructor === Error) {
      return { error: `${error.message[0]!.toUpperCase()}${error.message.slice(1)}.`, isBroken: false };
    }
    return { error: "This browser has not enough memory for so many points.", isBroken: true };
  }
  const method = order.method === null ? undefined : shape.wrong[order.part][order.method];
  let wrong: Float32Array | null = null;
  if (method) {
    try {
      wrong = new Float32Array(right.length);
    } catch {
      return { error: "This browser has not enough memory for so many points.", isBroken: true };
    }
    const write = method.start(order.values, () => createRandom(order.seed));
    for (let at = 0; at < wrong.length; at += shape.dimensions) write(wrong, at);
  }
  return {
    right,
    wrong,
    milliseconds: performance.now() - start,
    memory: wasm.memory.buffer.byteLength,
  };
}

addEventListener("message", async (event: MessageEvent<Order>) => {
  const answer = await make(event.data);
  const lists = "right" in answer ? [answer.right, answer.wrong] : [];
  // Moves the lists to the page, without a copy.
  const transfer = lists.flatMap((list) => (list ? [list.buffer as ArrayBuffer] : []));
  postMessage(answer, { transfer });
});
