import Umbrella.Basic

/-! # Cuboid (`cuboid.rs`) -/

open MeasureTheory Set

namespace Umbrella.Cuboid

/-- `Cuboid::at`: places a point of the unit cube, centered on 0, in the cuboid. -/
def at_ (size center : E3) (x y z : ℝ) : E3 :=
  !₂[center 0 + size 0 * x, center 1 + size 1 * y, center 2 + size 2 * z]

/-- `Cuboid::inside`. -/
noncomputable def inside (size center : E3) : ℝ × ℝ × ℝ → E3 := fun (x, y, z) =>
  at_ size center (x - 0.5) (y - 0.5) (z - 0.5)

/-- The points of the cuboid. -/
def solid (size center : E3) : Set E3 := {p | ∀ i, |p i - center i| ≤ size i / 2}

/-- `Cuboid::inside` gives a uniform point in the cuboid. -/
theorem inside_uniform {size : E3} (hs : ∀ i, 0 < size i) (center : E3) :
    IsUniform volume (solid size center) units3 (inside size center) := by
  have h := (carries_line (center 0 - size 0 / 2) (hs 0)).prod
    ((carries_line (center 1 - size 1 / 2) (hs 1)).prod
      (carries_line (center 2 - size 2 / 2) (hs 2)))
  rw [Measure.prod_restrict, Measure.prod_restrict] at h
  have hS : MeasurableSet (solid size center) := by
    simp only [solid, ofPred_forall]
    exact .iInter fun i => measurableSet_le (by fun_prop) (by fun_prop)
  have h2 := (Carries.of_measurePreserving point3_preserving).restrict hS
  refine ((h2.congr_source ?_).comp h).isUniform.congr_fun ?_
  · rw [Measure.volume_eq_prod, Measure.volume_eq_prod]
    congr 1
    ext ⟨x, y, z⟩
    simp only [solid, mem_preimage, mem_ofPred_eq, Fin.forall_fin_succ, Fin.isValue, Fin.succ_zero_eq_one,
      Fin.succ_one_eq_two, point3_zero, point3_one, point3_two, abs_le, mem_prod, mem_Icc,
      IsEmpty.forall_iff, and_true]
    constructor
    · rintro ⟨⟨_, _⟩, ⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
    · rintro ⟨⟨_, _⟩, ⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
  · rintro ⟨x, y, z⟩
    ext i
    fin_cases i <;> simp [inside, at_] <;> ring

end Umbrella.Cuboid
