import Umbrella.Triangle

/-!
# Polygon (`polygon.rs`)

The Rust code cuts the polygon into triangles when it creates the shape. This cutting is **not**
proven here. The theorems start after it: their hypotheses say what the cutting must give.
-/

open MeasureTheory Set

namespace Umbrella.Polygon

variable {m : ℕ}

/-- `Polygon::inside`: the first number picks a triangle. The limits come from the areas. -/
noncomputable def inside (a b c : Fin (m + 1) → E2) : ℝ × ℝ × ℝ → E2 := fun (pick, s, t) =>
  let k := partAt (limits fun k => turn (a k) (b k) (c k)) pick
  inTriangle (a k) (b k) (c k) (s, t)

/-- `Polygon::on_surface`: the first number picks an edge. The limits come from the lengths. -/
noncomputable def onSurface (a b : Fin (m + 1) → E2) : ℝ × ℝ → E2 := fun (pick, share) =>
  let edge := partAt (limits fun k => dist (a k) (b k)) pick
  onEdge (a edge) (b edge) share

/-- `Polygon::inside` gives a uniform point in the polygon `S`, **if** the cutting is right: the
triangles turn counterclockwise and are not flat, they do not overlap, and together they are `S`.
Sets of area 0, such as shared sides, do not count. -/
theorem inside_uniform {a b c : Fin (m + 1) → E2} {S : Set E2}
    (hturn : ∀ k, 0 < turn (a k) (b k) (c k))
    (hoverlap : ∀ j k, j ≠ k →
      volume (convexHull ℝ {a j, b j, c j} ∩ convexHull ℝ {a k, b k, c k}) = 0)
    (hcover : (⋃ k, convexHull ℝ {a k, b k, c k}) =ᵐ[volume] S) :
    IsUniform volume S units3 (inside a b c) := by
  rw [← EuclideanSpace.euclideanHausdorffMeasure_eq_volume 2] at hoverlap hcover ⊢
  exact (triangles_uniform one_pos hturn (fun k => by rw [one_mul, turn_sq])
    fun j k hjk => hoverlap j k hjk).congr_set hcover

/-- `Polygon::on_surface` gives a uniform point on the boundary, **if** the edges are right: they
are not empty, and two of them never share more than one point. The Rust code checks this when it
creates the polygon. This also covers the edges of the holes. -/
theorem onSurface_uniform {a b : Fin (m + 1) → E2} (hab : ∀ k, a k ≠ b k)
    (htouch : ∀ j k, j ≠ k → (segment ℝ (a j) (b j) ∩ segment ℝ (a k) (b k)).Subsingleton) :
    IsUniform μHE[1] (⋃ k, segment ℝ (a k) (b k)) units2 (onSurface a b) :=
  edges_uniform hab htouch

end Umbrella.Polygon
