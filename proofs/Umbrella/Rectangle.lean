import Umbrella.Basic

/-! # Rectangle (`rectangle.rs`) -/

open MeasureTheory Set

namespace Umbrella.Rectangle

/-- `Rectangle::at`: places a point of the unit square, centered on 0, in the rectangle. -/
def at_ (size center : E2) (x y : ℝ) : E2 := !₂[center 0 + size 0 * x, center 1 + size 1 * y]

/-- `Rectangle::inside`. -/
noncomputable def inside (size center : E2) : ℝ × ℝ → E2 := fun (x, y) =>
  at_ size center (x - 0.5) (y - 0.5)

/-- The points of the rectangle. -/
def solid (size center : E2) : Set E2 := {p | ∀ i, |p i - center i| ≤ size i / 2}

/-- `Rectangle::inside` gives a uniform point in the rectangle. -/
theorem inside_uniform {size : E2} (hs : ∀ i, 0 < size i) (center : E2) :
    IsUniform volume (solid size center) units2 (inside size center) := by
  have h := (carries_line (center 0 - size 0 / 2) (hs 0)).prod
    (carries_line (center 1 - size 1 / 2) (hs 1))
  rw [Measure.prod_restrict] at h
  have hS : MeasurableSet (solid size center) := by
    simp only [solid, ofPred_forall]
    exact .iInter fun i => measurableSet_le (by fun_prop) (by fun_prop)
  have h2 := (Carries.of_measurePreserving point2_preserving).restrict hS
  refine ((h2.congr_source ?_).comp h).isUniform.congr_fun ?_
  · rw [Measure.volume_eq_prod]
    congr 1
    ext ⟨x, y⟩
    simp only [solid, mem_preimage, mem_ofPred_eq, Fin.forall_fin_two, point2_zero, point2_one,
      abs_le, mem_prod, mem_Icc]
    constructor
    · rintro ⟨⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
    · rintro ⟨⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
  · rintro ⟨x, y⟩
    ext i
    fin_cases i <;> simp [inside, at_] <;> ring

end Umbrella.Rectangle
