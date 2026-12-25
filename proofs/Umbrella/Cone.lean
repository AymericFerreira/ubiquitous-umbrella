import Umbrella.CubeRoot
import Umbrella.Turn

/-! # Cone (`cone.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Cone

/-- `Cone::at`: `level` goes from -0.5 at the base to 0.5 at the tip. -/
noncomputable def at_ (height : ℝ) (center : E3) (r turn level : ℝ) : E3 :=
  !₂[center 0 + r * cosTurn turn, center 1 + r * sinTurn turn, center 2 + height * level]

/-- `Cone::inside`. -/
noncomputable def inside (radius height : ℝ) (center : E3) : ℝ × ℝ × ℝ → E3 :=
  fun (above, share, turn) =>
    let fromTip := cubeRoot above
    at_ height center (radius * fromTip * √share) turn (0.5 - fromTip)

/-- The points of the cone: above the base, and closer to the axis than the side is at this
height. -/
def solid (radius height : ℝ) (center : E3) : Set E3 :=
  {p | √((p 0 - center 0) ^ 2 + (p 1 - center 1) ^ 2) ≤ radius * (1 / 2 - (p 2 - center 2) / height)
    ∧ -(height / 2) ≤ p 2 - center 2}

/-- The square distances to the axis and the heights of the points of the cone. -/
def Ω (radius height : ℝ) : Set (ℝ × ℝ) :=
  {p | √p.1 ≤ radius * (1 / 2 - p.2 / height) ∧ -(height / 2) ≤ p.2}

theorem measurableSet_Ω (radius height : ℝ) : MeasurableSet (Ω radius height) :=
  (measurableSet_le (f := fun p : ℝ × ℝ => √p.1) (g := fun p => radius * (1 / 2 - p.2 / height))
    (by fun_prop) (by fun_prop)).inter
    (measurableSet_le (f := fun _ : ℝ × ℝ => -(height / 2)) (g := fun p => p.2)
      (by fun_prop) (by fun_prop))

/-- The square distance to the axis, and the height, of a point of the cone. -/
noncomputable def profile (radius height : ℝ) (p : ℝ × ℝ) : ℝ × ℝ :=
  ((radius * cubeRoot p.1) ^ 2 * p.2, height * (0.5 - cubeRoot p.1) * 1)

theorem image_profile {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    profile radius height '' (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)
      = {p | 0 < p.1 ∧ √p.1 < radius * (1 / 2 - p.2 / height) ∧ -(height / 2) < p.2} := by
  ext ⟨q, z⟩
  constructor
  · rintro ⟨⟨u, s⟩, ⟨hu, hs⟩, h⟩
    obtain ⟨ht0, ht1⟩ := cubeRoot_mem hu
    simp only [profile, Prod.mk.injEq] at h
    simp only [mem_Ioo] at hs
    simp only [mem_ofPred_eq, ← h.1, ← h.2]
    set t := cubeRoot u
    have hs' : √s < 1 := by rw [sqrt_lt' one_pos]; linarith
    refine ⟨mul_pos (by positivity) hs.1, ?_, ?_⟩
    · rw [sqrt_mul (by positivity), sqrt_sq (by positivity)]
      have : 1 / 2 - height * (0.5 - t) * 1 / height = t := by field_simp; ring
      rw [this]
      have : 0 < radius * t := by positivity
      nlinarith
    · nlinarith
  · rintro ⟨hq, hqz, hz⟩
    simp only at hq hqz hz
    set t := 1 / 2 - z / height with ht
    have hsq := sqrt_pos.2 hq
    have ht0 : 0 < t := by
      by_contra h'
      have : radius * t ≤ 0 := mul_nonpos_of_nonneg_of_nonpos hr.le (not_lt.1 h')
      linarith
    have ht1 : t < 1 := by
      have : -(1 / 2) < z / height := by rw [lt_div_iff₀ hh]; linarith
      linarith
    have hrt : 0 < radius * t := by positivity
    refine ⟨(t ^ 3, q / (radius * t) ^ 2),
      ⟨⟨by positivity, pow_lt_one₀ ht0.le ht1 (by norm_num)⟩, by positivity, ?_⟩, ?_⟩
    · simp only
      rw [div_lt_one (by positivity)]
      rwa [← sqrt_lt' hrt]
    · simp only [profile, cubeRoot_cube, Prod.mk.injEq]
      constructor
      · field_simp
      · rw [ht]; field_simp; ring

/-- The square distance and the height are uniform. -/
theorem carries_profile {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    Carries (profile radius height) units2 (1 / 3 * radius ^ 2 * height)⁻¹
      (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω radius height)) := by
  have h := carries_products (A := fun u => (radius * cubeRoot u) ^ 2)
    (B := fun v => v) (C := fun u => height * (0.5 - cubeRoot u)) (D := fun _ => 1)
    (a := fun u => 2 * (radius * cubeRoot u) * (radius * (1 / (3 * cubeRoot u ^ 2))))
    (b := fun _ => 1) (c := fun u => height * -(1 / (3 * cubeRoot u ^ 2)))
    (d := fun _ => 0) (I := Ioo 0 1) (J := Ioo 0 1) (j := 1 / 3 * radius ^ 2 * height)
    measurableSet_Ioo measurableSet_Ioo (by fun_prop) ?_ ?_ ?_ ?_ ?_ (by positivity) ?_
  · refine (h.congr_source units2_eq.symm).congr_target ?_
    refine (congrArg _ (image_profile hr hh)).trans (Measure.restrict_congr_set ?_)
    have h0 := ae_ne_graph (g := fun z => (radius * (1 / 2 - z / height)) ^ 2) (by fun_prop)
    have h1 := ae_ne_line (-(height / 2))
    filter_upwards [h0, h1] with p hp hp'
    change (0 < p.1 ∧ √p.1 < _ ∧ _ < p.2) ↔ ((0 < p.1 ∧ True) ∧ √p.1 ≤ _ ∧ _ ≤ p.2)
    rw [and_true, and_congr_right_iff]
    intro hq
    refine ⟨fun h => ⟨h.1.le, h.2.le⟩, fun h => ⟨lt_of_le_of_ne h.1 fun h' => hp ?_,
      lt_of_le_of_ne h.2 (Ne.symm hp')⟩⟩
    rw [← h', sq_sqrt hq.le]
  · intro u hu
    simpa using HasStrictDerivAt.fun_pow ((hasStrictDerivAt_cubeRoot hu.1.ne').const_mul radius) 2
  · exact fun v _ => hasStrictDerivAt_id v
  · exact fun u hu => ((hasStrictDerivAt_cubeRoot hu.1.ne').const_sub 0.5).const_mul height
  · exact fun v _ => hasStrictDerivAt_const v 1
  · rintro ⟨u, v⟩ ⟨hu, hv⟩ ⟨u', v'⟩ ⟨hu', hv'⟩ h
    simp only [Prod.mk.injEq, mul_one] at h
    have ht := cubeRoot_pos hu.1
    obtain ⟨h1, h2⟩ := h
    have h3 := mul_left_cancel₀ hh.ne' h2
    have h5 : cubeRoot u = cubeRoot u' := by linarith
    rw [← h5] at h1
    simp only [Prod.mk.injEq]
    exact ⟨cubeRoot_strictMono.injective h5, mul_left_cancel₀ (by positivity) h1⟩
  · intro u hu v _
    have ht := cubeRoot_pos hu.1
    have : 2 * (radius * cubeRoot u) * (radius * (1 / (3 * cubeRoot u ^ 2))) * v
        * (height * (0.5 - cubeRoot u) * 0) - (radius * cubeRoot u) ^ 2 * 1
        * (height * -(1 / (3 * cubeRoot u ^ 2)) * 1) = 1 / 3 * radius ^ 2 * height := by
      field_simp
      ring
    rw [this, abs_of_pos (by positivity)]

/-- `Cone::inside` gives a uniform point in the cone. -/
theorem inside_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform volume (solid radius height center) units3 (inside radius height center) := by
  have h := (carries_turn (measurableSet_Ω _ _) (carries_profile hr hh)).isUniform.shift center
    (measurePreserving_add_left volume center)
  have hS : {p | p - center ∈ turned (Ω radius height)} = solid radius height center := by
    ext p
    simp [turned, Ω, solid]
  rw [hS] at h
  have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ => ((p.1, p.2.1), p.2.2)) units3 (units2.prod unit) :=
    (measurePreserving_prodAssoc unit unit unit).symm
  refine IsUniform.congr_ae (h.comp_numbers e) (by unfold inside at_; fun_prop) ?_
  filter_upwards [ae_fst ae_unit] with p hp
  obtain ⟨above, share, turn⟩ := p
  have ht : 0 ≤ cubeRoot above := by simpa using cubeRoot_strictMono.monotone hp.1
  have : √((radius * cubeRoot above) ^ 2 * share) = radius * cubeRoot above * √share := by
    rw [sqrt_mul (by positivity), sqrt_sq (by positivity)]
  ext i
  fin_cases i <;> simp [inside, at_, turnSpace, profile, this]

end Umbrella.Cone
