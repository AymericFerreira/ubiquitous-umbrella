/** Returns the next uniform number, from 0 (included) to 1 (excluded). */
export type Random = () => number;

/**
 * Creates a small generator (sfc32). The same seed gives the same numbers.
 *
 * Only the wrong methods use it. The right points come from the Rust core.
 */
export function createRandom(seed: number): Random {
  let a = seed >>> 0;
  let b = Math.floor(seed / 2 ** 32) >>> 0;
  let c = 0x9e3779b9;
  let count = 1;
  const next = () => {
    const sum = (a + b + count) | 0;
    count = (count + 1) | 0;
    a = b ^ (b >>> 9);
    b = (c + (c << 3)) | 0;
    c = (((c << 21) | (c >>> 11)) + sum) | 0;
    return (sum >>> 0) / 2 ** 32;
  };
  // The first numbers of close seeds look alike, so skip them.
  for (let i = 0; i < 20; i++) next();
  return next;
}
