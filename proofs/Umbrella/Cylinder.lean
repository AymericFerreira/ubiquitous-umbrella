import Umbrella.Turn

/-! # Cylinder (`cylinder.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Cylinder

/-- `Cylinder::at`: `level` goes from -0.5 at the bottom to 0.5 at the top. -/
noncomputable def at_ (height : ℝ) (center : E3) (r turn level : ℝ) : E3 :=
  !₂[center 0 + r * cosTurn turn, center 1 + r * sinTurn turn, center 2 + height * level]

/-- `Cylinder::inside`. -/
noncomputable def inside (radius height : ℝ) (center : E3) : ℝ × ℝ × ℝ → E3 :=
  fun (share, turn, level) => at_ height center (radius * √share) turn (level - 0.5)

/-- The points of the cylinder. -/
def solid (radius height : ℝ) (center : E3) : Set E3 :=
  {p | (p 0 - center 0) ^ 2 + (p 1 - center 1) ^ 2 ≤ radius ^ 2 ∧ |p 2 - center 2| ≤ height / 2}

/-- The square distances to the axis and the heights of the points of the cylinder. -/
noncomputable def Ω (radius height : ℝ) : Set (ℝ × ℝ) := Iic (radius ^ 2) ×ˢ Icc (-(height / 2)) (height / 2)

theorem measurableSet_Ω (radius height : ℝ) : MeasurableSet (Ω radius height) :=
  measurableSet_Iic.prod measurableSet_Icc

theorem solid_eq (radius height : ℝ) (center : E3) :
    {p | p - center ∈ turned (Ω radius height)} = solid radius height center := by
  ext p
  simp [turned, Ω, solid, abs_le]

/-- The square distance and the height are uniform. -/
theorem carries_profile {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    Carries (fun p : ℝ × ℝ => (radius ^ 2 * p.1, height * (p.2 - 0.5))) units2
      ((radius ^ 2)⁻¹ * height⁻¹) (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω radius height)) := by
  have h := (carries_line 0 (show 0 < radius ^ 2 by positivity)).prod
    (carries_line (-(height / 2)) hh)
  refine (h.congr_target ?_).congr_fun ?_
  · rw [Ω, prod_inter_prod, univ_inter, Ioi_inter_Iic, Measure.volume_eq_prod,
      ← Measure.prod_restrict, restrict_Ioc_eq_restrict_Icc, zero_add]
    congr 3; ring
  · rintro ⟨u, v⟩
    simp only [Prod.map, Prod.mk.injEq]
    constructor <;> ring

/-- `Cylinder::inside` gives a uniform point in the cylinder. -/
theorem inside_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform volume (solid radius height center) units3 (inside radius height center) := by
  have h := (carries_turn (measurableSet_Ω _ _) (carries_profile hr hh)).isUniform.shift center
    (measurePreserving_add_left volume center)
  rw [solid_eq] at h
  -- The Rust code takes the angle before the height.
  have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ => ((p.1, p.2.2), p.2.1)) units3 (units2.prod unit) :=
    (measurePreserving_prodAssoc unit unit unit).symm.comp
      ((MeasurePreserving.id unit).prod Measure.measurePreserving_swap)
  refine (h.comp_numbers e).congr_fun ?_
  rintro ⟨share, turn, level⟩
  have : √(radius ^ 2 * share) = radius * √share := by
    rw [sqrt_mul (by positivity), sqrt_sq hr.le]
  ext i
  fin_cases i <;> simp [inside, at_, turnSpace, this]

end Umbrella.Cylinder
