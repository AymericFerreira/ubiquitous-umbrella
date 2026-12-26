import Umbrella.Flat

/-! # Triangle in the plane (`triangle.rs`) -/

open MeasureTheory Set

namespace Umbrella

/-- `turn`: twice the area of a triangle of the plane. It is negative when the vertices turn
clockwise, and 0 when they are on one line. -/
def turn (a b c : E2) : ℝ := (b 0 - a 0) * (c 1 - a 1) - (b 1 - a 1) * (c 0 - a 0)

theorem turn_sq (a b c : E2) : turn a b c ^ 2 = gram (b - a) (c - a) := by
  simp [turn, gram, Fin.sum_univ_two]; ring

namespace Triangle

/-- `Triangle::inside`. The Rust code has its own copy of the formula of `in_triangle`. -/
noncomputable def inside (a b c : E2) : ℝ × ℝ → E2 := inTriangle a b c

/-- `Triangle::on_surface`: the first number picks an edge, and the second one a place on it. -/
noncomputable def onSurface (a b c : E2) : ℝ × ℝ → E2 := fun (pick, t) =>
  let edge := partAt (limits ![dist a b, dist b c, dist c a]) pick
  onEdge (![a, b, c] edge) (![b, c, a] edge) t

/-- The outline: the three edges. -/
def outline (a b c : E2) : Set E2 := segment ℝ a b ∪ segment ℝ b c ∪ segment ℝ c a

/-- `Triangle::inside` gives a uniform point in the triangle. -/
theorem inside_uniform {a b c : E2} (h : turn a b c ≠ 0) :
    IsUniform volume (convexHull ℝ {a, b, c}) units2 (inside a b c) := by
  rw [← EuclideanSpace.euclideanHausdorffMeasure_eq_volume 2]
  exact (carries_inTriangle (abs_pos.2 h) (by rw [sq_abs, turn_sq])).isUniform

end Triangle

/-- The outline of a triangle, in the plane or in the space. -/
theorem outline_uniform {n : ℕ} {a b c : EuclideanSpace ℝ (Fin n)} (hg : 0 < gram (b - a) (c - a)) :
    IsUniform μHE[1] (segment ℝ a b ∪ segment ℝ b c ∪ segment ℝ c a) units2 (fun (pick, t) =>
      let edge := partAt (limits ![dist a b, dist b c, dist c a]) pick
      onEdge (![a, b, c] edge) (![b, c, a] edge) t) := by
  have g1 : 0 < gram (c - b) (a - b) := by rwa [gram_rotate]
  have g2 : 0 < gram (a - c) (b - c) := by rwa [gram_rotate, gram_rotate]
  have s1 := sides_share_one_point hg
  have s2 := sides_share_one_point g1
  have s3 := sides_share_one_point g2
  have hne : ∀ {x y z : EuclideanSpace ℝ (Fin n)}, 0 < gram (y - x) (z - x) → x ≠ y := by
    rintro x y z h rfl
    simp [gram] at h
  have h := edges_uniform (a := ![a, b, c]) (b := ![b, c, a]) ?_ ?_
  · have hU : (⋃ k, segment ℝ ((![a, b, c] : Fin 3 → _) k) ((![b, c, a] : Fin 3 → _) k))
        = segment ℝ a b ∪ segment ℝ b c ∪ segment ℝ c a := by
      ext x; simp [Fin.exists_fin_succ, or_assoc]
    have hL : (fun k => dist ((![a, b, c] : Fin 3 → _) k) ((![b, c, a] : Fin 3 → _) k))
        = ![dist a b, dist b c, dist c a] := by
      ext k; fin_cases k <;> rfl
    rw [hU, hL] at h
    exact h
  · intro k; fin_cases k
    exacts [hne hg, hne g1, hne g2]
  · intro j k hjk
    fin_cases j <;> fin_cases k <;> simp at hjk ⊢
    · rw [segment_symm ℝ a b, inter_comm]; exact s2
    · rw [segment_symm ℝ c a]; exact s1
    · rw [segment_symm ℝ a b]; exact s2
    · rw [segment_symm ℝ b c, inter_comm]; exact s3
    · rw [segment_symm ℝ c a, inter_comm]; exact s1
    · rw [segment_symm ℝ b c]; exact s3

/-- `Triangle::on_surface` gives a uniform point on the outline: each piece of the outline gets a
chance equal to its share of the length. -/
theorem Triangle.onSurface_uniform {a b c : E2} (h : turn a b c ≠ 0) :
    IsUniform μHE[1] (Triangle.outline a b c) units2 (Triangle.onSurface a b c) :=
  outline_uniform (by rw [← turn_sq]; positivity)

end Umbrella
