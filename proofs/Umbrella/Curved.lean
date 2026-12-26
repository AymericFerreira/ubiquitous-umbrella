import Umbrella.Flat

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

end Umbrella
