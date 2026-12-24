import type { Answer, Order } from "./worker.ts";

/** Above this, a new worker is better than an old one that keeps its memory. */
const TOO_MUCH_MEMORY = 100_000_000;

/** Sends orders to the worker, one at a time. Only the last one matters. */
export class PointMaker {
  #worker: Worker | null = null;
  #isBusy = false;
  #next: Order | null = null;
  #onAnswer: (answer: Answer) => void;

  constructor(onAnswer: (answer: Answer) => void) {
    this.#onAnswer = onAnswer;
  }

  order(order: Order): void {
    this.#next = order;
    if (!this.#isBusy) this.#send();
  }

  /** Forgets the orders without an answer. */
  cancel(): void {
    this.#next = null;
    if (this.#isBusy) this.#stop();
  }

  #send(): void {
    if (!this.#worker) {
      this.#worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
      this.#worker.onmessage = ({ data }: MessageEvent<Answer>) => this.#receive(data);
      this.#worker.onerror = () =>
        this.#receive({ error: "The part of the page that makes the points stopped.", isBroken: true });
    }
    this.#isBusy = true;
    this.#worker.postMessage(this.#next);
    this.#next = null;
  }

  #receive(answer: Answer): void {
    this.#isBusy = false;
    if ("error" in answer ? answer.isBroken : answer.memory > TOO_MUCH_MEMORY) this.#stop();
    if (this.#next) this.#send();
    else this.#onAnswer(answer);
  }

  #stop(): void {
    this.#worker?.terminate();
    this.#worker = null;
    this.#isBusy = false;
  }
}
