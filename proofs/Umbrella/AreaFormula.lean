import Umbrella.Basic

/-!
# The area formula for smooth curves and surfaces

The size of a surface is its Euclidean Hausdorff measure `μHE[2]`, and `μHE[1]` is the length of a
curve. Mathlib defines both. They need no choice of coordinates on the surface, and they are the
usual volume when the surface is a flat space.

Mathlib knows how a linear map changes these sizes: `LinearMap.normDet`.
Here we prove the same for an injective smooth map, by comparing it with its derivative on
small pieces.
-/

open MeasureTheory Set Filter Topology
open scoped ENNReal NNReal

namespace Umbrella

/-- To compare two measures on an open set, it is enough to compare them near each point. -/
theorem restrict_le_of_locally {X : Type*} [TopologicalSpace X] [SecondCountableTopology X]
    [MeasurableSpace X] [OpensMeasurableSpace X] {μ ν : Measure X} {U : Set X}
    (hU : MeasurableSet U)
    (h : ∀ x ∈ U, ∃ W, IsOpen W ∧ x ∈ W ∧ ∀ s ⊆ W ∩ U, MeasurableSet s → μ s ≤ ν s) :
    μ.restrict U ≤ ν.restrict U := by
  classical
  choose! W hWo hxW hW using h
  obtain ⟨t, htU, htc, hcov⟩ := TopologicalSpace.countable_cover_nhdsWithin
    (s := U) (f := W) (fun x hx => mem_nhdsWithin_of_mem_nhds ((hWo x hx).mem_nhds (hxW x hx)))
  rcases t.eq_empty_or_nonempty with rfl | hne
  · have : U = ∅ := by simpa using hcov
    simp [this]
  obtain ⟨e, he⟩ := htc.exists_eq_range hne
  have hmem : ∀ n, e n ∈ U := fun n => htU (he ▸ mem_range_self n)
  let D : ℕ → Set X := disjointed fun n => W (e n)
  have hDm : ∀ n, MeasurableSet (D n) :=
    fun n => .disjointed (fun n => (hWo _ (hmem n)).measurableSet) n
  have hDU : ⋃ n, D n = ⋃ n, W (e n) := iUnion_disjointed
  have hUD : U ⊆ ⋃ n, D n := by
    rw [hDU]
    refine hcov.trans ?_
    rw [he]
    simp
  refine Measure.le_iff.2 fun s hs => ?_
  rw [Measure.restrict_apply hs, Measure.restrict_apply hs]
  have hsplit : s ∩ U = ⋃ n, (s ∩ U) ∩ D n := by
    rw [← inter_iUnion, inter_eq_left.2 (inter_subset_right.trans hUD)]
  have hdisj : Pairwise (Function.onFun Disjoint fun n => (s ∩ U) ∩ D n) := fun i j hij =>
    ((disjoint_disjointed _) hij).mono inter_subset_right inter_subset_right
  have hm : ∀ n, MeasurableSet ((s ∩ U) ∩ D n) := fun n => (hs.inter hU).inter (hDm n)
  rw [hsplit, measure_iUnion hdisj hm, measure_iUnion hdisj hm]
  refine tsum_le_tsum fun n => hW (e n) (hmem n) _ ?_ (hm n)
  exact fun x hx => ⟨disjointed_subset _ n hx.2, hx.1.2⟩

/-- If `f` never moves points farther apart than `K` times what `g` does, the image by `f` is at
most `K ^ d` times larger than the image by `g`. -/
theorem size_image_le {α X Y : Type*} [EMetricSpace X] [MeasurableSpace X] [BorelSpace X]
    [EMetricSpace Y] [MeasurableSpace Y] [BorelSpace Y] {f : α → Y} {g : α → X} {s : Set α}
    {K : ℝ≥0} (h : ∀ x ∈ s, ∀ y ∈ s, edist (f x) (f y) ≤ K * edist (g x) (g y)) (d : ℕ) :
    μHE[d] (f '' s) ≤ (K : ℝ≥0∞) ^ d * μHE[d] (g '' s) := by
  rcases s.eq_empty_or_nonempty with rfl | ⟨x₀, hx₀⟩
  · simp
  have : Nonempty α := ⟨x₀⟩
  let r : X → α := Function.invFunOn g s
  have hr : ∀ x ∈ g '' s, r x ∈ s ∧ g (r x) = x := fun x hx =>
    ⟨Function.invFunOn_mem hx, Function.invFunOn_eq hx⟩
  have hL : LipschitzOnWith K (f ∘ r) (g '' s) := by
    intro x hx y hy
    have := h _ (hr x hx).1 _ (hr y hy).1
    rwa [(hr x hx).2, (hr y hy).2] at this
  have himg : (f ∘ r) '' (g '' s) = f '' s := by
    ext y
    constructor
    · rintro ⟨x, hx, rfl⟩
      exact ⟨r x, (hr x hx).1, rfl⟩
    · rintro ⟨x, hx, rfl⟩
      have hgx := mem_image_of_mem g hx
      refine ⟨g x, hgx, ?_⟩
      have := h _ (hr _ hgx).1 _ hx
      rw [(hr _ hgx).2, edist_self, mul_zero] at this
      exact edist_le_zero.1 this
  have := hL.hausdorffMeasure_image_le (d := d) (by positivity)
  rw [himg, ENNReal.rpow_natCast] at this
  simp only [Measure.euclideanHausdorffMeasure_def, smul_apply, ENNReal.smul_def,
    smul_eq_mul]
  calc _ ≤ _ * ((K : ℝ≥0∞) ^ d * μH[d] (g '' s)) := by gcongr
    _ = _ := by ring

theorem enorm_le_mul_of_norm_le {V W : Type*} [SeminormedAddCommGroup V] [SeminormedAddCommGroup W]
    {v : V} {w : W} {K : ℝ≥0} (h : ‖v‖ ≤ K * ‖w‖) : ‖v‖ₑ ≤ K * ‖w‖ₑ := by
  have h' : ‖v‖₊ ≤ K * ‖w‖₊ := h
  rw [eNorm_eq_nnNorm, eNorm_eq_nnNorm]
  exact_mod_cast h'

section AreaFormula

variable {E V : Type*} [NormedAddCommGroup E] [InnerProductSpace ℝ E] [FiniteDimensional ℝ E]
  [MeasurableSpace E] [BorelSpace E] [NormedAddCommGroup V] [InnerProductSpace ℝ V]
  [MeasurableSpace V] [BorelSpace V]

/-- If `a ≤ K ^ n * b` for all numbers `K` above 1, then `a ≤ b`. -/
theorem le_of_forall_pow {a b : ℝ≥0∞} (n : ℕ)
    (h : ∀ K : ℝ≥0, 1 < K → a ≤ (K : ℝ≥0∞) ^ n * b) : a ≤ b := by
  have hc : Tendsto (fun K : ℝ≥0 => (K : ℝ≥0∞) ^ n * b) (𝓝[>] 1) (𝓝 (((1 : ℝ≥0) : ℝ≥0∞) ^ n * b)) := by
    refine ENNReal.Tendsto.mul_const ?_ (Or.inl (by simp))
    exact ((ENNReal.continuous_pow n).comp ENNReal.continuous_coe).continuousAt.tendsto.mono_left
      nhdsWithin_le_nhds
  rw [ENNReal.coe_one, one_pow, one_mul] at hc
  exact ge_of_tendsto hc (eventually_nhdsWithin_of_forall fun K hK => h K hK)

/-- Near a point, the smooth map and its derivative change sizes almost in the same way. -/
theorem size_image_near {f : E → V} {A : E →L[ℝ] V} {x : E} (hf : HasStrictFDerivAt f A x)
    (hA : Function.Injective A) {K : ℝ≥0} (hK : 1 < K) :
    ∃ W, IsOpen W ∧ x ∈ W ∧ ∀ s ⊆ W,
      μHE[Module.finrank ℝ E] (f '' s)
        ≤ (K : ℝ≥0∞) ^ Module.finrank ℝ E * (ENNReal.ofReal A.toLinearMap.normDet * volume s) ∧
      ENNReal.ofReal A.toLinearMap.normDet * volume s
        ≤ (K : ℝ≥0∞) ^ Module.finrank ℝ E * μHE[Module.finrank ℝ E] (f '' s) := by
  obtain ⟨k, hk, hAk⟩ := A.toLinearMap.injective_iff_antilipschitz.1 hA
  -- The derivative is at least `1 / k` times as long as its argument.
  have hAk' : ∀ v, ‖v‖ ≤ k * ‖A v‖ := fun v => by
    simpa using hAk.le_mul_dist v 0
  have hk0 : (0 : ℝ) < k := hk
  have hK1 : (1 : ℝ) < K := hK
  -- `ε` is small enough for both sides.
  let ε : ℝ := (1 - 1 / K)
  have hε : 0 < ε := by
    have : 1 / (K : ℝ) < 1 := by rw [div_lt_one (by linarith)]; exact hK1
    simp only [ε]; linarith
  have hε1 : 1 + ε ≤ K := by
    have h1 : 0 < (K : ℝ) := by linarith
    have : (K : ℝ) - 1 - ε = (K - 1) ^ 2 / K := by simp only [ε]; field_simp
    have : 0 ≤ ((K : ℝ) - 1) ^ 2 / K := by positivity
    linarith
  have hε2 : K * (1 - ε) = 1 := by
    have h1 : (K : ℝ) ≠ 0 := by linarith
    simp only [ε]; field_simp; simp
  have h := hf.isLittleO.def (show 0 < ε / k by positivity)
  rw [nhds_prod_eq] at h
  obtain ⟨W₀, hW₀, hW₀'⟩ := (Filter.eventually_prod_self_iff'.1 h)
  obtain ⟨W, hWW, hWo, hxW⟩ := mem_nhds_iff.1 hW₀
  have key : ∀ y ∈ W, ∀ z ∈ W, ‖f y - f z - A (y - z)‖ ≤ ε * ‖A (y - z)‖ := by
    intro y hy z hz
    have h1 := hW₀' y (hWW hy) z (hWW hz)
    calc ‖f y - f z - A (y - z)‖ ≤ ε / k * ‖y - z‖ := h1
      _ ≤ ε / k * (k * ‖A (y - z)‖) := by gcongr; exact hAk' _
      _ = ε * ‖A (y - z)‖ := by field_simp
  refine ⟨W, hWo, hxW, fun s hs => ?_⟩
  have hsize : μHE[Module.finrank ℝ E] (A '' s)
      = ENNReal.ofReal A.toLinearMap.normDet * volume s :=
    A.toLinearMap.euclideanHausdorffMeasure_image_eq_normDet_mul_volume s
  rw [← hsize]
  constructor
  · refine size_image_le (fun y hy z hz => ?_) _
    have h1 := key y (hs hy) z (hs hz)
    have h2 : ‖f y - f z‖ ≤ K * ‖A y - A z‖ := by
      rw [← map_sub]
      calc ‖f y - f z‖ = ‖(f y - f z - A (y - z)) + A (y - z)‖ := by simp
        _ ≤ ε * ‖A (y - z)‖ + ‖A (y - z)‖ := (norm_add_le _ _).trans (by gcongr)
        _ = (1 + ε) * ‖A (y - z)‖ := by ring
        _ ≤ K * ‖A (y - z)‖ := by gcongr
    rw [eDist_eq_eNorm_sub, eDist_eq_eNorm_sub]
    exact enorm_le_mul_of_norm_le h2
  · refine size_image_le (fun y hy z hz => ?_) _
    have h1 := key y (hs hy) z (hs hz)
    have h2 : ‖A y - A z‖ ≤ K * ‖f y - f z‖ := by
      rw [← map_sub]
      have h3 : ‖A (y - z)‖ ≤ ‖f y - f z‖ + ε * ‖A (y - z)‖ := by
        calc ‖A (y - z)‖ = ‖(f y - f z) - (f y - f z - A (y - z))‖ := by simp
          _ ≤ ‖f y - f z‖ + ‖f y - f z - A (y - z)‖ := norm_sub_le _ _
          _ ≤ _ := by gcongr
      calc ‖A (y - z)‖ = K * ((1 - ε) * ‖A (y - z)‖) := by rw [← mul_assoc, hε2, one_mul]
        _ ≤ K * ‖f y - f z‖ := by gcongr; linarith
    rw [eDist_eq_eNorm_sub, eDist_eq_eNorm_sub]
    exact enorm_le_mul_of_norm_le h2

/-- **The area formula.** A smooth injective map `f` turns the volume, with the density `J`, into
the area of the image. Here `J x` tells how much the derivative of `f` at `x` stretches sizes. -/
theorem area_formula [SecondCountableTopology V] {f : E → V} {f' : E → E →L[ℝ] V} {J : E → ℝ} {U : Set E} (hU : IsOpen U)
    (hf : Measurable f) (hd : ∀ x ∈ U, HasStrictFDerivAt f (f' x) x) (hi : InjOn f U)
    (hJ : ∀ x ∈ U, (f' x).toLinearMap.normDet = J x) (hJ0 : ∀ x ∈ U, 0 < J x)
    (hJc : ContinuousOn J U) :
    Measure.map f ((volume.restrict U).withDensity fun x => ENNReal.ofReal (J x))
      = μHE[Module.finrank ℝ E].restrict (f '' U) := by
  set d := Module.finrank ℝ E
  have hcont : ContinuousOn f U := fun x hx => (hd x hx).continuousAt.continuousWithinAt
  have hemb : MeasurableEmbedding (U.domRestrict f) := hcont.measurableEmbedding hU.measurableSet hi
  -- `ν s` is the area of the image of `s`.
  let ν : Measure E := ((μHE[d] : Measure V).comap (U.domRestrict f)).map Subtype.val
  have hν : ∀ s, MeasurableSet s → ν s = μHE[d] (f '' (U ∩ s)) := by
    intro s hs
    rw [Measure.map_apply measurable_subtypeVal hs, hemb.comap_apply]
    congr 1
    ext y
    simp only [mem_image, mem_preimage, Subtype.exists, domRestrict_apply, mem_inter_iff]
    constructor
    · rintro ⟨x, hx, hxs, rfl⟩
      exact ⟨x, ⟨hx, hxs⟩, rfl⟩
    · rintro ⟨x, ⟨hx, hxs⟩, rfl⟩
      exact ⟨x, hx, hxs, rfl⟩
  let m : Measure E := (volume : Measure E).withDensity fun x => ENNReal.ofReal (J x)
  have hloc : ∀ K : ℝ≥0, 1 < K → ∀ x ∈ U, ∃ W, IsOpen W ∧ x ∈ W ∧ ∀ s ⊆ W ∩ U, MeasurableSet s →
      m s ≤ (K : ℝ≥0∞) ^ (d + 1) * ν s ∧ ν s ≤ (K : ℝ≥0∞) ^ (d + 1) * m s := by
    intro K hK x hx
    have hinj : Function.Injective (f' x) := by
      have h0 : (f' x).toLinearMap.normDet ≠ 0 := by rw [hJ x hx]; exact (hJ0 x hx).ne'
      exact ((f' x).toLinearMap.normDet_ne_zero_tfae.out 1 5).1 h0
    obtain ⟨W₁, hW₁, hxW₁, h₁⟩ := size_image_near (hd x hx) hinj hK
    have hJx := hJ0 x hx
    have hK1 : (1 : ℝ) < K := hK
    have hnear : ∀ᶠ y in 𝓝 x, J y < K * J x ∧ J x < K * J y := by
      have hc := (hJc x hx).continuousAt (hU.mem_nhds hx)
      refine (hc.eventually_lt continuousAt_const (by nlinarith)).and ?_
      exact continuousAt_const.eventually_lt (hc.const_mul (K : ℝ)) (by nlinarith)
    obtain ⟨W₂, hW₂, hW₂o, hxW₂⟩ := mem_nhds_iff.1 hnear
    refine ⟨W₁ ∩ W₂, hW₁.inter hW₂o, ⟨hxW₁, hxW₂⟩, fun s hs hsm => ?_⟩
    obtain ⟨h₂, h₃⟩ := h₁ s (fun y hy => (hs hy).1.1)
    have hsU : U ∩ s = s := inter_eq_right.2 fun y hy => (hs hy).2
    rw [hν s hsm, hsU, withDensity_apply _ hsm]
    rw [hJ x hx] at h₂ h₃
    have hK' : ∀ r : ℝ, ENNReal.ofReal (K * r) = K * ENNReal.ofReal r := fun r => by
      rw [ENNReal.ofReal_mul K.coe_nonneg, ENNReal.ofReal_coe_nnreal]
    constructor
    · calc ∫⁻ y in s, ENNReal.ofReal (J y) ≤ ∫⁻ _ in s, K * ENNReal.ofReal (J x) := by
            refine setLIntegral_mono measurable_const fun y hy => ?_
            rw [← hK']
            exact ENNReal.ofReal_le_ofReal (hW₂ (hs hy).1.2).1.le
        _ = K * (ENNReal.ofReal (J x) * volume s) := by rw [setLIntegral_const, mul_assoc]
        _ ≤ K * ((K : ℝ≥0∞) ^ d * μHE[d] (f '' s)) := by gcongr
        _ = _ := by ring
    · calc μHE[d] (f '' s) ≤ (K : ℝ≥0∞) ^ d * (ENNReal.ofReal (J x) * volume s) := h₂
        _ = (K : ℝ≥0∞) ^ d * ∫⁻ _ in s, ENNReal.ofReal (J x) := by rw [setLIntegral_const]
        _ ≤ (K : ℝ≥0∞) ^ d * ∫⁻ y in s, K * ENNReal.ofReal (J y) := by
            gcongr (K : ℝ≥0∞) ^ d * ?_
            refine setLIntegral_mono' hsm fun y hy => ?_
            rw [← hK']
            exact ENNReal.ofReal_le_ofReal (hW₂ (hs hy).1.2).2.le
        _ = (K : ℝ≥0∞) ^ d * (K * ∫⁻ y in s, ENNReal.ofReal (J y)) := by
            rw [lintegral_const_mul' _ _ ENNReal.coe_ne_top]
        _ = _ := by ring
  have hle₁ : m.restrict U ≤ ν.restrict U := by
    refine Measure.le_iff.2 fun s hs => le_of_forall_pow (d + 1) fun K hK => ?_
    refine (restrict_le_of_locally (ν := (K : ℝ≥0∞) ^ (d + 1) • ν) hU.measurableSet fun x hx => ?_) s
      |>.trans (by rw [Measure.restrict_smul]; rfl)
    obtain ⟨W, hW, hxW, h⟩ := hloc K hK x hx
    exact ⟨W, hW, hxW, fun s hs hsm => (h s hs hsm).1⟩
  have hle₂ : ν.restrict U ≤ m.restrict U := by
    refine Measure.le_iff.2 fun s hs => le_of_forall_pow (d + 1) fun K hK => ?_
    refine (restrict_le_of_locally (ν := (K : ℝ≥0∞) ^ (d + 1) • m) hU.measurableSet fun x hx => ?_) s
      |>.trans (by rw [Measure.restrict_smul]; rfl)
    obtain ⟨W, hW, hxW, h⟩ := hloc K hK x hx
    exact ⟨W, hW, hxW, fun s hs hsm => (h s hs hsm).2⟩
  rw [← restrict_withDensity hU.measurableSet, le_antisymm hle₁ hle₂]
  ext A hA
  rw [Measure.map_apply hf hA, Measure.restrict_apply (hf hA), hν _ ((hf hA).inter hU.measurableSet),
    Measure.restrict_apply hA]
  congr 1
  ext y
  simp only [mem_image, mem_inter_iff, mem_preimage]
  constructor
  · rintro ⟨x, ⟨hx, hxA, -⟩, rfl⟩
    exact ⟨hxA, x, hx, rfl⟩
  · rintro ⟨hyA, x, hx, rfl⟩
    exact ⟨x, ⟨hx, hyA, hx⟩, rfl⟩

end AreaFormula

end Umbrella
