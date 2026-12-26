import Umbrella.AreaFormula

/-!
# The area formula with coordinates

These are the forms that the shapes use. The derivative of each coordinate is given, and the
stretch `J` is checked with simple algebra.
-/

open MeasureTheory Set
open scoped ENNReal

namespace Umbrella

/-- The determinant of a linear map of the plane, from the images of the two axes. -/
theorem det_plane (L : ℝ × ℝ →L[ℝ] ℝ × ℝ) :
    L.det = (L (1, 0)).1 * (L (0, 1)).2 - (L (0, 1)).1 * (L (1, 0)).2 := by
  change LinearMap.det (L : ℝ × ℝ →ₗ[ℝ] ℝ × ℝ) = _
  rw [← LinearMap.det_toMatrix (Module.Basis.finTwoProd ℝ), Matrix.det_fin_two]
  simp [LinearMap.toMatrix_apply]

/-- `point2` as a linear map, with its inverse. -/
noncomputable def plane : (ℝ × ℝ) ≃L[ℝ] E2 :=
  (ContinuousLinearEquiv.finTwoArrow ℝ ℝ).symm.trans (EuclideanSpace.equiv (Fin 2) ℝ).symm

theorem plane_apply (p : ℝ × ℝ) : plane p = point2 p := rfl

section

variable {n : ℕ}

/-- The linear map with the given coordinates. -/
noncomputable def ofCoords {X : Type*} [NormedAddCommGroup X] [NormedSpace ℝ X]
    (L : Fin n → X →L[ℝ] ℝ) : X →L[ℝ] EuclideanSpace ℝ (Fin n) :=
  (EuclideanSpace.equiv (Fin n) ℝ).symm.toContinuousLinearMap ∘L ContinuousLinearMap.pi L

@[simp] theorem ofCoords_apply {X : Type*} [NormedAddCommGroup X] [NormedSpace ℝ X]
    (L : Fin n → X →L[ℝ] ℝ) (x : X) (i : Fin n) : ofCoords L x i = L i x := rfl

theorem hasStrictFDerivAt_ofCoords {X : Type*} [NormedAddCommGroup X] [NormedSpace ℝ X]
    {g : X → EuclideanSpace ℝ (Fin n)} {L : Fin n → X →L[ℝ] ℝ} {x : X}
    (h : ∀ i, HasStrictFDerivAt (fun x => g x i) (L i) x) :
    HasStrictFDerivAt g (ofCoords L) x := by
  rw [hasStrictFDerivAt_euclidean]
  exact fun i => h i

/-- The size of a curve `g`. Here `a i` is the derivative of coordinate `i`, and `J` is the speed. -/
theorem curve_length {g : ℝ → EuclideanSpace ℝ (Fin n)} {a : Fin n → ℝ → ℝ} {J : ℝ → ℝ}
    {U : Set ℝ} (hU : IsOpen U) (hg : Measurable g)
    (hd : ∀ t ∈ U, ∀ i, HasStrictDerivAt (fun t => g t i) (a i t) t) (hi : InjOn g U)
    (hJ : ∀ t ∈ U, J t ^ 2 = ∑ i, a i t ^ 2) (hJ0 : ∀ t ∈ U, 0 < J t) (hJc : ContinuousOn J U) :
    Measure.map g ((volume.restrict U).withDensity fun t => ENNReal.ofReal (J t))
      = μHE[1].restrict (g '' U) := by
  have h := area_formula (f := g) (J := J)
    (f' := fun t => ofCoords fun i => ContinuousLinearMap.toSpanSingleton ℝ (a i t))
    hU hg (fun t ht => hasStrictFDerivAt_ofCoords fun i => (hd t ht i).hasStrictFDerivAt) hi ?_ hJ0 hJc
  · simpa using h
  · intro t ht
    rw [← sq_eq_sq₀ (LinearMap.normDet_nonneg _) (hJ0 t ht).le, hJ t ht]
    have := LinearMap.normDet_sq_eq_det_gram (ofCoords fun i =>
      ContinuousLinearMap.toSpanSingleton ℝ (a i t)).toLinearMap (OrthonormalBasis.singleton (Fin 1) ℝ)
    rw [Matrix.det_unique] at this
    simp only [RCLike.ofReal_real_eq_id, id] at this
    rw [this, Matrix.gram_apply, PiLp.inner_apply]
    simp [sq]

/-- The size of a surface `g`. Here `L i` is the derivative of coordinate `i`, and `J` is the
stretch of the area. -/
theorem surface_area {g : ℝ × ℝ → EuclideanSpace ℝ (Fin n)}
    {L : Fin n → ℝ × ℝ → (ℝ × ℝ →L[ℝ] ℝ)} {J : ℝ × ℝ → ℝ}
    {U : Set (ℝ × ℝ)} (hU : IsOpen U) (hg : Measurable g)
    (hd : ∀ p ∈ U, ∀ i, HasStrictFDerivAt (fun p => g p i) (L i p) p) (hi : InjOn g U)
    (hJ : ∀ p ∈ U, J p ^ 2 = (∑ i, L i p (1, 0) ^ 2) * (∑ i, L i p (0, 1) ^ 2)
      - (∑ i, L i p (1, 0) * L i p (0, 1)) ^ 2)
    (hJ0 : ∀ p ∈ U, 0 < J p) (hJc : ContinuousOn J U) :
    Measure.map g ((volume.restrict U).withDensity fun p => ENNReal.ofReal (J p))
      = μHE[2].restrict (g '' U) := by
  have hpre : MeasurePreserving plane.symm (volume : Measure E2) volume :=
    MeasurePreserving.symm (plane.toHomeomorph.toMeasurableEquiv) point2_preserving
  have hemb : MeasurableEmbedding plane.symm := plane.symm.toHomeomorph.measurableEmbedding
  have h := area_formula (f := g ∘ plane.symm) (J := J ∘ plane.symm) (U := plane.symm ⁻¹' U)
    (f' := fun q => (ofCoords fun i => L i (plane.symm q)) ∘L plane.symm.toContinuousLinearMap)
    (hU.preimage plane.symm.continuous) (hg.comp plane.symm.continuous.measurable)
    (fun q hq => (hasStrictFDerivAt_ofCoords fun i => hd _ hq i).comp q
      plane.symm.toContinuousLinearMap.hasStrictFDerivAt)
    (hi.comp plane.symm.injective.injOn fun q hq => hq) ?_ (fun q hq => hJ0 _ hq)
    (hJc.comp plane.symm.continuous.continuousOn fun q hq => hq)
  · rw [finrank_euclideanSpace_fin, image_comp, image_preimage_eq _ plane.symm.surjective,
      ← Measure.map_map hg plane.symm.continuous.measurable] at h
    rw [← h]
    congr 1
    ext s hs
    rw [Measure.map_apply plane.symm.continuous.measurable hs, withDensity_apply _ hs,
      withDensity_apply _ (plane.symm.continuous.measurable hs), Measure.restrict_restrict hs,
      Measure.restrict_restrict (plane.symm.continuous.measurable hs), ← preimage_inter]
    exact (hpre.setLIntegral_comp_preimage_emb hemb _ _).symm
  · intro q hq
    change _ = J (plane.symm q)
    rw [← sq_eq_sq₀ (LinearMap.normDet_nonneg _) (hJ0 _ hq).le, hJ _ hq]
    have := LinearMap.normDet_sq_eq_det_gram ((ofCoords fun i => L i (plane.symm q)) ∘L
      plane.symm.toContinuousLinearMap).toLinearMap (EuclideanSpace.basisFun (Fin 2) ℝ)
    have e0 : plane.symm (EuclideanSpace.single 0 1) = (1, 0) := by
      rw [ContinuousLinearEquiv.symm_apply_eq, plane_apply]
      ext i; fin_cases i <;> simp [point2]
    have e1 : plane.symm (EuclideanSpace.single 1 1) = (0, 1) := by
      rw [ContinuousLinearEquiv.symm_apply_eq, plane_apply]
      ext i; fin_cases i <;> simp [point2]
    rw [Matrix.det_fin_two] at this
    simp only [RCLike.ofReal_real_eq_id, id, Matrix.gram_apply, PiLp.inner_apply,
      EuclideanSpace.basisFun_apply, ContinuousLinearMap.coe_coe, ContinuousLinearMap.comp_apply,
      ContinuousLinearEquiv.coe_coe, e0, e1, ofCoords_apply, RCLike.inner_apply, conj_trivial] at this
    rw [this]
    simp only [sq]
    congr 2
    exact Finset.sum_congr rfl fun i _ => mul_comm _ _

end

end Umbrella
