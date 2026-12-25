import Umbrella.Turn

/-! # Disk (`disk.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Disk

/-- `Disk::at`: the point at distance `r` from the center, after a part of a turn. -/
noncomputable def at_ (center : E2) (r turn : ℝ) : E2 :=
  !₂[center 0 + r * cosTurn turn, center 1 + r * sinTurn turn]

/-- `Disk::inside`. -/
noncomputable def inside (radius : ℝ) (center : E2) : ℝ × ℝ → E2 := fun (share, turn) =>
  at_ center (radius * √share) turn

/-- `Disk::inside` gives a uniform point in the disk. -/
theorem inside_uniform {radius : ℝ} (hr : 0 < radius) (center : E2) :
    IsUniform volume (Metric.closedBall center radius) units2 (inside radius center) := by
  have h1 := (carries_line 0 (show 0 < radius ^ 2 by positivity)).prod (.of_measurePreserving (.id unit))
  have h2 := carries_turnRing (Ω := Iic (radius ^ 2)) measurableSet_Iic
  have e : volume.restrict (Ioi 0 ∩ Iic (radius ^ 2)) = volume.restrict (Icc 0 (0 + radius ^ 2)) := by
    rw [zero_add, Ioi_inter_Iic, restrict_Ioc_eq_restrict_Icc]
  rw [e] at h2
  have h := (h2.comp h1).isUniform.shift center (measurePreserving_add_left volume center)
  have hS : {p | p - center ∈ turnedRing (Iic (radius ^ 2))} = Metric.closedBall center radius := by
    ext p
    rw [Metric.mem_closedBall, dist_eq_norm, ← sq_le_sq₀ (norm_nonneg _) hr.le,
      EuclideanSpace.real_norm_sq_eq]
    simp [turnedRing]
  rw [hS] at h
  refine h.congr_fun ?_
  rintro ⟨share, turn⟩
  have : √(radius ^ 2 * share) = radius * √share := by
    rw [sqrt_mul (by positivity), sqrt_sq hr.le]
  ext i
  fin_cases i <;> simp [inside, at_, turnPlane, this]

end Umbrella.Disk
