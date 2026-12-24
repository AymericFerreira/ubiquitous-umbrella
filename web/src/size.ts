/** What the points fill on the screen. */
export type Fills = "line" | "area" | "volume";

/**
 * Picks a point size that shows how crowded the points are: small enough to
 * leave gaps, and large enough to see. `side` is the smallest side of the view.
 */
export function usualSize(fills: Fills, points: number, side: number): number {
  const count = Math.max(points, 1);
  const size =
    fills === "line" ? (4 * side) / count : (0.45 * side) / Math.sqrt(count);
  const largest = fills === "line" ? 5 : 4;
  return Math.min(Math.max(size, fills === "volume" ? 1 : 0.5), largest);
}
