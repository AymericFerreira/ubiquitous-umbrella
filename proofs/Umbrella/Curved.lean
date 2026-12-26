import Umbrella.Flat
import Umbrella.Turn

/-!
# Surfaces made by turning a curve around an axis

The curve is given by the distance to the axis `r t` and the height `z t`. A small piece of the
curve with length `w dt` makes a ring with the area `2 * π * r t * w dt`. So a point is uniform on
the surface when `t` has the density `r t * w`, and the angle is uniform. This is proven here from
the area formula.
-/

open MeasureTheory Set Real Filter Topology
open scoped ENNReal NNReal

namespace Umbrella

/-- A smooth map sends a set without size to a set without size. -/
theorem null_image {E V : Type*} [NormedAddCommGroup E] [InnerProductSpace ℝ E]
    [FiniteDimensional ℝ E] [MeasurableSpace E] [BorelSpace E] [NormedAddCommGroup V]
    [NormedSpace ℝ V] [MeasurableSpace V] [BorelSpace V] {f : E → V} {f' : E → E →L[ℝ] V}
    {s : Set E} (hd : ∀ x ∈ s, HasStrictFDerivAt f (f' x) x) (hs : volume s = 0) :
    μHE[Module.finrank ℝ E] (f '' s) = 0 := by
  have h : ∀ x ∈ s, ∃ W ∈ 𝓝[s] x, μHE[Module.finrank ℝ E] (f '' (W ∩ s)) = 0 := by
    intro x hx
    obtain ⟨K, W, hW, hL⟩ := (hd x hx).exists_lipschitzOnWith
    refine ⟨W, mem_nhdsWithin_of_mem_nhds hW, ?_⟩
    have h1 := size_image_le (f := f) (g := id) (s := W ∩ s) (K := K)
      (fun y hy z hz => hL hy.1 hz.1) (Module.finrank ℝ E)
    rw [image_id, InnerProductSpace.euclideanHausdorffMeasure_eq_volume,
      measure_mono_null inter_subset_right hs, mul_zero] at h1
    exact nonpos_iff_eq_zero.1 h1
  choose! W hW hW0 using h
  obtain ⟨t, hts, htc, hcov⟩ := TopologicalSpace.countable_cover_nhdsWithin hW
  have hsub : f '' s ⊆ ⋃ x ∈ t, f '' (W x ∩ s) := by
    rintro _ ⟨x, hx, rfl⟩
    obtain ⟨y, hy, hxy⟩ := mem_iUnion₂.1 (hcov hx)
    exact mem_iUnion₂.2 ⟨y, hy, x, ⟨hxy, hx⟩, rfl⟩
  exact measure_mono_null hsub ((measure_biUnion_null_iff htc).2 fun x hx => hW0 x (hts hx))

/-- The same for a surface with two parameters. -/
theorem null_image_plane {n : ℕ} {g : ℝ × ℝ → EuclideanSpace ℝ (Fin n)}
    {L : Fin n → ℝ × ℝ → (ℝ × ℝ →L[ℝ] ℝ)} {s : Set (ℝ × ℝ)}
    (hd : ∀ p ∈ s, ∀ i, HasStrictFDerivAt (fun p => g p i) (L i p) p) (hs : volume s = 0) :
    μHE[2] (g '' s) = 0 := by
  have hpre : MeasurePreserving plane.symm (volume : Measure E2) volume :=
    MeasurePreserving.symm (plane.toHomeomorph.toMeasurableEquiv) point2_preserving
  have h := null_image (f := g ∘ plane.symm) (s := plane.symm ⁻¹' s)
    (f' := fun q => (ofCoords fun i => L i (plane.symm q)) ∘L plane.symm.toContinuousLinearMap)
    (fun q hq => (hasStrictFDerivAt_ofCoords fun i => hd _ hq i).comp q
      plane.symm.toContinuousLinearMap.hasStrictFDerivAt)
    (by rw [hpre.measure_preimage_emb plane.symm.toHomeomorph.measurableEmbedding, hs])
  rwa [finrank_euclideanSpace_fin, image_comp, image_preimage_eq _ plane.symm.surjective] at h

theorem point_no_area {n : ℕ} (a : EuclideanSpace ℝ (Fin n)) : μHE[2] {a} = 0 := by
  simpa using edge_no_area a a

/-- The point at distance `r t` from the axis and at height `z t`, after a part `v` of a turn. -/
noncomputable def turnCurve (r z : ℝ → ℝ) (p : ℝ × ℝ) : E3 :=
  !₂[r p.1 * cosTurn p.2, r p.1 * sinTurn p.2, z p.1]

section

variable {r z r' z' w : ℝ → ℝ} {I : Set ℝ} {S N : Set E3}

/-- The derivative of each coordinate of `turnCurve`. -/
noncomputable def turnCurveDeriv (r r' z' : ℝ → ℝ) (i : Fin 3) (p : ℝ × ℝ) : ℝ × ℝ →L[ℝ] ℝ :=
  ![r p.1 • (-(2 * π * sinTurn p.2)) • ContinuousLinearMap.snd ℝ ℝ ℝ
      + cosTurn p.2 • r' p.1 • ContinuousLinearMap.fst ℝ ℝ ℝ,
    r p.1 • (2 * π * cosTurn p.2) • ContinuousLinearMap.snd ℝ ℝ ℝ
      + sinTurn p.2 • r' p.1 • ContinuousLinearMap.fst ℝ ℝ ℝ,
    z' p.1 • ContinuousLinearMap.fst ℝ ℝ ℝ] i

theorem hasStrictFDerivAt_turnCurve {p : ℝ × ℝ} (hr : HasStrictDerivAt r (r' p.1) p.1)
    (hz : HasStrictDerivAt z (z' p.1) p.1) (i : Fin 3) :
    HasStrictFDerivAt (fun p => turnCurve r z p i) (turnCurveDeriv r r' z' i p) p := by
  have h1 := HasStrictDerivAt.comp_fst hr
  have h2 := HasStrictDerivAt.comp_snd (hasStrictDerivAt_cosTurn p.2)
  have h3 := HasStrictDerivAt.comp_snd (hasStrictDerivAt_sinTurn p.2)
  fin_cases i
  exacts [h1.fun_mul h2, h1.fun_mul h3, HasStrictDerivAt.comp_fst hz]

/-- **Surfaces made by turning a curve.** `S` is the surface: it holds all the turned points, and
all its points are turned points, except a set `N` without area. -/
theorem turnCurve_area (hI : IsOpen I) (hrm : Measurable r) (hzm : Measurable z)
    (hr : ∀ t ∈ I, HasStrictDerivAt r (r' t) t) (hz : ∀ t ∈ I, HasStrictDerivAt z (z' t) t)
    (hr0 : ∀ t ∈ I, 0 < r t) (hw0 : ∀ t ∈ I, 0 < w t) (hw : ∀ t ∈ I, w t ^ 2 = r' t ^ 2 + z' t ^ 2)
    (hwc : ContinuousOn w I) (hi : ∀ s ∈ I, ∀ t ∈ I, r s = r t → z s = z t → s = t)
    (hsub : ∀ t ∈ I, ∀ v, turnCurve r z (t, v) ∈ S)
    (hcov : ∀ p ∈ S, (∃ t ∈ I, r t = √(p 0 ^ 2 + p 1 ^ 2) ∧ z t = p 2) ∨ p ∈ N)
    (hN : μHE[2] N = 0) :
    Measure.map (turnCurve r z) (((volume.restrict I).prod unit).withDensity
      fun p => ENNReal.ofReal (2 * π * r p.1 * w p.1)) = μHE[2].restrict S := by
  have hpi := pi_pos
  have hrc : ContinuousOn r I := fun t ht => (hr t ht).hasDerivAt.continuousAt.continuousWithinAt
  have hU : IsOpen (I ×ˢ Ioo (0 : ℝ) 1) := hI.prod isOpen_Ioo
  have h := surface_area (g := turnCurve r z) (L := turnCurveDeriv r r' z')
    (J := fun p => 2 * π * r p.1 * w p.1) hU (by unfold turnCurve; fun_prop)
    (fun p hp i => hasStrictFDerivAt_turnCurve (hr _ hp.1) (hz _ hp.1) i) ?_ ?_
    (fun p hp => by have := hr0 _ hp.1; have := hw0 _ hp.1; positivity) ?_
  · have hsrc : (volume.restrict I).prod unit = volume.restrict (I ×ˢ Ioo (0 : ℝ) 1) := by
      rw [unit_eq_Ioo, Measure.prod_restrict, Measure.volume_eq_prod]
    rw [hsrc, h]
    refine Measure.restrict_congr_set ?_
    -- The turned points at the start of the turn have no area.
    have hM : μHE[2] (turnCurve r z '' (I ×ˢ {0})) = 0 := by
      refine null_image_plane (L := turnCurveDeriv r r' z')
        (fun p hp i => hasStrictFDerivAt_turnCurve (hr _ hp.1) (hz _ hp.1) i) ?_
      rw [Measure.volume_eq_prod, Measure.prod_prod]; simp
    have hle : turnCurve r z '' (I ×ˢ Ioo (0 : ℝ) 1) ⊆ S := by
      rintro _ ⟨⟨t, v⟩, ⟨ht, -⟩, rfl⟩
      exact hsub t ht v
    refine ae_eq_set.2 ⟨by rw [sdiff_eq_empty.2 hle, measure_empty], ?_⟩
    refine measure_mono_null (t := turnCurve r z '' (I ×ˢ {0}) ∪ N) ?_ (measure_union_null hM hN)
    rintro p ⟨hp, hp'⟩
    rcases hcov p hp with ⟨t, ht, h1, h2⟩ | h
    · left
      by_cases hline : p 1 = 0 ∧ 0 ≤ p 0
      · refine ⟨(t, 0), ⟨ht, rfl⟩, ?_⟩
        have h1' : r t = p 0 := by rw [h1, hline.1]; simp [hline.2]
        ext i
        fin_cases i <;> simp [turnCurve, cosTurn, sinTurn, h1', h2, hline.1]
      · obtain ⟨v, hv, h3, h4⟩ := turn_exists hline
        refine absurd ⟨(t, v), ⟨ht, hv⟩, ?_⟩ hp'
        ext i
        fin_cases i <;> simp [turnCurve, h1, h2, h3, h4]
    · exact .inr h
  · rintro ⟨s, v⟩ ⟨hs, hv⟩ ⟨t, v'⟩ ⟨ht, hv'⟩ e
    have e0 := congrArg (fun p : E3 => p 0) e
    have e1 := congrArg (fun p : E3 => p 1) e
    have e2 := congrArg (fun p : E3 => p 2) e
    simp [turnCurve] at e0 e1 e2
    obtain ⟨h1, h2⟩ := turn_unique (hr0 s hs) (hr0 t ht) hv hv' e0 e1
    simp only [Prod.mk.injEq]
    exact ⟨hi s hs t ht h1 e2, h2⟩
  · rintro ⟨t, v⟩ ⟨ht, -⟩
    have h1 := cos_sq_add_sin_sq_turn v
    have h2 := hw t ht
    simp only [Fin.sum_univ_three]
    simp [turnCurveDeriv]
    rw [mul_pow, h2]
    linear_combination (-(r t * (2 * π)) ^ 2 * (r' t ^ 2 + z' t ^ 2)
      - (r t * (2 * π)) ^ 2 * r' t ^ 2 * (cosTurn v ^ 2 + sinTurn v ^ 2)) * h1
  · have hfst : MapsTo Prod.fst (I ×ˢ Ioo (0 : ℝ) 1) I := fun p hp => hp.1
    exact ((continuousOn_const.mul (hrc.comp continuousOn_fst hfst)).mul
      (hwc.comp continuousOn_fst hfst))

/-- The same, when the density is a constant `j`. -/
theorem carries_turnCurve {j : ℝ} (hj : 0 < j) (hI : IsOpen I) (hrm : Measurable r)
    (hzm : Measurable z)
    (hr : ∀ t ∈ I, HasStrictDerivAt r (r' t) t) (hz : ∀ t ∈ I, HasStrictDerivAt z (z' t) t)
    (hr0 : ∀ t ∈ I, 0 < r t) (hw0 : ∀ t ∈ I, 0 < w t) (hw : ∀ t ∈ I, w t ^ 2 = r' t ^ 2 + z' t ^ 2)
    (hwc : ContinuousOn w I) (hjw : ∀ t ∈ I, 2 * π * r t * w t = j)
    (hi : ∀ s ∈ I, ∀ t ∈ I, r s = r t → z s = z t → s = t)
    (hsub : ∀ t ∈ I, ∀ v, turnCurve r z (t, v) ∈ S)
    (hcov : ∀ p ∈ S, (∃ t ∈ I, r t = √(p 0 ^ 2 + p 1 ^ 2) ∧ z t = p 2) ∨ p ∈ N)
    (hN : μHE[2] N = 0) :
    Carries (turnCurve r z) ((volume.restrict I).prod unit) j⁻¹ (μHE[2].restrict S) := by
  have h := turnCurve_area hI hrm hzm hr hz hr0 hw0 hw hwc hi hsub hcov hN
  have hsrc : (volume.restrict I).prod unit
      = ((volume : Measure ℝ).prod unit).restrict (I ×ˢ univ) := by
    rw [← Measure.prod_restrict, Measure.restrict_univ]
  rw [hsrc] at h ⊢
  exact Carries.of_density (hI.measurableSet.prod .univ) (by unfold turnCurve; fun_prop) h hj
    fun p hp => hjw _ hp.1

end

/-! ## Pieces used by the shapes -/

/-- Lengths and areas do not change when a shape moves. -/
theorem shift_preserving {n : ℕ} (d : ℕ) (c : EuclideanSpace ℝ (Fin n)) :
    MeasurePreserving (fun x => c + x) (μHE[d] : Measure (EuclideanSpace ℝ (Fin n))) μHE[d] :=
  IsometryEquiv.measurePreserving_euclideanHausdorffMeasure (IsometryEquiv.addLeft c) d

/-- The distance and the angle of any point. -/
theorem turn_exists_all (x y : ℝ) :
    ∃ v, √(x ^ 2 + y ^ 2) * cosTurn v = x ∧ √(x ^ 2 + y ^ 2) * sinTurn v = y := by
  by_cases h : y = 0 ∧ 0 ≤ x
  · refine ⟨0, ?_⟩
    rw [h.1]
    simp [cosTurn, sinTurn, sqrt_sq h.2]
  · obtain ⟨v, -, h1, h2⟩ := turn_exists h
    exact ⟨v, h1, h2⟩

/-- The circle around the axis at distance `r` and at height `z`. -/
def circle (r z : ℝ) : Set E3 := {p | √(p 0 ^ 2 + p 1 ^ 2) = r ∧ p 2 = z}

/-- A circle has no area. For `r = 0` this is a point. -/
theorem circle_no_area (r z : ℝ) : μHE[2] (circle r z) = 0 := by
  refine measure_mono_null (t := turnCurve (fun _ => r) id '' ({z} ×ˢ univ)) ?_
    (null_image_plane (L := turnCurveDeriv (fun _ => r) (fun _ => 0) fun _ => 1)
      (fun p _ i => hasStrictFDerivAt_turnCurve (hasStrictDerivAt_const _ _) (hasStrictDerivAt_id _) i)
      (by rw [Measure.volume_eq_prod, Measure.prod_prod]; simp))
  rintro p ⟨h1, h2⟩
  obtain ⟨v, h3, h4⟩ := turn_exists_all (p 0) (p 1)
  rw [h1] at h3 h4
  refine ⟨(z, v), ⟨rfl, trivial⟩, ?_⟩
  ext i
  fin_cases i <;> simp [turnCurve, h2, h3, h4]

theorem turnCurve_axis (r z : ℝ → ℝ) (t v : ℝ) :
    turnCurve r z (t, v) 0 ^ 2 + turnCurve r z (t, v) 1 ^ 2 = r t ^ 2 := by
  simp [turnCurve]
  linear_combination r t ^ 2 * cos_sq_add_sin_sq_turn v

theorem measurableSet_and {A B : E3 → Prop} (hA : MeasurableSet {p | A p})
    (hB : MeasurableSet {p | B p}) : MeasurableSet {p | A p ∧ B p} := hA.inter hB

/-- The side of a cylinder with center 0. -/
def cylinderSide (radius height : ℝ) : Set E3 :=
  {p | p 0 ^ 2 + p 1 ^ 2 = radius ^ 2 ∧ |p 2| ≤ height / 2}

theorem measurableSet_cylinderSide (radius height : ℝ) : MeasurableSet (cylinderSide radius height) := by
  unfold cylinderSide
  exact measurableSet_and (measurableSet_eq_fun (by fun_prop) (by fun_prop))
    (measurableSet_le (by fun_prop) (by fun_prop))

/-- On the side of a cylinder, the height and the angle are uniform. -/
theorem carries_cylinderSide {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    Carries (turnCurve (fun _ => radius) fun t => height * (t - 0.5)) units2
      (2 * π * radius * height)⁻¹ (μHE[2].restrict (cylinderSide radius height)) := by
  have hpi := pi_pos
  have h := carries_turnCurve (r := fun _ => radius) (z := fun t => height * (t - 0.5))
    (r' := fun _ => 0) (z' := fun _ => height) (w := fun _ => height) (I := Ioo 0 1)
    (S := cylinderSide radius height) (N := circle radius (height * 0.5) ∪ circle radius (height * -0.5))
    (j := 2 * π * radius * height) (by positivity) isOpen_Ioo (by fun_prop) (by fun_prop)
    (fun t _ => hasStrictDerivAt_const _ _)
    (fun t _ => by
      have h : HasStrictDerivAt (fun t : ℝ => t - 0.5) 1 t := (hasStrictDerivAt_id t).sub_const 0.5
      simpa using h.const_mul height)
    (fun _ _ => hr) (fun _ _ => hh) (fun _ _ => by ring) continuousOn_const (fun _ _ => rfl)
    (fun s _ t _ _ e => by have := mul_left_cancel₀ hh.ne' e; linarith) ?_ ?_
    (measure_union_null (circle_no_area _ _) (circle_no_area _ _))
  · exact h.congr_source (by rw [units2, unit_eq_Ioo])
  · rintro t ⟨h0, h1⟩ v
    refine ⟨turnCurve_axis _ _ t v, ?_⟩
    change |height * (t - 0.5)| ≤ _
    rw [abs_le]
    constructor <;> nlinarith
  · rintro p ⟨h1, h2⟩
    have hs : √(p 0 ^ 2 + p 1 ^ 2) = radius := by rw [h1, sqrt_sq hr.le]
    rw [abs_le] at h2
    by_cases h3 : p 2 = height * 0.5
    · exact .inr (.inl ⟨hs, h3⟩)
    by_cases h4 : p 2 = height * -0.5
    · exact .inr (.inr ⟨hs, h4⟩)
    have h5 : p 2 < height * 0.5 := lt_of_le_of_ne (by linarith) h3
    have h6 : height * -0.5 < p 2 := lt_of_le_of_ne (by linarith) (Ne.symm h4)
    refine .inl ⟨p 2 / height + 0.5, ⟨?_, ?_⟩, hs.symm, by field_simp; ring⟩
    · have : -0.5 < p 2 / height := by rw [lt_div_iff₀ hh]; linarith
      linarith
    · have : p 2 / height < 0.5 := by rw [div_lt_iff₀ hh]; linarith
      linarith

/-- A flat end: the disk around the axis at height `z`. -/
def flatEnd (radius z : ℝ) : Set E3 := {p | p 0 ^ 2 + p 1 ^ 2 ≤ radius ^ 2 ∧ p 2 = z}

theorem measurableSet_flatEnd (radius z : ℝ) : MeasurableSet (flatEnd radius z) := by
  unfold flatEnd
  exact measurableSet_and (measurableSet_le (by fun_prop) (by fun_prop))
    (measurableSet_eq_fun (by fun_prop) (by fun_prop))

theorem hasStrictDerivAt_sqrt_mul (a : ℝ) {t : ℝ} (ht : 0 < t) :
    HasStrictDerivAt (fun t => a * √t) (a * (1 / (2 * √t))) t :=
  (hasStrictDerivAt_sqrt ht.ne').const_mul a

/-- On a flat end, the distance needs a square root, like in a disk. -/
theorem carries_flatEnd {radius : ℝ} (hr : 0 < radius) (z : ℝ) :
    Carries (turnCurve (fun t => radius * √t) fun _ => z) units2 (π * radius ^ 2)⁻¹
      (μHE[2].restrict (flatEnd radius z)) := by
  have hpi := pi_pos
  have h := carries_turnCurve (r := fun t => radius * √t) (z := fun _ => z)
    (r' := fun t => radius * (1 / (2 * √t))) (z' := fun _ => 0)
    (w := fun t => radius * (1 / (2 * √t))) (I := Ioo 0 1)
    (S := flatEnd radius z) (N := circle 0 z ∪ circle radius z)
    (j := π * radius ^ 2) (by positivity) isOpen_Ioo (by fun_prop) (by fun_prop)
    (fun t ht => hasStrictDerivAt_sqrt_mul radius ht.1)
    (fun t _ => hasStrictDerivAt_const _ _)
    (fun t ht => by have := sqrt_pos.2 ht.1; positivity)
    (fun t ht => by have := sqrt_pos.2 ht.1; positivity) (fun _ _ => by ring)
    (fun t ht => by
      have := (sqrt_pos.2 ht.1).ne'
      exact ContinuousAt.continuousWithinAt (by fun_prop (disch := positivity)))
    (fun t ht => by have := sqrt_pos.2 ht.1; field_simp) ?_ ?_ ?_
    (measure_union_null (circle_no_area _ _) (circle_no_area _ _))
  · exact h.congr_source (by rw [units2, unit_eq_Ioo])
  · intro s hs t ht e _
    have e' := mul_left_cancel₀ hr.ne' e
    rw [← sq_sqrt hs.1.le, ← sq_sqrt ht.1.le, e']
  · rintro t ⟨h0, h1⟩ v
    refine ⟨?_, rfl⟩
    rw [turnCurve_axis, mul_pow, sq_sqrt h0.le]
    have : 0 < radius ^ 2 := by positivity
    nlinarith
  · rintro p ⟨h1, h2⟩
    set s := √(p 0 ^ 2 + p 1 ^ 2) with hs
    have hs0 : 0 ≤ s := sqrt_nonneg _
    have hs1 : s ≤ radius := sqrt_le_iff.2 ⟨hr.le, h1⟩
    rcases hs0.eq_or_lt with h3 | h3
    · exact .inr (.inl ⟨h3.symm, h2⟩)
    rcases hs1.eq_or_lt with h4 | h4
    · exact .inr (.inr ⟨h4, h2⟩)
    refine .inl ⟨(s / radius) ^ 2, ⟨by positivity, ?_⟩, ?_, h2.symm⟩
    · exact pow_lt_one₀ (by positivity) ((div_lt_one hr).2 h4) two_ne_zero
    · rw [sqrt_sq (by positivity)]; field_simp

/-- The side of a cone. The tip is at the height `height / 2`. -/
def coneSide (radius height : ℝ) : Set E3 :=
  {p | √(p 0 ^ 2 + p 1 ^ 2) = radius * (1 / 2 - p 2 / height) ∧ -(height / 2) ≤ p 2}

theorem measurableSet_coneSide (radius height : ℝ) : MeasurableSet (coneSide radius height) := by
  unfold coneSide
  exact measurableSet_and (measurableSet_eq_fun (by fun_prop) (by fun_prop))
    (measurableSet_le (by fun_prop) (by fun_prop))

/-- On the side of a cone, the distance to the tip needs a square root. -/
theorem carries_coneSide {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    Carries (turnCurve (fun t => radius * √t) fun t => height * (0.5 - √t)) units2
      (π * radius * √(radius ^ 2 + height ^ 2))⁻¹ (μHE[2].restrict (coneSide radius height)) := by
  have hpi := pi_pos
  have hl : 0 < √(radius ^ 2 + height ^ 2) := sqrt_pos.2 (by positivity)
  have hl2 := sq_sqrt (show 0 ≤ radius ^ 2 + height ^ 2 by positivity)
  set l := √(radius ^ 2 + height ^ 2)
  have h := carries_turnCurve (r := fun t => radius * √t) (z := fun t => height * (0.5 - √t))
    (r' := fun t => radius * (1 / (2 * √t))) (z' := fun t => height * -(1 / (2 * √t)))
    (w := fun t => l * (1 / (2 * √t))) (I := Ioo 0 1)
    (S := coneSide radius height) (N := circle 0 (height / 2) ∪ circle radius (-(height / 2)))
    (j := π * radius * l) (by positivity) isOpen_Ioo (by fun_prop) (by fun_prop)
    (fun t ht => hasStrictDerivAt_sqrt_mul radius ht.1)
    (fun t ht => ((hasStrictDerivAt_sqrt ht.1.ne').const_sub 0.5).const_mul height)
    (fun t ht => by have := sqrt_pos.2 ht.1; positivity)
    (fun t ht => by have := sqrt_pos.2 ht.1; positivity)
    (fun _ _ => by rw [mul_pow, hl2]; ring)
    (fun t ht => by
      have := (sqrt_pos.2 ht.1).ne'
      exact ContinuousAt.continuousWithinAt (by fun_prop (disch := positivity)))
    (fun t ht => by have := sqrt_pos.2 ht.1; field_simp) ?_ ?_ ?_
    (measure_union_null (circle_no_area _ _) (circle_no_area _ _))
  · exact h.congr_source (by rw [units2, unit_eq_Ioo])
  · intro s hs t ht e _
    have e' := mul_left_cancel₀ hr.ne' e
    rw [← sq_sqrt hs.1.le, ← sq_sqrt ht.1.le, e']
  · rintro t ⟨h0, h1⟩ v
    have h2 : √t < 1 := by rw [sqrt_lt' one_pos]; linarith
    constructor
    · rw [turnCurve_axis, sqrt_sq (by positivity)]
      change _ = radius * (1 / 2 - height * (0.5 - √t) / height)
      field_simp; ring
    · change _ ≤ height * (0.5 - √t)
      nlinarith
  · rintro p ⟨h1, h2⟩
    set s := √(p 0 ^ 2 + p 1 ^ 2) with hs
    have hs0 : 0 ≤ s := sqrt_nonneg _
    have hz : p 2 = height * (1 / 2 - s / radius) := by rw [h1]; field_simp; ring
    have hs1 : s ≤ radius := by
      rw [hz] at h2
      have h3 : -(1 / 2) ≤ 1 / 2 - s / radius := by
        by_contra h'
        nlinarith [not_le.1 h']
      have : s / radius ≤ 1 := by linarith
      rwa [div_le_one hr] at this
    rcases hs0.eq_or_lt with h3 | h3
    · refine .inr (.inl ⟨h3.symm, ?_⟩)
      rw [hz, ← h3]; ring
    rcases hs1.eq_or_lt with h4 | h4
    · refine .inr (.inr ⟨h4, ?_⟩)
      rw [hz, h4]; field_simp; ring
    refine .inl ⟨(s / radius) ^ 2, ⟨by positivity, ?_⟩, ?_, ?_⟩
    · exact pow_lt_one₀ (by positivity) ((div_lt_one hr).2 h4) two_ne_zero
    · rw [sqrt_sq (by positivity)]; field_simp
    · rw [sqrt_sq (by positivity), hz]; ring

/-- Two half spheres, moved up and down by `half`. With `half = 0` this is a sphere. -/
def caps (radius half : ℝ) : Set E3 :=
  {p | p 0 ^ 2 + p 1 ^ 2 + (|p 2| - half) ^ 2 = radius ^ 2 ∧ half ≤ |p 2|}

theorem measurableSet_caps (radius half : ℝ) : MeasurableSet (caps radius half) := by
  unfold caps
  exact measurableSet_and (measurableSet_eq_fun (by fun_prop) (by fun_prop))
    (measurableSet_le (by fun_prop) (by fun_prop))

/-- On a sphere, the height and the angle are uniform. This stays true when the two halves move
apart. -/
theorem carries_caps {radius half : ℝ} (hr : 0 < radius) (hh : 0 ≤ half) :
    Carries (turnCurve (fun t => radius * √(1 - (2 * t - 1) * (2 * t - 1)))
      fun t => withSign half (2 * t - 1) + radius * (2 * t - 1)) units2
      (4 * π * radius ^ 2)⁻¹ (μHE[2].restrict (caps radius half)) := by
  have hpi := pi_pos
  let I : Set ℝ := Ioo 0 1 ∩ {1 / 2}ᶜ
  have hlt : ∀ t ∈ I, 0 < 1 - (2 * t - 1) * (2 * t - 1) := fun t ht => by nlinarith [ht.1.1, ht.1.2]
  have hrm : Measurable fun t : ℝ => radius * √(1 - (2 * t - 1) * (2 * t - 1)) := by fun_prop
  have hsm : Measurable (withSign half) := Measurable.ite measurableSet_Iio measurable_const measurable_const
  have hsd : ∀ t ∈ I, HasStrictDerivAt (fun t => withSign half (2 * t - 1)) 0 t := fun t ht => by
    rcases lt_or_gt_of_ne (show t ≠ 1 / 2 from ht.2) with h | h
    · refine (hasStrictDerivAt_const t (-half)).congr_of_eventuallyEq ?_
      filter_upwards [Iio_mem_nhds h] with s hs
      simp only [mem_Iio] at hs
      rw [withSign, ite_eq_left (by linarith)]
    · refine (hasStrictDerivAt_const t half).congr_of_eventuallyEq ?_
      filter_upwards [Ioi_mem_nhds h] with s hs
      simp only [mem_Ioi] at hs
      rw [withSign, ite_eq_right (by linarith)]
  -- The height without its sign.
  have habs : ∀ l : ℝ, |withSign half l + radius * l| = half + radius * |l| := fun l => by
    unfold withSign
    split_ifs with h
    · rw [abs_of_neg h, abs_of_nonpos (by nlinarith)]; ring
    · rw [abs_of_nonneg (not_lt.1 h), abs_of_nonneg (by nlinarith [not_lt.1 h])]
  have h := carries_turnCurve (r := fun t => radius * √(1 - (2 * t - 1) * (2 * t - 1)))
    (z := fun t => withSign half (2 * t - 1) + radius * (2 * t - 1))
    (r' := fun t => radius * (-(2 * (2 * t - 1) * 2) / (2 * √(1 - (2 * t - 1) * (2 * t - 1)))))
    (z' := fun _ => 0 + radius * 2)
    (w := fun t => 2 * radius / √(1 - (2 * t - 1) * (2 * t - 1))) (I := I)
    (S := caps radius half) (N := (circle 0 (half + radius) ∪ circle 0 (-(half + radius))) ∪
      (circle radius half ∪ circle radius (-half)))
    (j := 4 * π * radius ^ 2) (by positivity) (isOpen_Ioo.inter isOpen_compl_singleton)
    hrm (by fun_prop) ?_
    (fun t ht => (hsd t ht).add ((hasStrictDerivAt_level t).const_mul radius))
    (fun t ht => by have := sqrt_pos.2 (hlt t ht); positivity)
    (fun t ht => by have := sqrt_pos.2 (hlt t ht); positivity) ?_
    (fun t ht => by
      have := (sqrt_pos.2 (hlt t ht)).ne'
      exact ContinuousAt.continuousWithinAt (by fun_prop (disch := assumption)))
    (fun t ht => by
      have := sqrt_pos.2 (hlt t ht)
      generalize √(1 - (2 * t - 1) * (2 * t - 1)) = q at this ⊢
      field_simp; ring) ?_ ?_ ?_
    (measure_union_null (measure_union_null (circle_no_area _ _) (circle_no_area _ _))
      (measure_union_null (circle_no_area _ _) (circle_no_area _ _)))
  · refine h.congr_source ?_
    rw [units2]
    congr 1
    rw [unit_eq_Ioo]
    refine Measure.restrict_congr_set ?_
    filter_upwards [Measure.ae_ne volume (1 / 2 : ℝ)] with t ht
    exact ⟨fun h => h.1, fun h => ⟨h, ht⟩⟩
  · intro t ht
    have h2 : HasStrictDerivAt (fun t : ℝ => 1 - (2 * t - 1) * (2 * t - 1)) (-(2 * (2 * t - 1) * 2)) t :=
      (((hasStrictDerivAt_level t).mul (hasStrictDerivAt_level t)).const_sub 1).congr_deriv (by ring)
    exact (h2.sqrt (hlt t ht).ne').const_mul radius
  · intro t ht
    have h3 := sq_sqrt (hlt t ht).le
    have h4 := sqrt_pos.2 (hlt t ht)
    rw [mul_pow, div_pow, div_pow, mul_pow 2 √_, h3]
    have := (hlt t ht).ne'
    obtain ⟨q, hq⟩ : ∃ q, q = 1 - (2 * t - 1) * (2 * t - 1) := ⟨_, rfl⟩
    rw [← hq] at this ⊢
    field_simp
    rw [hq]
    ring
  · intro s hs t ht _ e
    have h1 : StrictMono fun l : ℝ => withSign half l + radius * l := by
      intro a b hab
      simp only [withSign]
      split_ifs <;> nlinarith
    have := h1.injective e
    linarith
  · intro t ht v
    have h1 := habs (2 * t - 1)
    constructor
    · rw [turnCurve_axis]
      change _ + (|withSign half (2 * t - 1) + radius * (2 * t - 1)| - half) ^ 2 = _
      rw [h1, mul_pow, sq_sqrt (hlt t ht).le, add_sub_cancel_left, mul_pow, sq_abs]
      ring
    · change half ≤ |withSign half (2 * t - 1) + radius * (2 * t - 1)|
      rw [h1]
      have := abs_nonneg (2 * t - 1)
      nlinarith
  · rintro p ⟨h1, h2⟩
    set s := √(p 0 ^ 2 + p 1 ^ 2) with hs
    have hs0 : 0 ≤ s := sqrt_nonneg _
    have hs2 : s ^ 2 = p 0 ^ 2 + p 1 ^ 2 := sq_sqrt (by positivity)
    rw [← hs2] at h1
    -- `m` is the height in the ball, without its sign.
    set m := |p 2| - half with hm
    have hm0 : 0 ≤ m := by linarith
    rcases hs0.eq_or_lt with h3 | h3
    · have : m = radius := by
        rw [← h3] at h1
        exact (sq_eq_sq₀ hm0 hr.le).1 (by linarith)
      refine .inr (.inl ?_)
      rcases abs_choice (p 2) with h4 | h4
      · exact .inl ⟨h3.symm, by linarith⟩
      · exact .inr ⟨h3.symm, by linarith⟩
    rcases hm0.eq_or_lt with h4 | h4
    · have : s = radius := by
        rw [← h4] at h1
        exact (sq_eq_sq₀ hs0 hr.le).1 (by linarith)
      refine .inr (.inr ?_)
      rcases abs_choice (p 2) with h5 | h5
      · exact .inl ⟨this, by linarith⟩
      · exact .inr ⟨this, by linarith⟩
    have hmr : m < radius := by nlinarith
    have key : ∀ l : ℝ, l ≠ 0 → |l| = m / radius → withSign half l + radius * l = p 2 →
        ∃ t ∈ I, radius * √(1 - (2 * t - 1) * (2 * t - 1)) = s ∧
          withSign half (2 * t - 1) + radius * (2 * t - 1) = p 2 := by
      intro l hl0 hl hz
      have hl1 : |l| < 1 := by rw [hl, div_lt_one hr]; exact hmr
      rw [abs_lt] at hl1
      have e : 2 * ((l + 1) / 2) - 1 = l := by ring
      refine ⟨(l + 1) / 2, ⟨⟨by linarith, by linarith⟩, ?_⟩, ?_, by rw [e, hz]⟩
      · simp only [mem_compl_iff, mem_singleton_iff]
        intro h
        exact hl0 (by linarith)
      · rw [e]
        have h5 : 1 - l * l = (s / radius) ^ 2 := by
          rw [← abs_mul_abs_self l, hl]
          field_simp
          linarith
        rw [h5, sqrt_sq (by positivity)]
        field_simp
    left
    rcases le_or_gt 0 (p 2) with h5 | h5
    · rw [abs_of_nonneg h5] at hm
      have hpos : 0 < m / radius := by positivity
      refine key (m / radius) hpos.ne' (abs_of_pos hpos) ?_
      rw [withSign, ite_eq_right (not_lt.2 hpos.le), hm]
      field_simp; ring
    · rw [abs_of_neg h5] at hm
      have hpos : 0 < m / radius := by positivity
      refine key (-(m / radius)) (neg_ne_zero.2 hpos.ne') (by rw [abs_neg, abs_of_pos hpos]) ?_
      rw [withSign, ite_eq_left (by linarith), hm]
      field_simp; ring

end Umbrella
