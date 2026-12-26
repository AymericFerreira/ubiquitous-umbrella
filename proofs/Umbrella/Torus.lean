import Umbrella.Curved
import Umbrella.Disk

/-! # Torus (`torus.rs`) -/

open MeasureTheory Set Real
open scoped ENNReal

namespace Umbrella

/-! ## Moving some points to their mirror place -/

/-- Keeps the point `x` when `2 * m - 1 < w x`, and moves it to its mirror place if not. -/
noncomputable def flip {X : Type*} (w : X → ℝ) (σ : X → X) (p : X × ℝ) : X :=
  if 2 * p.2 - 1 < w p.1 then p.1 else σ p.1

theorem unit_below {a : ℝ} (h2 : a ≤ 1) :
    unit {m | 2 * m - 1 < a} = ENNReal.ofReal ((1 + a) / 2) := by
  have hm : MeasurableSet {m : ℝ | 2 * m - 1 < a} := measurableSet_lt (by fun_prop) (by fun_prop)
  have : {m : ℝ | 2 * m - 1 < a} ∩ Ico 0 1 = Ico 0 ((1 + a) / 2) := by
    ext m
    simp only [mem_inter_iff, mem_ofPred_eq, mem_Ico]
    constructor
    · rintro ⟨h, h3, h4⟩; exact ⟨h3, by linarith⟩
    · rintro ⟨h3, h4⟩; exact ⟨by linarith, h3, by linarith⟩
  rw [unit, Measure.restrict_apply hm, this]; simp

/-- **The mirror trick.** The mirror keeps the law `ν` and changes the sign of `w`. Then, after
some points moved to their mirror place, the density is multiplied by `1 + w`. No point is thrown
away. -/
theorem flip_law {X : Type*} [MeasurableSpace X] {ν : Measure X} [SFinite ν] {w : X → ℝ} {σ : X → X}
    (hw : Measurable w) (hσ : MeasurePreserving σ ν ν) (hwσ : ∀ x, w (σ x) = -w x) (hb : ∀ᵐ x ∂ν, |w x| ≤ 1) :
    Measure.map (flip w σ) (ν.prod unit) = ν.withDensity fun x => ENNReal.ofReal (1 + w x) := by
  have hset : MeasurableSet {p : X × ℝ | 2 * p.2 - 1 < w p.1} :=
    measurableSet_lt (by fun_prop) (by fun_prop)
  have hm : Measurable (flip w σ) :=
    Measurable.ite hset measurable_fst (hσ.measurable.comp measurable_fst)
  refine Measure.ext_of_lintegral _ fun f hf => ?_
  rw [lintegral_map hf hm, lintegral_prod (fun p => f (flip w σ p)) (hf.comp hm).aemeasurable,
    lintegral_withDensity_eq_lintegral_mul _ (by fun_prop) hf]
  have h1 : ∀ᵐ x ∂ν, ∫⁻ m, f (flip w σ (x, m)) ∂unit
      = ENNReal.ofReal ((1 + w x) / 2) * f x + ENNReal.ofReal ((1 + w (σ x)) / 2) * f (σ x) := by
    filter_upwards [hb] with x hx
    obtain ⟨hx1, hx2⟩ := abs_le.1 hx
    have hs : MeasurableSet {m : ℝ | 2 * m - 1 < w x} := measurableSet_lt (by fun_prop) (by fun_prop)
    have hc : unit {m : ℝ | 2 * m - 1 < w x}ᶜ = ENNReal.ofReal ((1 + w (σ x)) / 2) := by
      rw [prob_compl_eq_one_sub hs, unit_below hx2, ← ENNReal.ofReal_one,
        ← ENNReal.ofReal_sub _ (by linarith), hwσ]
      congr 1; ring
    rw [← lintegral_add_compl _ hs]
    congr 1
    · rw [setLIntegral_congr_fun (g := fun _ => f x) hs fun m hm' => by
        simp only [flip]; rw [ite_eq_left (show 2 * m - 1 < w x from hm')]]
      rw [setLIntegral_const, unit_below hx2, mul_comm]
    · rw [setLIntegral_congr_fun (g := fun _ => f (σ x)) hs.compl fun m hm' => by
        simp only [flip]; rw [ite_eq_right (show ¬2 * m - 1 < w x from hm')]]
      rw [setLIntegral_const, hc, mul_comm]
  rw [lintegral_congr_ae h1, lintegral_add_left (by fun_prop),
    hσ.lintegral_comp (f := fun x => ENNReal.ofReal ((1 + w x) / 2) * f x) (by fun_prop),
    ← lintegral_add_left (by fun_prop)]
  refine lintegral_congr_ae ?_
  filter_upwards [hb] with x hx
  obtain ⟨hx1, hx2⟩ := abs_le.1 hx
  simp only [Pi.mul_apply]
  rw [← add_mul, ← ENNReal.ofReal_add (by linarith) (by linarith)]
  congr 2; ring

namespace Torus

/-- `Torus::at`. `r` is the distance to the middle of the tube. -/
noncomputable def at_ (major : ℝ) (center : E3) (r : ℝ) : ℝ × ℝ × ℝ → E3 :=
  fun (tubeTurn, mirror, turn) =>
    let out := r * cosTurn tubeTurn
    let out := if 2 * mirror - 1 < out / major then out else -out
    let ring := major + out
    let up := r * sinTurn tubeTurn
    !₂[center 0 + ring * cosTurn turn, center 1 + ring * sinTurn turn, center 2 + up]

theorem measurable_at (major : ℝ) (center : E3) :
    Measurable fun p : ℝ × ℝ × ℝ × ℝ => at_ major center p.1 p.2 := by
  have h1 : Measurable fun p : ℝ × ℝ × ℝ × ℝ =>
      if 2 * p.2.2.1 - 1 < p.1 * cosTurn p.2.1 / major then p.1 * cosTurn p.2.1
      else -(p.1 * cosTurn p.2.1) :=
    Measurable.ite (measurableSet_lt (by fun_prop) (by fun_prop)) (by fun_prop) (by fun_prop)
  have h2 : Measurable fun p : ℝ × ℝ × ℝ => (!₂[center 0 + (major + p.1) * cosTurn p.2.2,
      center 1 + (major + p.1) * sinTurn p.2.2, center 2 + p.2.1] : E3) := by fun_prop
  have h3 : Measurable fun p : ℝ × ℝ × ℝ × ℝ => (p.1 * sinTurn p.2.1, p.2.2.2) := by fun_prop
  exact h2.comp (h1.prodMk h3)

/-- `Torus::inside`. -/
noncomputable def inside (major minor : ℝ) (center : E3) : ℝ × ℝ × ℝ × ℝ → E3 :=
  fun (share, tubeTurn, mirror, turn) => at_ major center (minor * √share) (tubeTurn, mirror, turn)

/-- `Torus::on_surface`. -/
noncomputable def onSurface (major minor : ℝ) (center : E3) : ℝ × ℝ × ℝ → E3 :=
  at_ major center minor

/-- The square distance to the ring in the middle of the tube. -/
noncomputable def distanceSq (major : ℝ) (center p : E3) : ℝ :=
  (√((p 0 - center 0) ^ 2 + (p 1 - center 1) ^ 2) - major) ^ 2 + (p 2 - center 2) ^ 2

/-- The points of the torus: at most `minor` away from the ring. -/
def solid (major minor : ℝ) (center : E3) : Set E3 := {p | distanceSq major center p ≤ minor ^ 2}

/-- The surface: exactly `minor` away from the ring. -/
def surface (major minor : ℝ) (center : E3) : Set E3 := {p | distanceSq major center p = minor ^ 2}

/-- The square distances to the axis and the heights of the points of the torus. -/
def Ω (major minor : ℝ) : Set (ℝ × ℝ) := {p | (√p.1 - major) ^ 2 + p.2 ^ 2 ≤ minor ^ 2}

theorem measurableSet_Ω (major minor : ℝ) : MeasurableSet (Ω major minor) :=
  measurableSet_le (by fun_prop) (by fun_prop)

/-- The cut through the tube: a disk around 0. -/
def cut (minor : ℝ) : Set (ℝ × ℝ) := {p | p.1 ^ 2 + p.2 ^ 2 ≤ minor ^ 2}

theorem measurableSet_cut (minor : ℝ) : MeasurableSet (cut minor) :=
  measurableSet_le (by fun_prop) (by fun_prop)

/-- The mirror: from the outer side of the tube to the inner side. -/
def mirrored (p : ℝ × ℝ) : ℝ × ℝ := (-p.1, p.2)

theorem mirrored_preserving (minor : ℝ) :
    MeasurePreserving mirrored (volume.restrict (cut minor)) (volume.restrict (cut minor)) := by
  have h : MeasurePreserving mirrored volume volume :=
    (Measure.measurePreserving_neg (volume : Measure ℝ)).prod (.id (volume : Measure ℝ))
  have h2 := h.restrict_preimage (measurableSet_cut minor)
  have : mirrored ⁻¹' cut minor = cut minor := by ext p; simp [mirrored, cut]
  rwa [this] at h2

/-- Two numbers give a uniform point in the cut, like in a disk. -/
theorem carries_cut {minor : ℝ} (hr : 0 < minor) :
    Carries (fun p : ℝ × ℝ => (minor * √p.1 * cosTurn p.2, minor * √p.1 * sinTurn p.2)) units2
      (π * minor ^ 2)⁻¹ (volume.restrict (cut minor)) := by
  have hpi := pi_pos
  have h1 := (carries_line 0 (show 0 < minor ^ 2 by positivity)).prod
    (.of_measurePreserving (.id unit))
  have h2 := carries_turnPlane.restrict (measurableSet_cut minor)
  have hpre : turnPlane ⁻¹' cut minor = {p : ℝ × ℝ | √p.1 ^ 2 ≤ minor ^ 2} := by
    ext ⟨q, v⟩
    have : (√q * cosTurn v) ^ 2 + (√q * sinTurn v) ^ 2 = √q ^ 2 := by
      linear_combination √q ^ 2 * cos_sq_add_sin_sq_turn v
    simp only [turnPlane, cut, mem_preimage, mem_ofPred_eq, this]
  have hsrc : ((volume.restrict (Ioi (0 : ℝ))).prod unit).restrict (turnPlane ⁻¹' cut minor)
      = (volume.restrict (Icc (0 : ℝ) (0 + minor ^ 2))).prod unit := by
    have hs : MeasurableSet {q : ℝ | √q ^ 2 ≤ minor ^ 2} := measurableSet_le (by fun_prop) (by fun_prop)
    have e : {p : ℝ × ℝ | √p.1 ^ 2 ≤ minor ^ 2} = {q : ℝ | √q ^ 2 ≤ minor ^ 2} ×ˢ univ := by
      ext p; simp
    rw [hpre, e, ← Measure.prod_restrict, Measure.restrict_univ, Measure.restrict_restrict hs, zero_add,
      ← restrict_Ioc_eq_restrict_Icc]
    congr 2
    ext q
    simp only [mem_inter_iff, mem_ofPred_eq, mem_Ioi, mem_Ioc]
    constructor
    · rintro ⟨h, h0⟩; rw [sq_sqrt h0.le] at h; exact ⟨h0, h⟩
    · rintro ⟨h0, h⟩; rw [sq_sqrt h0.le]; exact ⟨h, h0⟩
  rw [hsrc] at h2
  refine ((h2.comp h1).congr_const (by field_simp)).congr_fun ?_
  rintro ⟨share, turn⟩
  have : √(minor ^ 2 * share) = minor * √share := by
    rw [sqrt_mul (by positivity), sqrt_sq hr.le]
  simp [turnPlane, this]

/-- A point of the cut, seen as a square distance to the axis and a height. -/
def toRing (major : ℝ) (p : ℝ × ℝ) : ℝ × ℝ := ((major + p.1) ^ 2, p.2)

/-- After the mirror trick, the square distance and the height are uniform. -/
theorem carries_ring {major minor : ℝ} (hr : 0 < minor) (hR : minor ≤ major) :
    Carries (fun p => toRing major (flip (fun q : ℝ × ℝ => q.1 / major) mirrored p))
      ((volume.restrict (cut minor)).prod unit) (2 * major)⁻¹
      (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω major minor)) := by
  have hR0 : 0 < major := hr.trans_le hR
  have hw : Measurable fun q : ℝ × ℝ => q.1 / major := by fun_prop
  have hset : MeasurableSet {p : (ℝ × ℝ) × ℝ | 2 * p.2 - 1 < p.1.1 / major} :=
    measurableSet_lt (by fun_prop) (by fun_prop)
  have hflip : Measurable (flip (fun q : ℝ × ℝ => q.1 / major) mirrored) :=
    Measurable.ite hset measurable_fst (by unfold mirrored; fun_prop)
  have hT : Measurable (toRing major) := by unfold toRing; fun_prop
  have hlaw := flip_law (ν := volume.restrict (cut minor)) hw (mirrored_preserving minor)
    (fun p => by simp [mirrored]; ring) (by
      filter_upwards [ae_restrict_mem (measurableSet_cut minor)] with p hp
      rw [abs_div, abs_of_pos hR0, div_le_one hR0]
      have h1 : p.1 ^ 2 + p.2 ^ 2 ≤ minor ^ 2 := hp
      exact (abs_le_of_sq_le_sq (by nlinarith) hr.le).trans hR)
  refine ⟨hT.comp hflip, by positivity, ?_⟩
  -- The part of the cut that is not on the axis.
  let U : Set (ℝ × ℝ) := cut minor ∩ {p | -major < p.1}
  have hU : MeasurableSet U := (measurableSet_cut minor).inter
    (measurableSet_lt (by fun_prop) (by fun_prop))
  have hUcut : volume.restrict (cut minor) = volume.restrict U := by
    refine Measure.restrict_congr_set ?_
    have h0 := ae_ne_graph (g := fun _ => -major) (by fun_prop)
    filter_upwards [h0] with p hp
    refine ⟨fun h => ⟨h, lt_of_le_of_ne ?_ (Ne.symm hp)⟩, fun h => h.1⟩
    have h1 : p.1 ^ 2 + p.2 ^ 2 ≤ minor ^ 2 := h
    have := (abs_le.1 (abs_le_of_sq_le_sq (a := p.1) (by nlinarith) hr.le)).1
    linarith
  let f' : ℝ × ℝ → (ℝ × ℝ →L[ℝ] ℝ × ℝ) := fun p =>
    ((2 * (major + p.1)) • ContinuousLinearMap.fst ℝ ℝ ℝ).prod (ContinuousLinearMap.snd ℝ ℝ ℝ)
  have hd : ∀ p ∈ U, HasStrictFDerivAt (toRing major) (f' p) p := by
    intro p _
    have h1 : HasStrictDerivAt (fun x : ℝ => (major + x) ^ 2) (2 * (major + p.1)) p.1 := by
      have h0 : HasStrictDerivAt (fun x : ℝ => major + x) 1 p.1 :=
        (hasStrictDerivAt_id p.1).const_add major
      simpa using HasStrictDerivAt.fun_pow h0 2
    exact (HasStrictDerivAt.comp_fst h1).prodMk hasStrictFDerivAt_snd
  have hdet : ∀ p, (f' p).det = 2 * (major + p.1) := fun p => by
    simp only [f']
    rw [det_plane]
    simp
  have hinj : InjOn (toRing major) U := by
    rintro p ⟨-, hp⟩ q ⟨-, hq⟩ e
    simp only [toRing, Prod.mk.injEq] at e
    simp only [mem_ofPred_eq] at hp hq
    have := (sq_eq_sq₀ (by linarith) (by linarith)).1 e.1
    exact Prod.ext (by linarith) e.2
  have harea := map_withDensity_abs_det_fderiv_eq_addHaar volume hU.nullMeasurableSet
    (fun p hp => (hd p hp).hasFDerivAt.hasFDerivWithinAt) hinj
  have himg : toRing major '' U = Ioi 0 ×ˢ univ ∩ Ω major minor := by
    ext ⟨q, z⟩
    constructor
    · rintro ⟨⟨o, u⟩, ⟨h1, h2⟩, e⟩
      simp only [toRing, Prod.mk.injEq] at e
      simp only [mem_ofPred_eq] at h2
      have h3 : 0 < major + o := by linarith
      refine ⟨⟨by rw [← e.1]; exact pow_pos h3 2, trivial⟩, ?_⟩
      change (√q - major) ^ 2 + z ^ 2 ≤ _
      rw [← e.1, sqrt_sq h3.le, ← e.2, add_sub_cancel_left]
      exact h1
    · rintro ⟨⟨h1, -⟩, h2⟩
      have h3 : 0 < √q := sqrt_pos.2 h1
      refine ⟨(√q - major, z), ⟨h2, ?_⟩, ?_⟩
      · simp only [mem_ofPred_eq]; linarith
      · simp only [toRing, Prod.mk.injEq, and_true]
        rw [add_sub_cancel, sq_sqrt (le_of_lt h1)]
  have hcomp : (fun p => toRing major (flip (fun q : ℝ × ℝ => q.1 / major) mirrored p))
      = toRing major ∘ flip (fun q : ℝ × ℝ => q.1 / major) mirrored := rfl
  rw [hcomp, ← Measure.map_map hT hflip, hlaw, hUcut, ← himg, ← harea,
    ← Measure.map_smul _ hT.aemeasurable]
  congr 1
  rw [← withDensity_smul _ (by simp only [hdet]; fun_prop)]
  refine withDensity_congr_ae ?_
  filter_upwards [ae_restrict_mem hU] with p hp
  have h2 : -major < p.1 := hp.2
  simp only [Pi.smul_apply, smul_eq_mul]
  rw [hdet, abs_of_pos (by linarith), ← ENNReal.ofReal_mul (by positivity)]
  congr 1
  field_simp

/-- `Torus::inside` gives a uniform point in the torus. -/
theorem inside_uniform {major minor : ℝ} (hr : 0 < minor) (hR : minor ≤ major) (center : E3) :
    IsUniform volume (solid major minor center) units4 (inside major minor center) := by
  have hR0 : 0 < major := hr.trans_le hR
  have h := (carries_turn (measurableSet_Ω _ _) ((carries_ring hr hR).comp
    ((carries_cut hr).prod (.of_measurePreserving (.id unit))))).isUniform.shift center
    (measurePreserving_add_left volume center)
  have hS : {p | p - center ∈ turned (Ω major minor)} = solid major minor center := by
    ext p
    simp [turned, Ω, solid, distanceSq]
  rw [hS] at h
  have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ × ℝ => (((p.1, p.2.1), p.2.2.1), p.2.2.2)) units4
      ((units2.prod unit).prod unit) :=
    (measurePreserving_prodAssoc units2 unit unit).symm.comp (measurePreserving_prodAssoc unit unit units2).symm
  have hm : Measurable (inside major minor center) := by
    have h1 : Measurable fun p : ℝ × ℝ × ℝ × ℝ => minor * √p.1 := by fun_prop
    have e : inside major minor center = (fun p : ℝ × ℝ × ℝ × ℝ => at_ major center p.1 p.2)
        ∘ (fun p : ℝ × ℝ × ℝ × ℝ => (minor * √p.1, p.2)) := rfl
    rw [e]
    exact (measurable_at major center).comp (h1.prodMk measurable_snd)
  refine IsUniform.congr_ae (h.comp_numbers e) hm ?_
  filter_upwards [ae_fst ae_unit] with p hp
  obtain ⟨share, tubeTurn, mirror, turn⟩ := p
  have hs : √share ≤ 1 := sqrt_le_one.2 hp.2.le
  have hc : |minor * √share * cosTurn tubeTurn| ≤ major := by
    rw [abs_mul, abs_of_nonneg (by positivity)]
    have h1 : |cosTurn tubeTurn| ≤ 1 := abs_cos_le_one _
    have h2 : minor * √share ≤ minor := by nlinarith [sqrt_nonneg share]
    calc minor * √share * |cosTurn tubeTurn| ≤ minor * √share * 1 := by gcongr
      _ ≤ major := by linarith
  obtain ⟨h1, h2⟩ := abs_le.1 hc
  have e1 : √((major + minor * √share * cosTurn tubeTurn) ^ 2)
    = major + minor * √share * cosTurn tubeTurn := sqrt_sq (by linarith)
  have e2 : √((major + -(minor * √share * cosTurn tubeTurn)) ^ 2)
    = major + -(minor * √share * cosTurn tubeTurn) := sqrt_sq (by linarith)
  simp only [Function.comp, inside, at_, flip, Prod.map, id]
  split_ifs <;> ext i <;> fin_cases i <;> simp [turnSpace, toRing, mirrored, e1, e2]

/-! ## The surface -/

/-- The circle around the cut, from a part of a turn. -/
noncomputable def rim (minor t : ℝ) : ℝ × ℝ := (minor * cosTurn t, minor * sinTurn t)

theorem measurable_rim (minor : ℝ) : Measurable (rim minor) := by unfold rim; fun_prop

/-- The mirror keeps the law of a uniform point of the circle. -/
theorem mirrored_rim {minor : ℝ} (hr : 0 < minor) :
    MeasurePreserving mirrored (Measure.map (rim minor) unit) (Measure.map (rim minor) unit) := by
  have hσ : Measurable mirrored := by unfold mirrored; fun_prop
  have hu := Disk.onSurface_uniform hr (0 : E2)
  let ρ : E2 ≃ₗᵢ[ℝ] E2 := LinearIsometryEquiv.piLpCongrRight 2 (fun i : Fin 2 =>
    if i = 0 then LinearIsometryEquiv.neg ℝ else LinearIsometryEquiv.refl ℝ ℝ)
  have h1 := (ρ.toIsometryEquiv.measurePreserving_euclideanHausdorffMeasure 1).restrict_preimage
    (Metric.isClosed_sphere (x := (0 : E2)) (ε := minor)).measurableSet
  have hpre : ρ.toIsometryEquiv ⁻¹' Metric.sphere 0 minor = Metric.sphere 0 minor := by
    ext p
    rw [mem_preimage, mem_sphere_zero_iff_norm, mem_sphere_zero_iff_norm]
    exact Eq.congr_left (ρ.norm_map p)
  rw [hpre] at h1
  let ψ : E2 → ℝ × ℝ := fun p => (p 0, p 1)
  have hψ : Measurable ψ := by fun_prop
  have hlaw : Measure.map (rim minor) unit
      = Measure.map ψ (Measure.map (Disk.onSurface minor 0) unit) := by
    rw [Measure.map_map hψ hu.measurable]
    congr 1
    funext t
    simp [rim, ψ, Disk.onSurface, Disk.at_]
  refine ⟨hσ, ?_⟩
  have hcomm : mirrored ∘ ψ = ψ ∘ ρ.toIsometryEquiv := by
    funext p
    simp [mirrored, ψ, ρ]
  rw [hlaw, Measure.map_map hσ hψ, hcomm, ← Measure.map_map hψ h1.measurable, hu.law,
    Measure.map_smul _ h1.measurable.aemeasurable, h1.map_eq]

/-- `Torus::on_surface` gives a uniform point on the surface. The size is the area. -/
theorem onSurface_uniform {major minor : ℝ} (hr : 0 < minor) (hR : minor ≤ major) (center : E3) :
    IsUniform μHE[2] (surface major minor center) units3 (onSurface major minor center) := by
  have hpi := pi_pos
  have hR0 : 0 < major := hr.trans_le hR
  let I : Set ℝ := Ioo 0 1 ∩ {1 / 2}ᶜ
  have hI : unit = volume.restrict I := by
    rw [unit_eq_Ioo]
    refine Measure.restrict_congr_set ?_
    filter_upwards [Measure.ae_ne volume (1 / 2 : ℝ)] with t ht
    exact ⟨fun h => ⟨h, ht⟩, fun h => h.1⟩
  have hhalf : cosTurn (1 / 2) = -1 ∧ sinTurn (1 / 2) = 0 := by
    have : 2 * π * (1 / 2) = π := by ring
    simp only [cosTurn, sinTurn, this, cos_pi, sin_pi, and_self]
  have hcos : ∀ t ∈ I, 0 < major + minor * cosTurn t := by
    intro t ht
    have h1 : -1 < cosTurn t := by
      refine lt_of_le_of_ne (neg_one_le_cos _) fun h => ht.2 ?_
      have h2 := cos_sq_add_sin_sq_turn t
      rw [← h] at h2
      have h3 : sinTurn t = 0 := by
        have : sinTurn t ^ 2 = 0 := by linarith
        exact pow_eq_zero_iff two_ne_zero |>.1 this
      exact (turn_unique one_pos one_pos ht.1 (by constructor <;> norm_num)
        (by rw [← h, hhalf.1]) (by rw [h3, hhalf.2])).2
    nlinarith
  -- The torus comes from a circle that turns around the axis.
  have harea := turnCurve_area (r := fun t => major + minor * cosTurn t)
    (z := fun t => minor * sinTurn t) (r' := fun t => minor * -(2 * π * sinTurn t))
    (z' := fun t => minor * (2 * π * cosTurn t)) (w := fun _ => 2 * π * minor) (I := I)
    (S := surface major minor 0) (N := circle (major + minor) 0 ∪ circle (major - minor) 0)
    (isOpen_Ioo.inter isOpen_compl_singleton) (by fun_prop) (by fun_prop)
    (fun t _ => ((hasStrictDerivAt_cosTurn t).const_mul minor).const_add major)
    (fun t _ => (hasStrictDerivAt_sinTurn t).const_mul minor) hcos (fun _ _ => by positivity)
    (fun t _ => by linear_combination -(minor * (2 * π)) ^ 2 * cos_sq_add_sin_sq_turn t)
    continuousOn_const ?_ ?_ ?_ (measure_union_null (circle_no_area _ _) (circle_no_area _ _))
  · rw [← hI] at harea
    let w : ℝ × ℝ → ℝ := fun q => q.1 / major
    have hw : Measurable w := by fun_prop
    have hrim := measurable_rim minor
    have : IsProbabilityMeasure (Measure.map (rim minor) unit) :=
      ⟨by rw [Measure.map_apply hrim .univ]; simp⟩
    have hflip : Measurable (flip w mirrored) :=
      Measurable.ite (measurableSet_lt (by fun_prop) (by fun_prop)) measurable_fst
        (by unfold mirrored; fun_prop)
    have hlaw := flip_law hw (mirrored_rim hr) (fun p => by simp [mirrored, w]; ring) (by
      rw [ae_map_iff hrim.aemeasurable (measurableSet_le (by fun_prop) (by fun_prop))]
      refine .of_forall fun t => ?_
      simp only [w, rim]
      rw [abs_div, abs_of_pos hR0, div_le_one hR0, abs_mul, abs_of_pos hr]
      have : |cosTurn t| ≤ 1 := abs_cos_le_one _
      nlinarith)
    -- The density of the tube angle after the mirror trick.
    have hdens : (Measure.map (rim minor) unit).withDensity (fun q => ENNReal.ofReal (1 + w q))
        = Measure.map (rim minor) (unit.withDensity fun t => ENNReal.ofReal (1 + w (rim minor t))) := by
      refine Measure.ext_of_lintegral _ fun f hf => ?_
      rw [lintegral_withDensity_eq_lintegral_mul _ (by fun_prop) hf, lintegral_map (by fun_prop) hrim,
        lintegral_map hf hrim, lintegral_withDensity_eq_lintegral_mul _ (by fun_prop) (by fun_prop)]
      rfl
    let G : (ℝ × ℝ) × ℝ → E3 := fun p =>
      !₂[(major + p.1.1) * cosTurn p.2, (major + p.1.1) * sinTurn p.2, p.1.2]
    have hG : Measurable G := by fun_prop
    -- All the steps in one function.
    have hF : Carries (fun p : (ℝ × ℝ) × ℝ => G (flip w mirrored (rim minor p.1.1, p.1.2), p.2))
        (units2.prod unit) (4 * π ^ 2 * minor * major)⁻¹ (μHE[2].restrict (surface major minor 0)) := by
      have m1 : Measurable (Prod.map (rim minor) (id : ℝ → ℝ)) := hrim.prodMap measurable_id
      have m2 : Measurable (Prod.map (flip w mirrored ∘ Prod.map (rim minor) id) (id : ℝ → ℝ)) :=
        (hflip.comp m1).prodMap measurable_id
      refine ⟨hG.comp m2, by positivity, ?_⟩
      change Measure.map (G ∘ Prod.map (flip w mirrored ∘ Prod.map (rim minor) id) id) _ = _
      rw [← Measure.map_map hG m2, ← Measure.map_prod_map _ _ (hflip.comp m1) measurable_id,
        ← Measure.map_map hflip m1, ← Measure.map_prod_map _ _ hrim measurable_id, Measure.map_id, hlaw,
        hdens, ← Measure.map_id (μ := unit), Measure.map_prod_map _ _ hrim measurable_id,
        Measure.map_id, Measure.map_map hG m1, prod_withDensity_left (by fun_prop), ← harea,
        ← Measure.map_smul _ (by unfold turnCurve; fun_prop)]
      congr 1
      rw [← withDensity_smul _ (by fun_prop)]
      congr 1
      funext p
      simp only [Pi.smul_apply, smul_eq_mul]
      rw [← ENNReal.ofReal_mul (by positivity)]
      congr 1
      simp only [w, rim]
      field_simp
      ring
    have h := hF.isUniform.shift center (shift_preserving 2 center)
    have hS : {p | p - center ∈ surface major minor 0} = surface major minor center := by
      ext p
      simp [surface, distanceSq]
    rw [hS] at h
    have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ => ((p.1, p.2.1), p.2.2)) units3 (units2.prod unit) :=
      (measurePreserving_prodAssoc unit unit unit).symm
    refine (h.comp_numbers e).congr_fun ?_
    rintro ⟨tubeTurn, mirror, turn⟩
    simp only [Function.comp, onSurface, at_, flip, w, rim]
    by_cases hc : 2 * mirror - 1 < minor * cosTurn tubeTurn / major <;>
      ext i <;> fin_cases i <;> simp [G, mirrored, hc]
  · intro s hs t ht e1 e2
    exact (turn_unique hr hr hs.1 ht.1 (by linarith) e2).2
  · intro t ht v
    change distanceSq major 0 _ = _
    simp only [distanceSq, PiLp.zero_apply, sub_zero]
    rw [turnCurve_axis, sqrt_sq (hcos t ht).le]
    change _ + (minor * sinTurn t) ^ 2 = _
    linear_combination minor ^ 2 * cos_sq_add_sin_sq_turn t
  · intro p hp
    have h1 : (√(p 0 ^ 2 + p 1 ^ 2) - major) ^ 2 + p 2 ^ 2 = minor ^ 2 := by
      simpa [surface, distanceSq] using hp
    set o := √(p 0 ^ 2 + p 1 ^ 2) - major with ho
    have hs : √(o ^ 2 + p 2 ^ 2) = minor := by rw [h1, sqrt_sq hr.le]
    by_cases hline : p 2 = 0 ∧ 0 ≤ o
    · have : o = minor := by rw [← hs, hline.1]; simp [sqrt_sq hline.2]
      exact .inr (.inl ⟨by linarith, hline.1⟩)
    · obtain ⟨t, ht, h3, h4⟩ := turn_exists hline
      rw [hs] at h3 h4
      by_cases hth : t = 1 / 2
      · rw [hth, hhalf.1] at h3
        rw [hth, hhalf.2] at h4
        exact .inr (.inr ⟨by linarith, by linarith⟩)
      · exact .inl ⟨t, ⟨ht, hth⟩, by linarith, h4⟩

end Torus

end Umbrella
