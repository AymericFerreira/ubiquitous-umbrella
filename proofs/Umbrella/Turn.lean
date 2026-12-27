import Umbrella.Jacobian

/-!
# Turning around an axis

A random number `v` gives the angle `2 * π * v`. In Rust, `sin_cos_turn` computes its sine and its
cosine.

The key step: when the *square* `q` of the distance to the axis is uniform, and the angle is
uniform, the point is uniform in the plane. So the square root in the Rust code is the right one.
-/

open MeasureTheory Set Real
open scoped ENNReal

namespace Umbrella

/-- The cosine of a part of a full turn. -/
noncomputable def cosTurn (v : ℝ) : ℝ := cos (2 * π * v)

/-- The sine of a part of a full turn. -/
noncomputable def sinTurn (v : ℝ) : ℝ := sin (2 * π * v)

@[fun_prop] theorem continuous_cosTurn : Continuous cosTurn := by unfold cosTurn; fun_prop

@[fun_prop] theorem continuous_sinTurn : Continuous sinTurn := by unfold sinTurn; fun_prop

@[fun_prop] theorem measurable_cosTurn : Measurable cosTurn := continuous_cosTurn.measurable

@[fun_prop] theorem measurable_sinTurn : Measurable sinTurn := continuous_sinTurn.measurable

theorem cos_sq_add_sin_sq_turn (v : ℝ) : cosTurn v ^ 2 + sinTurn v ^ 2 = 1 := cos_sq_add_sin_sq _

theorem hasStrictDerivAt_angle (v : ℝ) : HasStrictDerivAt (fun v : ℝ => 2 * π * v) (2 * π) v := by
  simpa using (hasStrictDerivAt_id v).const_mul (2 * π)

theorem hasStrictDerivAt_cosTurn (v : ℝ) : HasStrictDerivAt cosTurn (-(2 * π * sinTurn v)) v :=
  (hasStrictDerivAt_angle v).cos.congr_deriv (by unfold sinTurn; ring)

theorem hasStrictDerivAt_sinTurn (v : ℝ) : HasStrictDerivAt sinTurn (2 * π * cosTurn v) v :=
  (hasStrictDerivAt_angle v).sin.congr_deriv (by unfold cosTurn; ring)

/-- The derivative of a function of the first coordinate only. -/
theorem HasStrictDerivAt.comp_fst {f : ℝ → ℝ} {f' : ℝ} {p : ℝ × ℝ} (h : HasStrictDerivAt f f' p.1) :
    HasStrictFDerivAt (fun p : ℝ × ℝ => f p.1) (f' • ContinuousLinearMap.fst ℝ ℝ ℝ) p :=
  h.comp_hasStrictFDerivAt p hasStrictFDerivAt_fst

/-- The derivative of a function of the second coordinate only. -/
theorem HasStrictDerivAt.comp_snd {f : ℝ → ℝ} {f' : ℝ} {p : ℝ × ℝ} (h : HasStrictDerivAt f f' p.2) :
    HasStrictFDerivAt (fun p : ℝ × ℝ => f p.2) (f' • ContinuousLinearMap.snd ℝ ℝ ℝ) p :=
  h.comp_hasStrictFDerivAt p hasStrictFDerivAt_snd

/-- The distance and the angle of a point are unique. -/
theorem turn_unique {r r' v v' : ℝ} (hr : 0 < r) (hr' : 0 < r') (hv : v ∈ Ioo (0 : ℝ) 1)
    (hv' : v' ∈ Ioo (0 : ℝ) 1) (hc : r * cosTurn v = r' * cosTurn v')
    (hs : r * sinTurn v = r' * sinTurn v') : r = r' ∧ v = v' := by
  have h1 := cos_sq_add_sin_sq_turn v
  have h2 := cos_sq_add_sin_sq_turn v'
  have hsq : r ^ 2 = r' ^ 2 := by
    calc r ^ 2 = (r * cosTurn v) ^ 2 + (r * sinTurn v) ^ 2 := by linear_combination -r ^ 2 * h1
      _ = (r' * cosTurn v') ^ 2 + (r' * sinTurn v') ^ 2 := by rw [hc, hs]
      _ = r' ^ 2 := by linear_combination r' ^ 2 * h2
  have hrr : r = r' := (sq_eq_sq₀ hr.le hr'.le).1 hsq
  subst hrr
  refine ⟨rfl, ?_⟩
  have hc' := mul_left_cancel₀ hr.ne' hc
  have hs' := mul_left_cancel₀ hr.ne' hs
  have h3 : cos (2 * π * v - 2 * π * v') = 1 := by
    rw [cos_sub]
    change cosTurn v * cosTurn v' + sinTurn v * sinTurn v' = 1
    rw [hc', hs']; linear_combination h2
  have hpi := pi_pos
  have h4 := (cos_eq_one_iff_of_lt_of_lt (by nlinarith [hv.1, hv.2, hv'.1, hv'.2])
    (by nlinarith [hv.1, hv.2, hv'.1, hv'.2])).1 h3
  have : 2 * π * (v - v') = 0 := by linear_combination h4
  have := (mul_eq_zero.1 this).resolve_left (by positivity)
  linarith

/-- Each point has a distance and an angle, except on the half line where the turn starts. -/
theorem turn_exists {x y : ℝ} (h : ¬(y = 0 ∧ 0 ≤ x)) :
    ∃ v ∈ Ioo (0 : ℝ) 1, √(x ^ 2 + y ^ 2) * cosTurn v = x ∧ √(x ^ 2 + y ^ 2) * sinTurn v = y := by
  let z : ℂ := ⟨-x, -y⟩
  have hpi := pi_pos
  have h1 := Complex.neg_pi_lt_arg z
  have h2 : Complex.arg z < π := by
    refine lt_of_le_of_ne (Complex.arg_le_pi z) fun h' => h ?_
    rw [Complex.arg_eq_pi_iff] at h'
    simp only [z] at h'
    constructor <;> linarith [h'.1, h'.2]
  have hn : ‖z‖ = √(x ^ 2 + y ^ 2) := by
    rw [Complex.norm_def, Complex.normSq_mk]; congr 1; ring
  have ha : 2 * π * ((Complex.arg z + π) / (2 * π)) = Complex.arg z + π := by field_simp
  refine ⟨(Complex.arg z + π) / (2 * π), ⟨by apply div_pos <;> linarith, ?_⟩, ?_, ?_⟩
  · rw [div_lt_one (by positivity)]; linarith
  · rw [cosTurn, ha, cos_add_pi, ← hn, mul_neg, Complex.norm_mul_cos_arg]; simp [z]
  · rw [sinTurn, ha, sin_add_pi, ← hn, mul_neg, Complex.norm_mul_sin_arg]; simp [z]

/-- A square distance `q` and a part of a turn `v` give a point of the plane. -/
noncomputable def turnPlane (p : ℝ × ℝ) : ℝ × ℝ := (√p.1 * cosTurn p.2, √p.1 * sinTurn p.2)

theorem measurable_turnPlane : Measurable turnPlane := by unfold turnPlane; fun_prop

theorem unit_eq_Ioo : unit = volume.restrict (Ioo 0 1) := restrict_Ioo_eq_restrict_Ico.symm

theorem half_line_null : volume {p : ℝ × ℝ | p.2 = 0 ∧ 0 ≤ p.1} = 0 := by
  refine measure_mono_null (t := univ ×ˢ {0}) (fun p hp => ⟨trivial, hp.1⟩) ?_
  rw [Measure.volume_eq_prod, Measure.prod_prod]
  simp

/-- When `q` is uniform and the angle is uniform, the point is uniform in the plane. -/
theorem carries_turnPlane :
    Carries turnPlane ((volume.restrict (Ioi 0)).prod unit) π⁻¹ volume := by
  let U : Set (ℝ × ℝ) := Ioi 0 ×ˢ Ioo 0 1
  have hU : MeasurableSet U := measurableSet_Ioi.prod measurableSet_Ioo
  let f' : ℝ × ℝ → (ℝ × ℝ →L[ℝ] ℝ × ℝ) := fun p =>
    (√p.1 • (-(2 * π * sinTurn p.2)) • ContinuousLinearMap.snd ℝ ℝ ℝ
      + cosTurn p.2 • (1 / (2 * √p.1)) • ContinuousLinearMap.fst ℝ ℝ ℝ).prod
    (√p.1 • (2 * π * cosTurn p.2) • ContinuousLinearMap.snd ℝ ℝ ℝ
      + sinTurn p.2 • (1 / (2 * √p.1)) • ContinuousLinearMap.fst ℝ ℝ ℝ)
  have h := Carries.of_jacobian (m := (volume : Measure (ℝ × ℝ))) (f := turnPlane) (f' := f')
    (U := U) (j := π) hU measurable_turnPlane ?_ ?_ pi_pos ?_
  · refine (h.congr_source ?_).congr_target ?_
    · rw [unit_eq_Ioo, Measure.prod_restrict, Measure.volume_eq_prod]
    · have himg : turnPlane '' U = {p : ℝ × ℝ | p.2 = 0 ∧ 0 ≤ p.1}ᶜ := by
        ext ⟨x, y⟩
        constructor
        · rintro ⟨⟨q, v⟩, ⟨hq, hv⟩, h⟩ ⟨hy, hx⟩
          simp only [turnPlane, Prod.mk.injEq] at h
          simp only at hy hx
          have hq' : 0 < √q := sqrt_pos.2 hq
          have hs : sinTurn v = 0 := by
            have : √q * sinTurn v = 0 := by rw [h.2, hy]
            exact (mul_eq_zero.1 this).resolve_left hq'.ne'
          have hc : 0 ≤ cosTurn v := by
            have : 0 ≤ √q * cosTurn v := by rw [h.1]; exact hx
            exact nonneg_of_mul_nonneg_right this hq'
          have h1 := cos_sq_add_sin_sq_turn v
          have hc1 : cosTurn v = 1 := by nlinarith
          have hpi := pi_pos
          have := (cos_eq_one_iff_of_lt_of_lt (by nlinarith [hv.1]) (by nlinarith [hv.2])).1 hc1
          have := (mul_eq_zero.1 this).resolve_left (by positivity)
          exact hv.1.ne' this
        · intro hp
          obtain ⟨v, hv, h1, h2⟩ := turn_exists (x := x) (y := y) hp
          refine ⟨(x ^ 2 + y ^ 2, v), ⟨?_, hv⟩, by simp [turnPlane, h1, h2]⟩
          rcases eq_or_ne y 0 with hy | hy
          · have : x ≠ 0 := fun hx => hp ⟨hy, hx.ge⟩
            exact mem_Ioi.2 (by positivity)
          · exact mem_Ioi.2 (by positivity)
      rw [himg]
      refine Measure.restrict_eq_self_of_ae_mem ?_
      rw [ae_iff]
      simpa using half_line_null
  · rintro ⟨q, v⟩ ⟨hq, -⟩
    have h1 := HasStrictDerivAt.comp_fst (p := (q, v)) (hasStrictDerivAt_sqrt (ne_of_gt hq))
    have h2 := HasStrictDerivAt.comp_snd (p := (q, v)) (hasStrictDerivAt_cosTurn v)
    have h3 := HasStrictDerivAt.comp_snd (p := (q, v)) (hasStrictDerivAt_sinTurn v)
    exact ((h1.fun_mul h2).prodMk (h1.fun_mul h3))
  · rintro ⟨q, v⟩ ⟨hq, hv⟩ ⟨q', v'⟩ ⟨hq', hv'⟩ h
    simp only [turnPlane, Prod.mk.injEq] at h
    obtain ⟨h1, h2⟩ := turn_unique (sqrt_pos.2 hq) (sqrt_pos.2 hq') hv hv' h.1 h.2
    simp only [Prod.mk.injEq]
    exact ⟨(sqrt_inj (le_of_lt hq) (le_of_lt hq')).1 h1, h2⟩
  · rintro ⟨q, v⟩ ⟨hq, -⟩
    have hq' : √q ≠ 0 := (sqrt_pos.2 hq).ne'
    have h1 := cos_sq_add_sin_sq_turn v
    rw [det_plane]
    simp [f']
    have : cosTurn v * ((√q)⁻¹ * 2⁻¹) * (√q * (2 * π * cosTurn v))
      + √q * (2 * π * sinTurn v) * (sinTurn v * ((√q)⁻¹ * 2⁻¹)) = π := by
      field_simp
      linear_combination h1
    rw [this, abs_of_pos pi_pos]

/-- The disk or ring of the points whose square distance to 0 is in `Ω`. -/
def turnedRing (Ω : Set ℝ) : Set E2 := {p | p 0 ^ 2 + p 1 ^ 2 ∈ Ω}

/-- When a square distance is uniform in `Ω`, and the angle is uniform, the point is uniform in
the ring. -/
theorem carries_turnRing {Ω : Set ℝ} (hΩ : MeasurableSet Ω) :
    Carries (point2 ∘ turnPlane) ((volume.restrict (Ioi 0 ∩ Ω)).prod unit) π⁻¹
      (volume.restrict (turnedRing Ω)) := by
  have hm : MeasurableSet (turnedRing Ω) := by
    have : Measurable fun p : E2 => p 0 ^ 2 + p 1 ^ 2 := by fun_prop
    exact this hΩ
  have h := ((Carries.of_measurePreserving point2_preserving).comp carries_turnPlane).restrict hm
  rw [mul_one] at h
  refine h.congr_source ?_
  have e4 : (volume.restrict (Ioi (0 : ℝ) ∩ Ω)).prod unit
      = ((volume.restrict (Ioi (0 : ℝ))).prod unit).restrict (Ω ×ˢ univ) := by
    rw [← Measure.prod_restrict, Measure.restrict_univ, Measure.restrict_restrict hΩ, inter_comm]
  rw [e4]
  refine Measure.restrict_congr_set ?_
  have hae : ∀ᵐ p ∂(volume.restrict (Ioi (0 : ℝ))).prod unit, p.1 ∈ Ioi (0 : ℝ) :=
    Measure.quasiMeasurePreserving_fst.ae (ae_restrict_mem measurableSet_Ioi)
  filter_upwards [hae] with p hp
  have h1 := cos_sq_add_sin_sq_turn p.2
  have h2 : (√p.1 * cosTurn p.2) ^ 2 + (√p.1 * sinTurn p.2) ^ 2 = p.1 := by
    rw [mul_pow, mul_pow, sq_sqrt (le_of_lt hp)]; linear_combination p.1 * h1
  change (√p.1 * cosTurn p.2) ^ 2 + (√p.1 * sinTurn p.2) ^ 2 ∈ Ω ↔ p ∈ Ω ×ˢ univ
  rw [h2]
  simp

/-- The solid made by turning `Ω` around the third axis. The first coordinate of `Ω` is the
square of the distance to the axis, and the second one is the height. -/
def turned (Ω : Set (ℝ × ℝ)) : Set E3 := {p | (p 0 ^ 2 + p 1 ^ 2, p 2) ∈ Ω}

/-- A square distance, a height and a part of a turn give a point of the space. -/
noncomputable def turnSpace (p : (ℝ × ℝ) × ℝ) : E3 :=
  !₂[√p.1.1 * cosTurn p.2, √p.1.1 * sinTurn p.2, p.1.2]

theorem measurableSet_turned {Ω : Set (ℝ × ℝ)} (hΩ : MeasurableSet Ω) : MeasurableSet (turned Ω) := by
  have : Measurable fun p : E3 => (p 0 ^ 2 + p 1 ^ 2, p 2) := by fun_prop
  exact this hΩ

/-- When a square distance and a height are uniform in `Ω`, and the angle is uniform, the point
is uniform in the solid. -/
theorem carries_turnSpace {Ω : Set (ℝ × ℝ)} (hΩ : MeasurableSet Ω) :
    Carries turnSpace ((volume.restrict (Ioi 0 ×ˢ univ ∩ Ω)).prod unit) π⁻¹
      (volume.restrict (turned Ω)) := by
  -- Put the height last, turn, then put the three coordinates together.
  have e1 : MeasurePreserving (fun p : (ℝ × ℝ) × ℝ => ((p.1.1, p.2), p.1.2))
      (((volume.restrict (Ioi (0 : ℝ))).prod (volume : Measure ℝ)).prod unit)
      (((volume.restrict (Ioi (0 : ℝ))).prod unit).prod (volume : Measure ℝ)) :=
    (measurePreserving_prodAssoc _ _ _).symm.comp
      (((MeasurePreserving.id _).prod Measure.measurePreserving_swap).comp
        (measurePreserving_prodAssoc _ _ _))
  have e2 : MeasurePreserving (fun p : (ℝ × ℝ) × ℝ => point3 (p.1.1, p.1.2, p.2))
      ((volume : Measure (ℝ × ℝ)).prod (volume : Measure ℝ)) volume :=
    point3_preserving.comp (measurePreserving_prodAssoc (volume : Measure ℝ) volume volume)
  have h := (Carries.of_measurePreserving e2).comp
    ((carries_turnPlane.prod (.of_measurePreserving (.id (volume : Measure ℝ)))).comp
      (.of_measurePreserving e1))
  have h' := h.restrict (measurableSet_turned hΩ)
  have hF : (fun p : (ℝ × ℝ) × ℝ => point3 (p.1.1, p.1.2, p.2)) ∘
      (Prod.map turnPlane id ∘ fun p : (ℝ × ℝ) × ℝ => ((p.1.1, p.2), p.1.2)) = turnSpace := rfl
  rw [hF, one_mul, mul_one, mul_one] at h'
  refine h'.congr_source ?_
  have e3 : (volume.restrict (Ioi (0 : ℝ))).prod (volume : Measure ℝ)
      = volume.restrict (Ioi (0 : ℝ) ×ˢ univ) := by
    rw [Measure.volume_eq_prod, ← Measure.prod_restrict, Measure.restrict_univ]
  have hm : MeasurableSet (Ioi (0 : ℝ) ×ˢ (univ : Set ℝ)) := measurableSet_Ioi.prod .univ
  have e4 : (volume.restrict (Ioi (0 : ℝ) ×ˢ univ ∩ Ω)).prod unit
      = ((volume.restrict (Ioi (0 : ℝ) ×ˢ univ)).prod unit).restrict (Ω ×ˢ univ) := by
    rw [← Measure.prod_restrict, Measure.restrict_univ, Measure.restrict_restrict hΩ, inter_comm]
  rw [e3, e4]
  refine Measure.restrict_congr_set ?_
  have hae : ∀ᵐ p ∂(volume.restrict (Ioi (0 : ℝ) ×ˢ (univ : Set ℝ))).prod unit, 0 < p.1.1 := by
    have := (Measure.quasiMeasurePreserving_fst (μ := volume.restrict (Ioi (0 : ℝ) ×ˢ (univ : Set ℝ)))
      (ν := unit)).ae (ae_restrict_mem hm)
    filter_upwards [this] with p hp using hp.1
  filter_upwards [hae] with p hp
  have h1 := cos_sq_add_sin_sq_turn p.2
  have h2 : (√p.1.1 * cosTurn p.2) ^ 2 + (√p.1.1 * sinTurn p.2) ^ 2 = p.1.1 := by
    rw [mul_pow, mul_pow, sq_sqrt hp.le]; linear_combination p.1.1 * h1
  change ((√p.1.1 * cosTurn p.2) ^ 2 + (√p.1.1 * sinTurn p.2) ^ 2, p.1.2) ∈ Ω ↔ p ∈ Ω ×ˢ univ
  rw [h2]
  simp

/-- The way to use the last theorem: `M` gives a square distance and a height that are uniform
in `Ω`. -/
theorem carries_turn {X : Type*} [MeasurableSpace X] {P : Measure X} [SFinite P] {M : X → ℝ × ℝ}
    {c : ℝ} {Ω : Set (ℝ × ℝ)} (hΩ : MeasurableSet Ω)
    (h : Carries M P c (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω))) :
    Carries (fun p : X × ℝ => turnSpace (M p.1, p.2)) (P.prod unit) (c * π⁻¹)
      (volume.restrict (turned Ω)) := by
  have := (carries_turnSpace hΩ).comp (h.prod (.of_measurePreserving (.id unit)))
  rw [mul_one] at this
  exact this

/-- A formula with a constant Jacobian, where each coordinate is a product of a function of the
first number and a function of the second one. The lowercase letters are the derivatives. -/
theorem carries_products {A B C D a b c d : ℝ → ℝ} {I J : Set ℝ} {j : ℝ} (hI : MeasurableSet I)
    (hJ : MeasurableSet J) (hm : Measurable fun p : ℝ × ℝ => (A p.1 * B p.2, C p.1 * D p.2))
    (hA : ∀ u ∈ I, HasStrictDerivAt A (a u) u) (hB : ∀ v ∈ J, HasStrictDerivAt B (b v) v)
    (hC : ∀ u ∈ I, HasStrictDerivAt C (c u) u) (hD : ∀ v ∈ J, HasStrictDerivAt D (d v) v)
    (hi : InjOn (fun p : ℝ × ℝ => (A p.1 * B p.2, C p.1 * D p.2)) (I ×ˢ J)) (hj : 0 < j)
    (hdet : ∀ u ∈ I, ∀ v ∈ J, |a u * B v * (C u * d v) - A u * b v * (c u * D v)| = j) :
    Carries (fun p : ℝ × ℝ => (A p.1 * B p.2, C p.1 * D p.2)) (volume.restrict (I ×ˢ J)) j⁻¹
      (volume.restrict ((fun p : ℝ × ℝ => (A p.1 * B p.2, C p.1 * D p.2)) '' (I ×ˢ J))) := by
  refine Carries.of_jacobian (f' := fun p =>
    (A p.1 • b p.2 • ContinuousLinearMap.snd ℝ ℝ ℝ
      + B p.2 • a p.1 • ContinuousLinearMap.fst ℝ ℝ ℝ).prod
    (C p.1 • d p.2 • ContinuousLinearMap.snd ℝ ℝ ℝ
      + D p.2 • c p.1 • ContinuousLinearMap.fst ℝ ℝ ℝ)) (hI.prod hJ) hm ?_ hi hj ?_
  · rintro p ⟨hu, hv⟩
    exact ((HasStrictDerivAt.comp_fst (hA _ hu)).fun_mul (HasStrictDerivAt.comp_snd (hB _ hv))).prodMk
      ((HasStrictDerivAt.comp_fst (hC _ hu)).fun_mul (HasStrictDerivAt.comp_snd (hD _ hv)))
  · rintro ⟨u, v⟩ ⟨hu, hv⟩
    rw [← hdet u hu v hv, det_plane]
    simp
    congr 1
    ring

theorem hasStrictDerivAt_level (v : ℝ) : HasStrictDerivAt (fun v : ℝ => 2 * v - 1) 2 v := by
  have h : HasStrictDerivAt (fun v : ℝ => 2 * v) 2 v := by
    simpa using (hasStrictDerivAt_id v).const_mul (2 : ℝ)
  exact h.sub_const 1

theorem units2_eq : units2 = volume.restrict (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1) := by
  rw [units2, unit_eq_Ioo, Measure.prod_restrict, Measure.volume_eq_prod]

/-- A curve of the plane has no area. -/
theorem graph_null {g : ℝ → ℝ} (hg : Measurable g) : volume {p : ℝ × ℝ | p.1 = g p.2} = 0 := by
  have hm : MeasurableSet {p : ℝ × ℝ | p.1 = g p.2} := measurableSet_eq_fun (by fun_prop) (by fun_prop)
  rw [Measure.volume_eq_prod, Measure.prod_apply_symm hm]
  simp [preimage]

/-- Almost no point is on a curve. -/
theorem ae_ne_graph {g : ℝ → ℝ} (hg : Measurable g) : ∀ᵐ p : ℝ × ℝ, p.1 ≠ g p.2 := by
  rw [ae_iff]
  simpa using graph_null hg

/-- A flat line of the plane has no area. -/
theorem line_null (z : ℝ) : volume {p : ℝ × ℝ | p.2 = z} = 0 := by
  refine measure_mono_null (t := univ ×ˢ {z}) (fun p hp => ⟨trivial, hp⟩) ?_
  rw [Measure.volume_eq_prod, Measure.prod_prod]
  simp

/-- Almost no point has a given height. -/
theorem ae_ne_line (z : ℝ) : ∀ᵐ p : ℝ × ℝ, p.2 ≠ z := by
  rw [ae_iff]
  simpa using line_null z

end Umbrella
