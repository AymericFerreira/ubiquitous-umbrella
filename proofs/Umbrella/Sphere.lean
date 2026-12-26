import Umbrella.CubeRoot
import Umbrella.Curved
import Umbrella.Parts
import Umbrella.Turn

/-! # Sphere (`sphere.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Sphere

/-- `Sphere::at_distance`: the point at distance `r` from the center. -/
noncomputable def atDistance (center : E3) (r height turn : ℝ) : E3 :=
  let h := 2 * height - 1
  let ring := √(1 - h * h)
  !₂[center 0 + r * ring * cosTurn turn, center 1 + r * ring * sinTurn turn, center 2 + r * h]

/-- `Sphere::inside`. -/
noncomputable def inside (radius : ℝ) (center : E3) : ℝ × ℝ × ℝ → E3 :=
  fun (share, height, turn) => atDistance center (radius * cubeRoot share) height turn

/-- The square distances to the axis and the heights of the points of the ball. -/
def Ω (radius : ℝ) : Set (ℝ × ℝ) := {p | p.1 + p.2 ^ 2 ≤ radius ^ 2}

theorem measurableSet_Ω (radius : ℝ) : MeasurableSet (Ω radius) :=
  measurableSet_le (by fun_prop) (by fun_prop)

/-- The square distance to the axis, and the height, of a point of the ball. -/
noncomputable def profile (radius : ℝ) (p : ℝ × ℝ) : ℝ × ℝ :=
  ((radius * cubeRoot p.1) ^ 2 * (1 - (2 * p.2 - 1) ^ 2), radius * cubeRoot p.1 * (2 * p.2 - 1))

theorem measurable_profile (radius : ℝ) : Measurable (profile radius) := by
  unfold profile; fun_prop

theorem image_profile {radius : ℝ} (hr : 0 < radius) :
    profile radius '' (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1) = {p | 0 < p.1 ∧ p.1 + p.2 ^ 2 < radius ^ 2} := by
  ext ⟨q, z⟩
  constructor
  · rintro ⟨⟨u, l⟩, ⟨hu, hl⟩, h⟩
    obtain ⟨ht0, ht1⟩ := cubeRoot_mem hu
    simp only [profile, Prod.mk.injEq] at h
    simp only [mem_Ioo] at hl
    simp only [mem_ofPred_eq, ← h.1, ← h.2]
    set t := cubeRoot u
    have h1 : 0 < 1 - (2 * l - 1) ^ 2 := by nlinarith
    refine ⟨by positivity, ?_⟩
    have h2 : (radius * t) ^ 2 * (1 - (2 * l - 1) ^ 2) + (radius * t * (2 * l - 1)) ^ 2
      = radius ^ 2 * t ^ 2 := by ring
    rw [h2]
    have h3 : t ^ 2 < 1 := by nlinarith
    have : 0 < radius ^ 2 := by positivity
    nlinarith
  · rintro ⟨hq, hz⟩
    simp only at hq hz
    -- `s` is the distance to the center, as a share of the radius.
    have hs : 0 < q + z ^ 2 := by positivity
    set s := √(q + z ^ 2) with hsdef
    have hs0 : 0 < s := sqrt_pos.2 hs
    have hss : s ^ 2 = q + z ^ 2 := sq_sqrt hs.le
    have hsr : s < radius := by nlinarith
    have hzs : |z| < s := by
      rw [← abs_of_pos hs0, ← sq_lt_sq]; linarith
    obtain ⟨hz1, hz2⟩ := abs_lt.1 hzs
    refine ⟨((s / radius) ^ 3, (z / s + 1) / 2), ⟨⟨by positivity, ?_⟩, ?_, ?_⟩, ?_⟩
    · exact pow_lt_one₀ (by positivity) ((div_lt_one hr).2 hsr) (by norm_num)
    · have : -1 < z / s := by rw [lt_div_iff₀ hs0]; linarith
      simp only; linarith
    · have : z / s < 1 := by rw [div_lt_one hs0]; linarith
      simp only; linarith
    · simp only [profile, cubeRoot_cube, Prod.mk.injEq]
      have h1 : radius * (s / radius) = s := by field_simp
      have h2 : 2 * ((z / s + 1) / 2) - 1 = z / s := by ring
      rw [h1, h2]
      constructor
      · field_simp; linarith
      · field_simp

/-- The square distance and the height are uniform. -/
theorem carries_profile {radius : ℝ} (hr : 0 < radius) :
    Carries (profile radius) units2 (4 / 3 * radius ^ 3)⁻¹
      (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω radius)) := by
  have h := carries_products (A := fun u => (radius * cubeRoot u) ^ 2)
    (B := fun v => 1 - (2 * v - 1) ^ 2) (C := fun u => radius * cubeRoot u) (D := fun v => 2 * v - 1)
    (a := fun u => 2 * (radius * cubeRoot u) * (radius * (1 / (3 * cubeRoot u ^ 2))))
    (b := fun v => -(2 * (2 * v - 1) * 2)) (c := fun u => radius * (1 / (3 * cubeRoot u ^ 2)))
    (d := fun _ => 2) (I := Ioo 0 1) (J := Ioo 0 1) (j := 4 / 3 * radius ^ 3) measurableSet_Ioo
    measurableSet_Ioo (measurable_profile radius) ?_ ?_ ?_ ?_ ?_ (by positivity) ?_
  · refine (h.congr_source units2_eq.symm).congr_target ?_
    refine (congrArg _ (image_profile hr)).trans (Measure.restrict_congr_set ?_)
    have h0 := ae_ne_graph (g := fun z => radius ^ 2 - z ^ 2) (by fun_prop)
    filter_upwards [h0] with p hp
    change (0 < p.1 ∧ p.1 + p.2 ^ 2 < radius ^ 2) ↔ ((0 < p.1 ∧ True) ∧ p.1 + p.2 ^ 2 ≤ radius ^ 2)
    have : p.1 + p.2 ^ 2 ≠ radius ^ 2 := fun h => hp (by linarith)
    rw [and_true, and_congr_right_iff]
    exact fun _ => ⟨le_of_lt, fun h => lt_of_le_of_ne h this⟩
  · intro u hu
    have := ((hasStrictDerivAt_cubeRoot hu.1.ne').const_mul radius).fun_pow 2
    simpa using this
  · intro v _
    have h2 : HasStrictDerivAt (fun v : ℝ => (2 * v - 1) ^ 2) (2 * (2 * v - 1) * 2) v := by
      simpa using HasStrictDerivAt.fun_pow (hasStrictDerivAt_level v) 2
    exact h2.const_sub 1
  · intro u hu
    exact (hasStrictDerivAt_cubeRoot hu.1.ne').const_mul radius
  · intro v _
    exact hasStrictDerivAt_level v
  · rintro ⟨u, v⟩ ⟨hu, hv⟩ ⟨u', v'⟩ ⟨hu', hv'⟩ h
    simp only [Prod.mk.injEq] at h
    have ht := cubeRoot_pos hu.1
    have ht' := cubeRoot_pos hu'.1
    obtain ⟨h1, h2⟩ := h
    have h3 : (radius * cubeRoot u) ^ 2 = (radius * cubeRoot u') ^ 2 := by
      have e1 : (radius * cubeRoot u) ^ 2 = (radius * cubeRoot u) ^ 2 * (1 - (2 * v - 1) ^ 2)
        + (radius * cubeRoot u * (2 * v - 1)) ^ 2 := by ring
      rw [e1, h1, h2]; ring
    have h4 := (sq_eq_sq₀ (by positivity) (by positivity)).1 h3
    have h5 : cubeRoot u = cubeRoot u' := mul_left_cancel₀ hr.ne' h4
    have h6 := cubeRoot_strictMono.injective h5
    rw [h5] at h2
    have h7 := mul_left_cancel₀ (by positivity) h2
    simp only [Prod.mk.injEq]
    exact ⟨h6, by linarith⟩
  · intro u hu v _
    have ht := cubeRoot_pos hu.1
    have : 2 * (radius * cubeRoot u) * (radius * (1 / (3 * cubeRoot u ^ 2))) * (1 - (2 * v - 1) ^ 2)
        * (radius * cubeRoot u * 2) - (radius * cubeRoot u) ^ 2 * -(2 * (2 * v - 1) * 2)
        * (radius * (1 / (3 * cubeRoot u ^ 2)) * (2 * v - 1)) = 4 / 3 * radius ^ 3 := by
      field_simp
      ring
    rw [this, abs_of_pos (by positivity)]

/-- `Sphere::inside` gives a uniform point in the ball. -/
theorem inside_uniform {radius : ℝ} (hr : 0 < radius) (center : E3) :
    IsUniform volume (Metric.closedBall center radius) units3 (inside radius center) := by
  have h := (carries_turn (measurableSet_Ω _) (carries_profile hr)).isUniform.shift center
    (measurePreserving_add_left volume center)
  have hS : {p | p - center ∈ turned (Ω radius)} = Metric.closedBall center radius := by
    ext p
    rw [Metric.mem_closedBall, dist_eq_norm, ← sq_le_sq₀ (norm_nonneg _) hr.le,
      EuclideanSpace.real_norm_sq_eq]
    simp [turned, Ω, Fin.sum_univ_three]
  rw [hS] at h
  have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ => ((p.1, p.2.1), p.2.2)) units3 (units2.prod unit) :=
    (measurePreserving_prodAssoc unit unit unit).symm
  refine IsUniform.congr_ae (h.comp_numbers e) (by unfold inside atDistance; fun_prop) ?_
  filter_upwards [ae_fst ae_unit] with p hp
  obtain ⟨share, height, turn⟩ := p
  have ht : 0 ≤ cubeRoot share := by simpa using cubeRoot_strictMono.monotone hp.1
  have : √((radius * cubeRoot share) ^ 2 * (1 - (2 * height - 1) ^ 2))
      = radius * cubeRoot share * √(1 - (2 * height - 1) * (2 * height - 1)) := by
    rw [sqrt_mul (by positivity), sqrt_sq (by positivity), sq (2 * height - 1)]
  ext i
  fin_cases i <;> simp [inside, atDistance, turnSpace, profile, this]

/-- `Sphere::on_surface`. -/
noncomputable def onSurface (radius : ℝ) (center : E3) : ℝ × ℝ → E3 :=
  fun (height, turn) => atDistance center radius height turn

/-- `Sphere::on_surface` gives a uniform point on the sphere. The size is the area. -/
theorem onSurface_uniform {radius : ℝ} (hr : 0 < radius) (center : E3) :
    IsUniform μHE[2] (Metric.sphere center radius) units2 (onSurface radius center) := by
  have h := (carries_caps hr le_rfl).isUniform.shift center (shift_preserving 2 center)
  have hS : {p | p - center ∈ caps radius 0} = Metric.sphere center radius := by
    ext p
    rw [Metric.mem_sphere, dist_eq_norm, ← sq_eq_sq₀ (norm_nonneg _) hr.le,
      EuclideanSpace.real_norm_sq_eq]
    simp [caps, Fin.sum_univ_three]
  rw [hS] at h
  refine h.congr_fun ?_
  rintro ⟨height, turn⟩
  ext i
  fin_cases i <;> simp [onSurface, atDistance, turnCurve, withSign]

end Umbrella.Sphere
