import Umbrella.Curved
import Umbrella.Parts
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

/-- `Disk::on_surface`. -/
noncomputable def onSurface (radius : ℝ) (center : E2) : ℝ → E2 := fun turn => at_ center radius turn

/-- `Disk::on_surface` gives a uniform point on the circle. The size is the length. -/
theorem onSurface_uniform {radius : ℝ} (hr : 0 < radius) (center : E2) :
    IsUniform μHE[1] (Metric.sphere center radius) unit (onSurface radius center) := by
  have hpi := pi_pos
  have hm : Measurable (at_ 0 radius) := by unfold at_; fun_prop
  have h := curve_length (g := at_ 0 radius) (U := Ioo 0 1) (J := fun _ => 2 * π * radius)
    (a := ![fun t => radius * -(2 * π * sinTurn t), fun t => radius * (2 * π * cosTurn t)])
    isOpen_Ioo hm ?_ ?_ ?_ (fun _ _ => by positivity) continuousOn_const
  · have h1 := (Carries.of_density measurableSet_Ioo hm h (by positivity)
      (fun _ _ => rfl)).congr_source unit_eq_Ioo.symm
    have hS : at_ 0 radius '' Ioo 0 1 =ᵐ[μHE[1]] Metric.sphere (0 : E2) radius := by
      have hsub : at_ 0 radius '' Ioo 0 1 ⊆ Metric.sphere (0 : E2) radius := by
        rintro _ ⟨t, -, rfl⟩
        rw [Metric.mem_sphere, dist_eq_norm, ← sq_eq_sq₀ (norm_nonneg _) hr.le,
          EuclideanSpace.real_norm_sq_eq]
        simp [at_]
        linear_combination radius ^ 2 * cos_sq_add_sin_sq_turn t
      refine ae_eq_set.2 ⟨by rw [sdiff_eq_empty.2 hsub, measure_empty], ?_⟩
      -- Only the point at the start of the turn is missing.
      refine measure_mono_null (t := {!₂[radius, 0]}) ?_ (measure_singleton _)
      rintro p ⟨hp, hp'⟩
      rw [Metric.mem_sphere, dist_eq_norm, ← sq_eq_sq₀ (norm_nonneg _) hr.le,
        EuclideanSpace.real_norm_sq_eq] at hp
      simp only [sub_zero, Fin.sum_univ_two] at hp
      have hs : √(p 0 ^ 2 + p 1 ^ 2) = radius := by rw [hp, sqrt_sq hr.le]
      by_cases hline : p 1 = 0 ∧ 0 ≤ p 0
      · have : p 0 = radius := by rw [← hs, hline.1]; simp [sqrt_sq hline.2]
        rw [mem_singleton_iff]
        ext i
        fin_cases i <;> simp [this, hline.1]
      · obtain ⟨v, hv, h3, h4⟩ := turn_exists hline
        refine absurd ⟨v, hv, ?_⟩ hp'
        rw [hs] at h3 h4
        ext i
        fin_cases i <;> simp [at_, h3, h4]
    have h2 := (h1.isUniform.congr_set hS).shift center (shift_preserving 1 center)
    have hS' : {p | p - center ∈ Metric.sphere 0 radius} = Metric.sphere center radius := by
      ext p; simp
    rw [hS'] at h2
    refine h2.congr_fun fun turn => ?_
    ext i
    fin_cases i <;> simp [onSurface, at_]
  · intro t _ i
    fin_cases i
    · simpa [at_] using (hasStrictDerivAt_cosTurn t).const_mul radius
    · simpa [at_] using (hasStrictDerivAt_sinTurn t).const_mul radius
  · intro s hs t ht e
    have e0 := congrArg (fun p : E2 => p 0) e
    have e1 := congrArg (fun p : E2 => p 1) e
    simp only [at_] at e0 e1
    exact (turn_unique hr hr hs ht (by simpa using e0) (by simpa using e1)).2
  · intro t _
    simp only [Fin.sum_univ_two]
    simp
    linear_combination -(radius * (2 * π)) ^ 2 * cos_sq_add_sin_sq_turn t

end Umbrella.Disk
