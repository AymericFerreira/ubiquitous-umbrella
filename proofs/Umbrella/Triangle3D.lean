import Umbrella.Triangle

/-! # Flat triangle in the space (`triangle3d.rs`) -/

open MeasureTheory Set

namespace Umbrella

/-- `cross`: the cross product of two vectors. -/
def cross (p q : E3) : E3 :=
  !₂[p 1 * q 2 - p 2 * q 1, p 2 * q 0 - p 0 * q 2, p 0 * q 1 - p 1 * q 0]

/-- `triangle_area`: the area of a triangle in the space. -/
noncomputable def triangleArea (a b c : E3) : ℝ := ‖cross (b - a) (c - a)‖ / 2

theorem triangleArea_sq (a b c : E3) : (2 * triangleArea a b c) ^ 2 = gram (b - a) (c - a) := by
  have : 2 * triangleArea a b c = ‖cross (b - a) (c - a)‖ := by rw [triangleArea]; ring
  rw [this, EuclideanSpace.real_norm_sq_eq]
  simp [cross, gram, Fin.sum_univ_three]; ring

theorem gram_pos {a b c : E3} (h : triangleArea a b c ≠ 0) : 0 < gram (b - a) (c - a) := by
  rw [← triangleArea_sq]; positivity

theorem triangleArea_pos {a b c : E3} (h : triangleArea a b c ≠ 0) : 0 < triangleArea a b c :=
  lt_of_le_of_ne (by unfold triangleArea; positivity) h.symm

namespace Triangle3D

/-- `Triangle3D::inside`. -/
noncomputable def inside (a b c : E3) : ℝ × ℝ → E3 := inTriangle a b c

/-- `Triangle3D::on_surface`: the first number picks an edge, and the second one a place on it. -/
noncomputable def onSurface (a b c : E3) : ℝ × ℝ → E3 := fun (pick, share) =>
  let edge := partAt (limits ![dist a b, dist b c, dist c a]) pick
  onEdge (![a, b, c] edge) (![b, c, a] edge) share

/-- The outline: the three edges. -/
def outline (a b c : E3) : Set E3 := segment ℝ a b ∪ segment ℝ b c ∪ segment ℝ c a

/-- `Triangle3D::inside` gives a uniform point on the flat triangle. The size is the area. -/
theorem inside_uniform {a b c : E3} (h : triangleArea a b c ≠ 0) :
    IsUniform μHE[2] (convexHull ℝ {a, b, c}) units2 (inside a b c) :=
  (carries_inTriangle (mul_pos two_pos (triangleArea_pos h)) (triangleArea_sq a b c)).isUniform

/-- `Triangle3D::on_surface` gives a uniform point on the outline. The size is the length. -/
theorem onSurface_uniform {a b c : E3} (h : triangleArea a b c ≠ 0) :
    IsUniform μHE[1] (outline a b c) units2 (onSurface a b c) := outline_uniform (gram_pos h)

end Triangle3D

end Umbrella
