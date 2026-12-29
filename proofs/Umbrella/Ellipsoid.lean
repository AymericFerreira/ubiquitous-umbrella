import Umbrella.Sphere

/-! # Ellipsoid (`ellipsoid.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Ellipsoid

/-- `Ellipsoid::at`: stretches a point of the unit ball. -/
def at_ (radii center unit : E3) : E3 :=
  !₂[center 0 + radii 0 * unit 0, center 1 + radii 1 * unit 1, center 2 + radii 2 * unit 2]

/-- `sphere_point`: the point of the unit sphere at this height and angle. -/
noncomputable def spherePoint (height turn : ℝ) : E3 :=
  let ring := √(1 - height * height)
  !₂[ring * cosTurn turn, ring * sinTurn turn, height]

/-- `Ellipsoid::inside`. -/
noncomputable def inside (radii center : E3) : ℝ × ℝ × ℝ → E3 := fun (share, height, turn) =>
  let r := cubeRoot share
  at_ radii center (r • spherePoint (2 * height - 1) turn)

/-- The points of the ellipsoid. -/
def solid (radii center : E3) : Set E3 := {p | ∑ i, ((p i - center i) / radii i) ^ 2 ≤ 1}

theorem carries_mul {a : ℝ} (ha : 0 < a) : Carries (fun x : ℝ => a * x) volume a⁻¹ volume :=
  ⟨by fun_prop, by positivity, by rw [Real.map_volume_mul_left ha.ne', abs_inv, abs_of_pos ha]⟩

/-- Stretching along the axes multiplies all the volumes by the same number. -/
theorem carries_stretch {radii : E3} (hr : ∀ i, 0 < radii i) :
    Carries (at_ radii 0) volume ((radii 0)⁻¹ * ((radii 1)⁻¹ * (radii 2)⁻¹)) volume := by
  have h := (Carries.of_measurePreserving point3_preserving).comp
    ((carries_mul (hr 0)).prod ((carries_mul (hr 1)).prod (carries_mul (hr 2))))
  have hm : Measurable (at_ radii 0) := by unfold at_; fun_prop
  refine ⟨hm, h.nonneg.trans_eq (mul_one _), ?_⟩
  have h2 := h.map_eq
  rw [mul_one] at h2
  rw [← h2, ← point3_preserving.map_eq, Measure.map_map hm point3_preserving.measurable]
  congr 1
  funext p
  ext i
  fin_cases i <;> simp [at_]

/-- `Ellipsoid::inside` gives a uniform point in the ellipsoid. -/
theorem inside_uniform {radii : E3} (hr : ∀ i, 0 < radii i) (center : E3) :
    IsUniform volume (solid radii center) units3 (inside radii center) := by
  have hS : MeasurableSet (solid radii 0) := measurableSet_le (by fun_prop) (by fun_prop)
  have h1 := (carries_stretch hr).restrict hS
  have h2 := Sphere.inside_uniform one_pos (0 : E3)
  have hpre : at_ radii 0 ⁻¹' solid radii 0 = Metric.closedBall 0 1 := by
    ext p
    have := fun i => (hr i).ne'
    rw [Metric.mem_closedBall, dist_eq_norm, ← sq_le_sq₀ (norm_nonneg _) zero_le_one,
      EuclideanSpace.real_norm_sq_eq]
    simp [solid, at_, Fin.sum_univ_three, this]
  rw [hpre] at h1
  have h3 := (h1.comp (Carries.of_isUniform h2)).isUniform.shift center
    (measurePreserving_add_left volume center)
  have hS' : {p | p - center ∈ solid radii 0} = solid radii center := by
    ext p; simp [solid]
  rw [hS'] at h3
  refine h3.congr_fun ?_
  rintro ⟨share, height, turn⟩
  ext i
  fin_cases i <;> simp [inside, at_, Sphere.inside, Sphere.atDistance, spherePoint, mul_assoc]

end Umbrella.Ellipsoid
