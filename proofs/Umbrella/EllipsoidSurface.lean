import Umbrella.Ellipsoid
import Umbrella.Retry

/-!
# Surface of an ellipsoid (`ellipsoid.rs`)

The candidates are points of the unit sphere, with a law that is close to the right one. Then a test
refuses some of them.
-/

open MeasureTheory Set Real
open scoped ENNReal

namespace Umbrella.Ellipsoid

/-- `ratios`: the smallest radius divided by each radius. -/
noncomputable def ratio (radii : E3) (i : Fin 3) : ℝ :=
  min (min (radii 0) (radii 1)) (radii 2) / radii i

/-- `mean_square`: the mean of the squared area factor. -/
noncomputable def meanSquare (radii : E3) : ℝ :=
  (ratio radii 0 ^ 2 + ratio radii 1 ^ 2 + ratio radii 2 ^ 2) / 3

/-- `least`: the smallest squared ratio. -/
noncomputable def least (radii : E3) : ℝ :=
  min (min (ratio radii 0 ^ 2) (ratio radii 1 ^ 2)) (ratio radii 2 ^ 2)

/-- `law_limits`. -/
noncomputable def lawLimits (radii : E3) : ℝ × ℝ × ℝ :=
  let x := (ratio radii 0 ^ 2 - least radii) / 3
  let y := (ratio radii 1 ^ 2 - least radii) / 3
  let constant := meanSquare radii + least radii
  let total := 2 * meanSquare radii
  (constant / total, (constant + x) / total, (constant + x + y) / total)

/-- The point of the unit sphere in `Ellipsoid::candidate`. The Rust code calls it `unit`. -/
noncomputable def candidateUnit (radii : E3) : ℝ × ℝ × ℝ → E3 := fun (law, height, turn) =>
  let height := 2 * height - 1
  let root := cubeRoot height
  let p := spherePoint (if law < (lawLimits radii).1 then height else root) turn
  if law < (lawLimits radii).1 ∨ (lawLimits radii).2.2 ≤ law then !₂[p 0, p 1, p 2]
  else if law < (lawLimits radii).2.1 then !₂[p 2, p 0, p 1]
  else !₂[p 1, p 2, p 0]

/-- `square` in `Ellipsoid::candidate`: the squared area factor at a point of the unit sphere. -/
noncomputable def square (radii unit : E3) : ℝ :=
  (unit 0 * ratio radii 0) ^ 2 + (unit 1 * ratio radii 1) ^ 2 + (unit 2 * ratio radii 2) ^ 2

/-- `Ellipsoid::candidate`: a point of the ellipsoid and a margin. -/
noncomputable def candidate (radii center : E3) : ℝ × ℝ × ℝ × ℝ → E3 × ℝ :=
  fun (law, height, turn, keep) =>
    let unit := candidateUnit radii (law, height, turn)
    let margin := 2 * √(square radii unit * meanSquare radii)
      - keep * (square radii unit + meanSquare radii)
    (at_ radii center unit, margin)

/-- `Ellipsoid::surface_point`: the first candidate with a margin above 0. -/
noncomputable def onSurface (radii center : E3) : (ℕ → ℝ × ℝ × ℝ × ℝ) → E3 := fun numbers =>
  (candidate radii center (firstKept {x | 0 < (candidate radii center x).2} numbers)).1

/-- The surface of the ellipsoid. -/
def surface (radii center : E3) : Set E3 := {p | ∑ i, ((p i - center i) / radii i) ^ 2 = 1}

/-- The uniform law on the unit sphere. -/
noncomputable def onUnitSphere : Measure E3 := Measure.map (Sphere.onSurface 1 0) units2

theorem measurable_onSphere : Measurable (Sphere.onSurface 1 0) :=
  (Sphere.onSurface_uniform one_pos 0).measurable

theorem onSphere_eq (height turn : ℝ) :
    Sphere.onSurface 1 0 (height, turn) = spherePoint (2 * height - 1) turn := by
  ext i
  fin_cases i <;> simp [Sphere.onSurface, Sphere.atDistance, spherePoint]

instance : IsProbabilityMeasure onUnitSphere :=
  ⟨by rw [onUnitSphere, Measure.map_apply measurable_onSphere .univ]; simp⟩

/-- Almost all the points of the law are on the sphere. -/
theorem ae_onUnitSphere : ∀ᵐ n ∂onUnitSphere, n 0 ^ 2 + n 1 ^ 2 + n 2 ^ 2 = 1 := by
  have h := (Sphere.onSurface_uniform one_pos (0 : E3)).law
  rw [onUnitSphere, h]
  refine Measure.ae_smul_measure ?_ _
  filter_upwards [ae_restrict_mem Metric.isClosed_sphere.measurableSet] with p hp
  rw [mem_sphere_zero_iff_norm] at hp
  have := EuclideanSpace.real_norm_sq_eq p
  rw [hp, Fin.sum_univ_three] at this
  linarith

/-- Any rule that keeps the lengths keeps the uniform law on the sphere. -/
theorem onUnitSphere_symm (ρ : E3 ≃ₗᵢ[ℝ] E3) : MeasurePreserving ρ onUnitSphere onUnitSphere := by
  have h1 := (ρ.toIsometryEquiv.measurePreserving_euclideanHausdorffMeasure 2).restrict_preimage
    (Metric.isClosed_sphere (x := (0 : E3)) (ε := 1)).measurableSet
  have hpre : ρ.toIsometryEquiv ⁻¹' Metric.sphere 0 1 = Metric.sphere 0 1 := by
    ext p
    rw [mem_preimage, mem_sphere_zero_iff_norm, mem_sphere_zero_iff_norm]
    exact Eq.congr_left (ρ.norm_map p)
  rw [hpre] at h1
  have h := (Sphere.onSurface_uniform one_pos (0 : E3)).law
  have hm : Measurable ρ := h1.measurable
  refine ⟨hm, ?_⟩
  rw [onUnitSphere, h, Measure.map_smul _ hm.aemeasurable]
  exact congrArg _ h1.map_eq

/-- With a cube root, the height gets a density like its square. -/
theorem root_height :
    Measure.map (fun h => (cubeRoot (2 * h - 1) + 1) / 2) unit
      = unit.withDensity fun t => ENNReal.ofReal (3 * (2 * t - 1) ^ 2) := by
  -- The inverse function is easier, because it is smooth.
  let κ : ℝ → ℝ := fun t => ((2 * t - 1) ^ 3 + 1) / 2
  have hκ : Measurable κ := by fun_prop
  have hτ : Measurable fun h : ℝ => (cubeRoot (2 * h - 1) + 1) / 2 := by fun_prop
  have hinv : (fun h => (cubeRoot (2 * h - 1) + 1) / 2) ∘ κ = id := by
    funext t
    have : 2 * κ t - 1 = (2 * t - 1) ^ 3 := by simp only [κ]; ring
    simp only [Function.comp, this, cubeRoot_cube, id]; ring
  have hd : ∀ t ∈ Ioo (0 : ℝ) 1, HasFDerivWithinAt κ
      (ContinuousLinearMap.toSpanSingleton ℝ (3 * (2 * t - 1) ^ 2)) (Ioo 0 1) t := by
    intro t _
    have h1 : HasStrictDerivAt (fun t : ℝ => (2 * t - 1) ^ 3) (3 * (2 * t - 1) ^ 2 * 2) t := by
      simpa using HasStrictDerivAt.fun_pow (hasStrictDerivAt_level t) 3
    have h2 : HasStrictDerivAt κ (3 * (2 * t - 1) ^ 2) t :=
      ((h1.add_const 1).div_const 2).congr_deriv (by ring)
    exact h2.hasDerivAt.hasFDerivAt.hasFDerivWithinAt
  have hinj : InjOn κ (Ioo 0 1) := fun s _ t _ e => by
    have := congrFun hinv s
    have h' := congrFun hinv t
    simp only [Function.comp, id] at this h'
    rw [← this, ← h', e]
  have himg : κ '' Ioo 0 1 = Ioo 0 1 := by
    ext h
    constructor
    · rintro ⟨t, ⟨h0, h1⟩, rfl⟩
      have a1 : -1 < (2 * t - 1) ^ 3 := by nlinarith [sq_nonneg (2 * t - 1), sq_nonneg t]
      have a2 : (2 * t - 1) ^ 3 < 1 := by nlinarith [sq_nonneg (2 * t - 1), sq_nonneg t]
      exact ⟨by simp only [κ]; linarith, by simp only [κ]; linarith⟩
    · rintro ⟨h0, h1⟩
      have b1 : cubeRoot (2 * h - 1) < 1 := by
        have := cubeRoot_strictMono (show 2 * h - 1 < 1 ^ 3 by linarith)
        rwa [cubeRoot_cube] at this
      have b2 : -1 < cubeRoot (2 * h - 1) := by
        have := cubeRoot_strictMono (show (-1) ^ 3 < 2 * h - 1 by linarith)
        rwa [cubeRoot_cube] at this
      refine ⟨(cubeRoot (2 * h - 1) + 1) / 2, ⟨by linarith, by linarith⟩, ?_⟩
      have : 2 * ((cubeRoot (2 * h - 1) + 1) / 2) - 1 = cubeRoot (2 * h - 1) := by ring
      simp only [κ, this, cubeRoot_pow_three]; ring
  have harea := map_withDensity_abs_det_fderiv_eq_addHaar volume measurableSet_Ioo.nullMeasurableSet
    hd hinj
  rw [himg, ← unit_eq_Ioo] at harea
  have hdet : ∀ t : ℝ, |(ContinuousLinearMap.toSpanSingleton ℝ (3 * (2 * t - 1) ^ 2)).det|
      = 3 * (2 * t - 1) ^ 2 := fun t => by
    rw [abs_of_nonneg] <;> simp
    positivity
  simp only [hdet] at harea
  conv_lhs => rw [← harea]
  rw [Measure.map_map hτ hκ, hinv, Measure.map_id]

/-- The law of a point of the sphere, when the height comes from a cube root. -/
theorem rootPoint_law :
    Measure.map (fun p : ℝ × ℝ => spherePoint (cubeRoot (2 * p.1 - 1)) p.2) units2
      = onUnitSphere.withDensity fun n => ENNReal.ofReal (3 * n 2 ^ 2) := by
  have hτ : Measurable fun h : ℝ => (cubeRoot (2 * h - 1) + 1) / 2 := by fun_prop
  have e : (fun p : ℝ × ℝ => spherePoint (cubeRoot (2 * p.1 - 1)) p.2)
      = Sphere.onSurface 1 0 ∘ Prod.map (fun h => (cubeRoot (2 * h - 1) + 1) / 2) id := by
    funext p
    simp only [Function.comp, Prod.map, id, onSphere_eq]
    congr 1; ring
  rw [e, ← Measure.map_map measurable_onSphere (hτ.prodMap measurable_id),
    ← Measure.map_prod_map _ _ hτ measurable_id, root_height, Measure.map_id,
    prod_withDensity_left (by fun_prop), onUnitSphere, ← map_density _ measurable_onSphere (by fun_prop)]
  congr 2
  funext p
  rw [show p = (p.1, p.2) from rfl, onSphere_eq]
  simp [spherePoint]

section

variable {radii : E3} (hr : ∀ i, 0 < radii i)
include hr

theorem ratio_pos (i : Fin 3) : 0 < ratio radii i :=
  div_pos (lt_min (lt_min (hr 0) (hr 1)) (hr 2)) (hr i)

theorem least_pos : 0 < least radii :=
  lt_min (lt_min (pow_pos (ratio_pos hr 0) 2) (pow_pos (ratio_pos hr 1) 2)) (pow_pos (ratio_pos hr 2) 2)

theorem meanSquare_pos : 0 < meanSquare radii := by
  have := ratio_pos hr 0
  have := ratio_pos hr 1
  have := ratio_pos hr 2
  unfold meanSquare; positivity

omit hr

theorem least_le (i : Fin 3) : least radii ≤ ratio radii i ^ 2 := by
  unfold least
  fin_cases i <;> simp

theorem square_nonneg (radii n : E3) : 0 ≤ square radii n := by unfold square; positivity

/-! ### The law of the candidates -/

/-- The part of the law of a candidate: 0 for the constant part, then one part per axis. -/
noncomputable def lawPart (radii : E3) (law : ℝ) : Fin 4 :=
  if law < (lawLimits radii).1 then 0 else if law < (lawLimits radii).2.1 then 1
  else if law < (lawLimits radii).2.2 then 2 else 3

/-- The point for each part. -/
noncomputable def partPoint (k : Fin 4) (p : ℝ × ℝ) : E3 :=
  let q := spherePoint (cubeRoot (2 * p.1 - 1)) p.2
  ![Sphere.onSurface 1 0 p, !₂[q 2, q 0, q 1], !₂[q 1, q 2, q 0], q] k

/-- The size of each part. -/
noncomputable def partSize (radii : E3) : Fin 4 → ℝ :=
  ![(meanSquare radii + least radii) / (2 * meanSquare radii),
    (ratio radii 0 ^ 2 - least radii) / 3 / (2 * meanSquare radii),
    (ratio radii 1 ^ 2 - least radii) / 3 / (2 * meanSquare radii),
    (ratio radii 2 ^ 2 - least radii) / 3 / (2 * meanSquare radii)]

/-- The density of each part. -/
noncomputable def partDensity (k : Fin 4) (n : E3) : ℝ :=
  ![1, 3 * n 0 ^ 2, 3 * n 1 ^ 2, 3 * n 2 ^ 2] k

include hr in
theorem partSize_nonneg (k : Fin 4) : 0 ≤ partSize radii k := by
  have hm := meanSquare_pos hr
  have hl := least_pos hr
  have h0 := least_le (radii := radii) 0
  have h1 := least_le (radii := radii) 1
  have h2 := least_le (radii := radii) 2
  fin_cases k
  · change 0 ≤ (meanSquare radii + least radii) / (2 * meanSquare radii); positivity
  · exact div_nonneg (div_nonneg (by linarith) (by norm_num)) (by positivity)
  · exact div_nonneg (div_nonneg (by linarith) (by norm_num)) (by positivity)
  · exact div_nonneg (div_nonneg (by linarith) (by norm_num)) (by positivity)

include hr in
theorem lawPart_size (k : Fin 4) :
    unit (lawPart radii ⁻¹' {k}) = ENNReal.ofReal (partSize radii k) := by
  have hm := meanSquare_pos hr
  have p0 := partSize_nonneg hr 0
  have p1 := partSize_nonneg hr 1
  have p2 := partSize_nonneg hr 2
  have p3 := partSize_nonneg hr 3
  have l1 : (lawLimits radii).1 = partSize radii 0 := rfl
  have l2 : (lawLimits radii).2.1 = partSize radii 0 + partSize radii 1 := by
    simp only [lawLimits, partSize, Matrix.cons_val_zero, Matrix.cons_val_one]; ring
  have l3 : (lawLimits radii).2.2 = partSize radii 0 + partSize radii 1 + partSize radii 2 := by
    simp [lawLimits, partSize]; ring
  have total : partSize radii 0 + partSize radii 1 + partSize radii 2 + partSize radii 3 = 1 := by
    simp [partSize]; field_simp
    unfold meanSquare; ring
  have hmeas : Measurable (lawPart radii) := Measurable.ite measurableSet_Iio measurable_const
    (Measurable.ite measurableSet_Iio measurable_const
      (Measurable.ite measurableSet_Iio measurable_const measurable_const))
  rw [unit, Measure.restrict_apply (hmeas (measurableSet_singleton k))]
  have key : ∀ a b : ℝ, (∀ x ∈ Ico (0 : ℝ) 1, lawPart radii x = k ↔ a ≤ x ∧ x < b) → 0 ≤ a → b ≤ 1 →
      b - a = partSize radii k →
      volume (lawPart radii ⁻¹' {k} ∩ Ico 0 1) = ENNReal.ofReal (partSize radii k) := by
    intro a b h ha hb hab
    have : lawPart radii ⁻¹' {k} ∩ Ico 0 1 = Ico a b := by
      ext x
      constructor
      · rintro ⟨h1, h2⟩; exact (h x h2).1 h1
      · intro h1
        have h2 : x ∈ Ico (0 : ℝ) 1 := ⟨ha.trans h1.1, h1.2.trans_le hb⟩
        exact ⟨(h x h2).2 h1, h2⟩
    rw [this, Real.volume_Ico, hab]
  fin_cases k
  · refine key 0 (partSize radii 0) (fun x hx => ?_) le_rfl (by linarith) (by simp)
    simp only [lawPart, l1, l2, l3]
    split_ifs <;> simp <;> first | (intros; linarith) | exact ⟨hx.1, by assumption⟩
  · refine key (partSize radii 0) (partSize radii 0 + partSize radii 1) (fun x hx => ?_) p0
      (by linarith) (by simp)
    simp only [lawPart, l1, l2, l3]
    split_ifs <;> simp <;> first | (intros; linarith) | exact ⟨by linarith, by assumption⟩
  · refine key (partSize radii 0 + partSize radii 1)
      (partSize radii 0 + partSize radii 1 + partSize radii 2) (fun x hx => ?_) (by linarith)
      (by linarith) (by simp)
    simp only [lawPart, l1, l2, l3]
    split_ifs <;> simp <;> first | (intros; linarith) | exact ⟨by linarith, by assumption⟩
  · refine key (partSize radii 0 + partSize radii 1 + partSize radii 2) 1 (fun x hx => ?_)
      (by linarith) le_rfl (by change _ = partSize radii 3; linarith)
    simp only [lawPart, l1, l2, l3]
    split_ifs <;> simp <;> first | (intros; linarith) | exact ⟨by linarith, hx.2⟩

theorem measurable_rootPoint :
    Measurable fun p : ℝ × ℝ => spherePoint (cubeRoot (2 * p.1 - 1)) p.2 := by
  unfold spherePoint; fun_prop

theorem measurable_partPoint (k : Fin 4) : Measurable (partPoint k) := by
  have h := measurable_rootPoint
  have h' : Measurable fun q : E3 => (!₂[q 2, q 0, q 1] : E3) := by fun_prop
  have h'' : Measurable fun q : E3 => (!₂[q 1, q 2, q 0] : E3) := by fun_prop
  fin_cases k
  exacts [measurable_onSphere, h'.comp h, h''.comp h, h]

/-- The law of each part. The other axes come from the axis z, because the sphere is the same in
all directions. -/
theorem partPoint_law (k : Fin 4) :
    Measure.map (partPoint k) units2
      = onUnitSphere.withDensity fun n => ENNReal.ofReal (partDensity k n) := by
  have hroot := measurable_rootPoint
  have turned : ∀ (ρ : E3 ≃ₗᵢ[ℝ] E3) (i : Fin 3), (∀ n, ρ n i = n 2) →
      Measure.map (ρ ∘ fun p : ℝ × ℝ => spherePoint (cubeRoot (2 * p.1 - 1)) p.2) units2
        = onUnitSphere.withDensity fun n => ENNReal.ofReal (3 * n i ^ 2) := by
    intro ρ i h
    have hρ := onUnitSphere_symm ρ
    have h1 := map_density onUnitSphere hρ.measurable
      (g := fun n => ENNReal.ofReal (3 * n i ^ 2)) (by fun_prop)
    simp only [h] at h1
    rw [← Measure.map_map hρ.measurable hroot, rootPoint_law, h1, hρ.map_eq]
  let ρ : E3 ≃ₗᵢ[ℝ] E3 := LinearIsometryEquiv.piLpCongrLeft 2 ℝ ℝ (finRotate 3)
  let ρ' : E3 ≃ₗᵢ[ℝ] E3 := LinearIsometryEquiv.piLpCongrLeft 2 ℝ ℝ (finRotate 3).symm
  have hρ : ∀ n : E3, ρ n = !₂[n 2, n 0, n 1] := fun n => by
    ext i; fin_cases i <;> rfl
  have hρ' : ∀ n : E3, ρ' n = !₂[n 1, n 2, n 0] := fun n => by
    ext i; fin_cases i <;> rfl
  fin_cases k
  · have : (fun n => ENNReal.ofReal (partDensity 0 n)) = 1 := by
      funext n; simp [partDensity]
    change Measure.map (Sphere.onSurface 1 0) units2
      = onUnitSphere.withDensity fun n => ENNReal.ofReal (partDensity 0 n)
    rw [this, withDensity_one]; rfl
  · refine (congrArg (fun F => Measure.map F units2) ?_).trans (turned ρ 0 fun n => by rw [hρ]; rfl)
    funext p; exact (hρ _).symm
  · refine (congrArg (fun F => Measure.map F units2) ?_).trans (turned ρ' 1 fun n => by rw [hρ']; rfl)
    funext p; exact (hρ' _).symm
  · exact rootPoint_law

include hr in
/-- The limits are in order. -/
theorem candidateUnit_eq (x : ℝ × ℝ × ℝ) :
    candidateUnit radii x = partPoint (lawPart radii x.1) x.2 := by
  obtain ⟨law, height, turn⟩ := x
  have hm := meanSquare_pos hr
  have h1 : (lawLimits radii).1 ≤ (lawLimits radii).2.1 := by
    simp only [lawLimits]
    rw [div_le_div_iff_of_pos_right (by positivity)]
    linarith [least_le (radii := radii) 0]
  have h2 : (lawLimits radii).2.1 ≤ (lawLimits radii).2.2 := by
    simp only [lawLimits]
    rw [div_le_div_iff_of_pos_right (by positivity)]
    linarith [least_le (radii := radii) 1]
  have e : ∀ p : E3, (!₂[p 0, p 1, p 2] : E3) = p := fun p => by
    ext i; fin_cases i <;> rfl
  simp only [candidateUnit, lawPart, e]
  by_cases c1 : law < (lawLimits radii).1
  · simp only [c1, true_or, ite_true]
    simp [partPoint, onSphere_eq]
  by_cases c2 : law < (lawLimits radii).2.1
  · have c3 : ¬(lawLimits radii).2.2 ≤ law := by linarith
    simp only [c1, c2, c3, or_self, ite_true, ite_false]
    rfl
  by_cases c3 : law < (lawLimits radii).2.2
  · have c4 : ¬(lawLimits radii).2.2 ≤ law := by linarith
    simp only [c1, c2, c3, c4, or_self, ite_true, ite_false]
    rfl
  · simp only [c1, c2, c3, not_lt.1 c3, or_true, ite_true, ite_false]
    rfl

include hr in
theorem measurable_candidateUnit : Measurable (candidateUnit radii) := by
  have hK : Measurable (lawPart radii) := Measurable.ite measurableSet_Iio measurable_const
    (Measurable.ite measurableSet_Iio measurable_const
      (Measurable.ite measurableSet_Iio measurable_const measurable_const))
  have h := (map_parts (m := unit) (P := units2) hK measurable_partPoint).1
  exact (funext (candidateUnit_eq hr) : candidateUnit radii = _) ▸ h

include hr in
/-- The candidates have the density `(square + mean_square) / (2 * mean_square)`. -/
theorem candidateUnit_law :
    Measure.map (candidateUnit radii) units3 = onUnitSphere.withDensity fun n =>
      ENNReal.ofReal ((square radii n + meanSquare radii) / (2 * meanSquare radii)) := by
  have hm := meanSquare_pos hr
  have hK : Measurable (lawPart radii) := Measurable.ite measurableSet_Iio measurable_const
    (Measurable.ite measurableSet_Iio measurable_const
      (Measurable.ite measurableSet_Iio measurable_const measurable_const))
  have hd : ∀ k, Measurable (partDensity k) := fun k => by
    fin_cases k
    · exact measurable_const
    · change Measurable fun n : E3 => 3 * n 0 ^ 2; fun_prop
    · change Measurable fun n : E3 => 3 * n 1 ^ 2; fun_prop
    · change Measurable fun n : E3 => 3 * n 2 ^ 2; fun_prop
  have hd0 : ∀ k n, 0 ≤ partDensity k n := fun k n => by
    fin_cases k
    · exact zero_le_one
    · change 0 ≤ 3 * n 0 ^ 2; positivity
    · change 0 ≤ 3 * n 1 ^ 2; positivity
    · change 0 ≤ 3 * n 2 ^ 2; positivity
  rw [(funext (candidateUnit_eq hr) : candidateUnit radii = _),
    (map_parts (m := unit) (P := units2) hK measurable_partPoint).2]
  ext B hB
  simp only [lawPart_size hr, partPoint_law, sum_apply, smul_apply, smul_eq_mul,
    withDensity_apply _ hB]
  have hin : ∀ k, ENNReal.ofReal (partSize radii k)
        * ∫⁻ n in B, ENNReal.ofReal (partDensity k n) ∂onUnitSphere
      = ∫⁻ n in B, ENNReal.ofReal (partSize radii k) * ENNReal.ofReal (partDensity k n)
          ∂onUnitSphere := fun k =>
    (lintegral_const_mul _ (ENNReal.measurable_ofReal.comp (hd k))).symm
  simp_rw [hin]
  rw [← lintegral_finsetSum _ fun k _ => by have := hd k; fun_prop]
  refine lintegral_congr_ae (ae_restrict_of_ae ?_)
  filter_upwards [ae_onUnitSphere] with n hn
  simp_rw [← ENNReal.ofReal_mul (partSize_nonneg hr _)]
  rw [← ENNReal.ofReal_sum_of_nonneg fun k _ => mul_nonneg (partSize_nonneg hr k) (hd0 k n)]
  congr 1
  simp only [Fin.sum_univ_four]
  simp [partSize, partDensity, square]
  field_simp
  linear_combination -(least radii) * hn

end

/-! ### The test -/

/-- Keeping a point `x` with the chance `a x` multiplies the density by `a`. -/
theorem keep_law {X : Type*} [MeasurableSpace X] {ν : Measure X} [SFinite ν] {a : X → ℝ}
    (ha : Measurable a) (h1 : ∀ x, a x ≤ 1) :
    Measure.map Prod.fst ((ν.prod unit).restrict {p | p.2 < a p.1})
      = ν.withDensity fun x => ENNReal.ofReal (a x) := by
  have hs : MeasurableSet {p : X × ℝ | p.2 < a p.1} := measurableSet_lt (by fun_prop) (by fun_prop)
  ext B hB
  rw [Measure.map_apply measurable_fst hB, Measure.restrict_apply (measurable_fst hB),
    Measure.prod_apply ((measurable_fst hB).inter hs), withDensity_apply _ hB, ← lintegral_indicator hB]
  refine lintegral_congr fun x => ?_
  by_cases hx : x ∈ B
  · have : Prod.mk x ⁻¹' (Prod.fst ⁻¹' B ∩ {p : X × ℝ | p.2 < a p.1}) = {k | k < a x} := by
      ext k; simp [hx]
    rw [this, indicator_of_mem hx, unit_lt (h1 x)]
  · have : Prod.mk x ⁻¹' (Prod.fst ⁻¹' B ∩ {p : X × ℝ | p.2 < a p.1}) = ∅ := by
      ext k; simp [hx]
    rw [this, indicator_of_notMem hx, measure_empty]

/-- The chance to keep a candidate. -/
noncomputable def keepChance (radii n : E3) : ℝ :=
  2 * √(square radii n * meanSquare radii) / (square radii n + meanSquare radii)

theorem measurable_square (radii : E3) : Measurable (square radii) := by unfold square; fun_prop

theorem measurable_keepChance (radii : E3) : Measurable (keepChance radii) := by
  have := measurable_square radii
  unfold keepChance; fun_prop

/-! ### Stretching the sphere -/

/-- The only algebra of the area: `c` and `s` are the cosine and the sine, `q` is the distance to
the axis, `h` the height. -/
theorem stretch_algebra {r0 r1 r2 c s q h : ℝ} (hq : q ≠ 0) (hcs : c ^ 2 + s ^ 2 = 1) :
    ((r0 * (c * (-(2 * h) / q))) ^ 2 + (r1 * (s * (-(2 * h) / q))) ^ 2 + (r2 * 2) ^ 2)
        * ((r0 * (q * -(2 * π * s))) ^ 2 + (r1 * (q * (2 * π * c))) ^ 2 + 0 ^ 2)
      - ((r0 * (c * (-(2 * h) / q))) * (r0 * (q * -(2 * π * s)))
        + (r1 * (s * (-(2 * h) / q))) * (r1 * (q * (2 * π * c))) + (r2 * 2) * 0) ^ 2
      = (4 * π) ^ 2 * ((r1 * r2 * (q * c)) ^ 2 + (r0 * r2 * (q * s)) ^ 2 + (r0 * r1 * h) ^ 2) := by
  field_simp
  linear_combination 16 * π ^ 2 * r0 ^ 2 * r1 ^ 2 * h ^ 2 * q ^ 2 * (c ^ 2 + s ^ 2 + 1) * hcs

theorem square_eq {radii : E3} (hr : ∀ i, 0 < radii i) (n : E3) :
    (radii 0 * radii 1 * radii 2) ^ 2 * square radii n
      = min (min (radii 0) (radii 1)) (radii 2) ^ 2 * ((radii 1 * radii 2 * n 0) ^ 2
        + (radii 0 * radii 2 * n 1) ^ 2 + (radii 0 * radii 1 * n 2) ^ 2) := by
  have h0 := (hr 0).ne'
  have h1 := (hr 1).ne'
  have h2 := (hr 2).ne'
  simp only [square, ratio]
  field_simp

/-- **The area of the ellipsoid.** A uniform point of the sphere gets the density `√square`. Then
the stretched point has a constant density on the ellipsoid. -/
theorem stretch_area {radii : E3} (hr : ∀ i, 0 < radii i) :
    Measure.map (at_ radii 0) (onUnitSphere.withDensity fun n => ENNReal.ofReal √(square radii n))
      = ENNReal.ofReal (4 * π * (radii 0 * radii 1 * radii 2)
          / min (min (radii 0) (radii 1)) (radii 2))⁻¹ • μHE[2].restrict (surface radii 0) := by
  have hpi := pi_pos
  have h0 := hr 0
  have h1 := hr 1
  have h2 := hr 2
  set m := min (min (radii 0) (radii 1)) (radii 2) with hm
  have hm0 : 0 < m := lt_min (lt_min h0 h1) h2
  set C := 4 * π * (radii 0 * radii 1 * radii 2) / m with hC
  have hC0 : 0 < C := by positivity
  let q : ℝ → ℝ := fun t => √(1 - (2 * t - 1) * (2 * t - 1))
  let z : ℝ → ℝ := fun t => 2 * t - 1
  let q' : ℝ → ℝ := fun t => -(2 * z t) / q t
  let U : Set (ℝ × ℝ) := Ioo 0 1 ×ˢ Ioo 0 1
  have hU : IsOpen U := isOpen_Ioo.prod isOpen_Ioo
  have hsphere : Sphere.onSurface 1 0 = turnCurve q z := by
    funext p
    ext i
    fin_cases i <;> simp [Sphere.onSurface, Sphere.atDistance, turnCurve, q, z]
  have hin : ∀ t ∈ Ioo (0 : ℝ) 1, 0 < 1 - (2 * t - 1) * (2 * t - 1) := fun t ht => by
    nlinarith [ht.1, ht.2]
  have hq0 : ∀ t ∈ Ioo (0 : ℝ) 1, 0 < q t := fun t ht => sqrt_pos.2 (hin t ht)
  have hq : ∀ t ∈ Ioo (0 : ℝ) 1, HasStrictDerivAt q (q' t) t := fun t ht => by
    have h2 : HasStrictDerivAt (fun t : ℝ => 1 - (2 * t - 1) * (2 * t - 1)) (-(2 * (2 * t - 1) * 2)) t :=
      (((hasStrictDerivAt_level t).mul (hasStrictDerivAt_level t)).const_sub 1).congr_deriv (by ring)
    refine (h2.sqrt (hin t ht).ne').congr_deriv ?_
    have := (hq0 t ht).ne'
    simp only [q', z]
    change _ / (2 * q t) = _
    field_simp
  let L : Fin 3 → ℝ × ℝ → (ℝ × ℝ →L[ℝ] ℝ) := fun i p => radii i • turnCurveDeriv q q' (fun _ => 2) i p
  have hat : ∀ n i, at_ radii 0 n i = radii i * n i := fun n i => by
    fin_cases i <;> simp [at_]
  have hd : ∀ p : ℝ × ℝ, p.1 ∈ Ioo (0 : ℝ) 1 → ∀ i,
      HasStrictFDerivAt (fun p => (at_ radii 0 ∘ Sphere.onSurface 1 0) p i) (L i p) p := by
    intro p hp i
    simp only [Function.comp, hat, hsphere]
    exact (hasStrictFDerivAt_turnCurve (hq _ hp) (hasStrictDerivAt_level _) i).const_mul (radii i)
  have hm1 : Measurable (at_ radii 0) := by unfold at_; fun_prop
  have hgm := hm1.comp measurable_onSphere
  have hsqm := measurable_square radii
  have hcoord : ∀ p, Sphere.onSurface 1 0 p = !₂[q p.1 * cosTurn p.2, q p.1 * sinTurn p.2, z p.1] :=
    fun p => by rw [hsphere]; rfl
  have hsq0 : ∀ p ∈ U, 0 < square radii (Sphere.onSurface 1 0 p) := by
    intro p hp
    have h3 := square_eq hr (Sphere.onSurface 1 0 p)
    have hq3 := hq0 _ hp.1
    have hcs := cos_sq_add_sin_sq_turn p.2
    have hpos : 0 < (radii 1 * radii 2 * (q p.1 * cosTurn p.2)) ^ 2
        + (radii 0 * radii 2 * (q p.1 * sinTurn p.2)) ^ 2 + (radii 0 * radii 1 * z p.1) ^ 2 := by
      by_cases hc : cosTurn p.2 = 0
      · have hs : sinTurn p.2 ≠ 0 := fun h => by rw [hc, h] at hcs; norm_num at hcs
        positivity
      · positivity
    rw [hcoord] at h3 ⊢
    simp only [Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.cons_val] at h3
    have : 0 < (radii 0 * radii 1 * radii 2) ^ 2 * square radii
        !₂[q p.1 * cosTurn p.2, q p.1 * sinTurn p.2, z p.1] := by rw [h3]; positivity
    exact pos_of_mul_pos_right this (by positivity)
  have harea := surface_area (g := at_ radii 0 ∘ Sphere.onSurface 1 0) (L := L) (U := U)
    (J := fun p => C * √(square radii (Sphere.onSurface 1 0 p))) hU hgm (fun p hp i => hd p hp.1 i)
    ?_ ?_ (fun p hp => mul_pos hC0 (sqrt_pos.2 (hsq0 p hp))) ?_
  · rw [onUnitSphere, ← map_density _ measurable_onSphere (by fun_prop), Measure.map_map hm1
      measurable_onSphere, units2_eq]
    have hcover : (at_ radii 0 ∘ Sphere.onSurface 1 0) '' U =ᵐ[μHE[2]] surface radii 0 := by
      have hsum : ∀ n : E3, at_ radii 0 n ∈ surface radii 0 ↔ n 0 ^ 2 + n 1 ^ 2 + n 2 ^ 2 = 1 := by
        intro n
        simp only [surface, mem_ofPred_eq, hat, PiLp.zero_apply, sub_zero, Fin.sum_univ_three]
        rw [mul_div_cancel_left₀ _ h0.ne', mul_div_cancel_left₀ _ h1.ne', mul_div_cancel_left₀ _ h2.ne']
      have hsub : (at_ radii 0 ∘ Sphere.onSurface 1 0) '' U ⊆ surface radii 0 := by
        rintro _ ⟨p, hp, rfl⟩
        rw [Function.comp, hsum, hsphere, turnCurve_axis]
        change √_ ^ 2 + (2 * p.1 - 1) ^ 2 = 1
        rw [sq_sqrt (hin _ hp.1).le]; ring
      refine ae_eq_set.2 ⟨by rw [sdiff_eq_empty.2 hsub, measure_empty], ?_⟩
      -- The start of the turn and the two poles have no area.
      have hseam : μHE[2] ((at_ radii 0 ∘ Sphere.onSurface 1 0) '' (Ioo 0 1 ×ˢ {0})) = 0 := by
        refine null_image_plane (L := L) (fun p hp i => hd p hp.1 i) ?_
        rw [Measure.volume_eq_prod, Measure.prod_prod]; simp
      refine measure_mono_null (t := _ ∪ ({!₂[0, 0, radii 2]} ∪ {!₂[0, 0, -radii 2]})) ?_
        (measure_union_null hseam (measure_union_null (point_no_area _) (point_no_area _)))
      rintro p ⟨hp, hp'⟩
      obtain ⟨n, rfl⟩ : ∃ n, at_ radii 0 n = p := by
        refine ⟨!₂[p 0 / radii 0, p 1 / radii 1, p 2 / radii 2], ?_⟩
        ext i
        fin_cases i <;> simp [at_] <;> field_simp
      rw [hsum] at hp
      by_cases hpole : n 0 ^ 2 + n 1 ^ 2 = 0
      · have a0 : n 0 = 0 := by nlinarith [sq_nonneg (n 0), sq_nonneg (n 1)]
        have a1 : n 1 = 0 := by nlinarith [sq_nonneg (n 0), sq_nonneg (n 1)]
        rw [hpole, zero_add, sq_eq_one_iff] at hp
        right
        rcases hp with a2 | a2
        · refine .inl ?_
          rw [mem_singleton_iff]
          ext i; fin_cases i <;> simp [hat, a0, a1, a2]
        · refine .inr ?_
          rw [mem_singleton_iff]
          ext i; fin_cases i <;> simp [hat, a0, a1, a2]
      · have hpos : 0 < n 0 ^ 2 + n 1 ^ 2 := lt_of_le_of_ne (by positivity) (Ne.symm hpole)
        have hn2 : |n 2| < 1 := by rw [← sq_lt_one_iff_abs_lt_one]; linarith
        obtain ⟨b1, b2⟩ := abs_lt.1 hn2
        have ht : (n 2 + 1) / 2 ∈ Ioo (0 : ℝ) 1 := ⟨by linarith, by linarith⟩
        have hz : z ((n 2 + 1) / 2) = n 2 := by simp only [z]; ring
        have hqn : q ((n 2 + 1) / 2) = √(n 0 ^ 2 + n 1 ^ 2) := by
          simp only [q]; congr 1; linear_combination -hp
        have hpoint : ∀ v, √(n 0 ^ 2 + n 1 ^ 2) * cosTurn v = n 0 →
            √(n 0 ^ 2 + n 1 ^ 2) * sinTurn v = n 1 →
            (at_ radii 0 ∘ Sphere.onSurface 1 0) ((n 2 + 1) / 2, v) = at_ radii 0 n := by
          intro v h3 h4
          simp only [Function.comp, hcoord, hz, hqn, h3, h4]
          congr 1
          ext i; fin_cases i <;> rfl
        by_cases hline : n 1 = 0 ∧ 0 ≤ n 0
        · refine .inl ⟨((n 2 + 1) / 2, 0), ⟨ht, rfl⟩, hpoint 0 ?_ ?_⟩
          · rw [hline.1]; simp [cosTurn, sqrt_sq hline.2]
          · simp [sinTurn, hline.1]
        · obtain ⟨v, hv, h3, h4⟩ := turn_exists hline
          exact absurd ⟨_, ⟨ht, hv⟩, hpoint v h3 h4⟩ hp'
    rw [← Measure.restrict_congr_set hcover, ← harea, ← Measure.map_smul _ hgm.aemeasurable,
      ← withDensity_smul _ (by have := measurable_onSphere; fun_prop)]
    congr 2
    funext p
    simp only [Pi.smul_apply, smul_eq_mul]
    rw [← ENNReal.ofReal_mul (by positivity)]
    congr 1
    field_simp
  · rintro ⟨s, v⟩ ⟨hs, hv⟩ ⟨t, v'⟩ ⟨ht, hv'⟩ e
    have e' : ∀ i, Sphere.onSurface 1 0 (s, v) i = Sphere.onSurface 1 0 (t, v') i := fun i => by
      have := congrArg (fun p : E3 => p i) e
      simp only [Function.comp, hat] at this
      exact mul_left_cancel₀ (hr i).ne' this
    simp only [hcoord] at e'
    have e0 := e' 0
    have e1 := e' 1
    have e2 := e' 2
    simp [z] at e0 e1 e2
    simp only [Prod.mk.injEq]
    exact ⟨e2, (turn_unique (hq0 s hs) (hq0 t ht) hv hv' e0 e1).2⟩
  · rintro ⟨t, v⟩ ⟨ht, hv⟩
    have h3 := stretch_algebra (r0 := radii 0) (r1 := radii 1) (r2 := radii 2) (h := z t)
      (hq0 t ht).ne' (cos_sq_add_sin_sq_turn v)
    have h4 := square_eq hr (Sphere.onSurface 1 0 (t, v))
    rw [hcoord] at h4 ⊢
    simp only [Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.cons_val] at h4
    rw [mul_pow, sq_sqrt (square_nonneg _ _)]
    have h5 : C ^ 2 * square radii !₂[q t * cosTurn v, q t * sinTurn v, z t]
        = (4 * π) ^ 2 * ((radii 1 * radii 2 * (q t * cosTurn v)) ^ 2
          + (radii 0 * radii 2 * (q t * sinTurn v)) ^ 2 + (radii 0 * radii 1 * z t) ^ 2) := by
      rw [hC, div_pow, mul_pow, div_mul_eq_mul_div, mul_assoc, h4, ← hm]
      field_simp
    simp only [Fin.sum_univ_three]
    rw [h5, ← h3]
    simp [L, turnCurveDeriv, q']
  · have hc : ContinuousOn (Sphere.onSurface 1 0) U := by
      refine Continuous.continuousOn ?_
      unfold Sphere.onSurface Sphere.atDistance; fun_prop
    have hc2 : Continuous (square radii) := by unfold square; fun_prop
    exact continuousOn_const.mul (hc2.comp_continuousOn hc).sqrt

/-! ### The result -/

/-- `Ellipsoid::surface_point` gives a uniform point on the ellipsoid. The size is the area. The
numbers of all the candidates are independent. -/
theorem onSurface_uniform {radii : E3} (hr : ∀ i, 0 < radii i) (center : E3) :
    IsUniform μHE[2] (surface radii center) (Measure.infinitePi fun _ : ℕ => units4)
      (onSurface radii center) := by
  have hpi := pi_pos
  have h0 := hr 0
  have h1 := hr 1
  have h2 := hr 2
  have hm := meanSquare_pos hr
  have hsqm := measurable_square radii
  have hkm := measurable_keepChance radii
  have hUm := measurable_candidateUnit hr
  have hat : ∀ c, Measurable (at_ radii c) := fun c => by unfold at_; fun_prop
  have hsm : ∀ n, 0 < square radii n + meanSquare radii := fun n =>
    add_pos_of_nonneg_of_pos (square_nonneg _ _) hm
  have hk0 : ∀ n, 0 ≤ keepChance radii n := fun n => by
    have := hsm n
    unfold keepChance; positivity
  have hroot : ∀ n, √(square radii n * meanSquare radii) = √(square radii n) * √(meanSquare radii) :=
    fun n => sqrt_mul (square_nonneg _ _) _
  -- The mean of two numbers is never below the square root of their product.
  have hk1 : ∀ n, keepChance radii n ≤ 1 := fun n => by
    rw [keepChance, div_le_one (hsm n), hroot]
    nlinarith [sq_nonneg (√(square radii n) - √(meanSquare radii)), sq_sqrt (square_nonneg radii n),
      sq_sqrt hm.le]
  let A : Set (ℝ × ℝ × ℝ × ℝ) := {x | 0 < (candidate radii center x).2}
  let e : ℝ × ℝ × ℝ × ℝ → (ℝ × ℝ × ℝ) × ℝ := fun x => ((x.1, x.2.1, x.2.2.1), x.2.2.2)
  have he : MeasurePreserving e units4 (units3.prod unit) :=
    ((measurePreserving_prodAssoc unit units2 unit).symm).comp
      ((MeasurePreserving.id unit).prod (measurePreserving_prodAssoc unit unit unit).symm)
  let K : Set ((ℝ × ℝ × ℝ) × ℝ) := {p | p.2 < keepChance radii (candidateUnit radii p.1)}
  have hK : MeasurableSet K := measurableSet_lt measurable_snd (hkm.comp (hUm.comp measurable_fst))
  have hAK : A = e ⁻¹' K := by
    ext ⟨law, height, turn, keep⟩
    simp only [A, K, e, candidate, mem_ofPred_eq, mem_preimage, keepChance]
    rw [lt_div_iff₀ (hsm _), sub_pos]
  have hA : MeasurableSet A := by rw [hAK]; exact he.measurable hK
  -- The accepted points of the unit sphere have the density `√square`.
  have hacc : Measure.map (candidateUnit radii ∘ Prod.fst ∘ e) (units4.restrict A)
      = ENNReal.ofReal (√(meanSquare radii))⁻¹ •
        onUnitSphere.withDensity fun n => ENNReal.ofReal √(square radii n) := by
    rw [← Function.comp_assoc, ← Measure.map_map (hUm.comp measurable_fst) he.measurable, hAK,
      (he.restrict_preimage hK).map_eq, ← Measure.map_map hUm measurable_fst]
    have hkeep := keep_law (ν := units3) (hkm.comp hUm) fun x => hk1 _
    refine (congrArg (Measure.map (candidateUnit radii)) hkeep).trans ?_
    have hd := map_density units3 hUm (g := fun n => ENNReal.ofReal (keepChance radii n)) (by fun_prop)
    refine hd.trans ?_
    rw [candidateUnit_law hr, ← withDensity_mul _ (by fun_prop) (by fun_prop),
      ← withDensity_smul _ (by fun_prop)]
    congr 1
    funext n
    have := hsm n
    have hs := sqrt_pos.2 hm
    simp only [Pi.mul_apply, Pi.smul_apply, smul_eq_mul]
    rw [← ENNReal.ofReal_mul (by positivity), ← ENNReal.ofReal_mul (by positivity)]
    congr 1
    rw [keepChance, hroot]
    have h3 := sq_sqrt hm.le
    field_simp
    linear_combination (√(square radii n)) * h3
  have hF : ∀ x, (candidate radii center x).1
      = center + at_ radii 0 (candidateUnit radii (e x).1) := fun x => by
    ext i
    fin_cases i <;> simp [candidate, at_, e]
  -- The chance to accept a candidate is not 0.
  have hA0 : units4 A ≠ 0 := by
    intro h
    have h3 := congrArg (fun m => m univ) hacc
    rw [Measure.restrict_eq_zero.2 h, Measure.map_zero, FunLike.coe_zero, Pi.zero_apply, smul_apply,
      smul_eq_mul, eq_comm, mul_eq_zero] at h3
    rcases h3 with h3 | h3
    · rw [ENNReal.ofReal_eq_zero] at h3
      have := inv_pos.2 (sqrt_pos.2 hm)
      linarith
    · rw [withDensity_apply_eq_zero (by fun_prop), inter_univ] at h3
      have h4 : ∀ᵐ n ∂onUnitSphere, False := by
        have h5 : ∀ᵐ n ∂onUnitSphere, ENNReal.ofReal √(square radii n) = 0 := ae_iff.2 h3
        filter_upwards [ae_onUnitSphere, h5] with n hn hz
        rw [ENNReal.ofReal_eq_zero] at hz
        have hz' : square radii n = 0 :=
          (sqrt_eq_zero (square_nonneg _ _)).1 (le_antisymm hz (sqrt_nonneg _))
        have a0 := ratio_pos hr 0
        have a1 := ratio_pos hr 1
        have a2 := ratio_pos hr 2
        have hl := least_pos hr
        have : least radii ≤ square radii n := by
          simp only [square, mul_pow]
          nlinarith [least_le (radii := radii) 0, least_le (radii := radii) 1,
            least_le (radii := radii) 2, sq_nonneg (n 0), sq_nonneg (n 1), sq_nonneg (n 2)]
        linarith
      rw [ae_iff] at h4
      simp at h4
  have hcar : Carries (fun x => at_ radii 0 (candidateUnit radii (e x).1)) (units4.restrict A)
      ((√(meanSquare radii))⁻¹ * (4 * π * (radii 0 * radii 1 * radii 2)
          / min (min (radii 0) (radii 1)) (radii 2))⁻¹) (μHE[2].restrict (surface radii 0)) := by
    have hpos : 0 < min (min (radii 0) (radii 1)) (radii 2) := lt_min (lt_min h0 h1) h2
    refine ⟨(hat 0).comp ((hUm.comp measurable_fst).comp he.measurable), by positivity, ?_⟩
    have : (fun x => at_ radii 0 (candidateUnit radii (e x).1))
        = at_ radii 0 ∘ (candidateUnit radii ∘ Prod.fst ∘ e) := rfl
    rw [this, ← Measure.map_map (hat 0) (hUm.comp (measurable_fst.comp he.measurable)), hacc,
      Measure.map_smul _ (hat 0).aemeasurable, stretch_area hr, smul_smul,
      ENNReal.ofReal_mul (by positivity)]
  have h := (retry_uniform hA hA0 hcar).shift center (shift_preserving 2 center)
  have hS : {p | p - center ∈ surface radii 0} = surface radii center := by
    ext p; simp [surface]
  rw [hS] at h
  refine h.congr_fun fun numbers => ?_
  rw [onSurface, hF]; rfl

end Umbrella.Ellipsoid
