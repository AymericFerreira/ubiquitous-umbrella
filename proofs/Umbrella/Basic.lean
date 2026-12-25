import Umbrella.Imports

/-!
# What "uniform" means here

A shape turns a few random numbers into a point, with a formula.
The random numbers are independent, and uniform from 0 (included) to 1 (excluded).
The formula is uniform on a set `S` when the law of the point is the size measure on `S`,
divided by the size of `S`.
-/

open MeasureTheory Set
open scoped ENNReal

namespace Umbrella

/-- The plane, with the usual distance. -/
abbrev E2 := EuclideanSpace ℝ (Fin 2)

/-- The space, with the usual distance. -/
abbrev E3 := EuclideanSpace ℝ (Fin 3)

/-- The law of one random number: uniform from 0 (included) to 1 (excluded). -/
noncomputable def unit : Measure ℝ := volume.restrict (Ico 0 1)

/-- The law of two independent random numbers. -/
noncomputable abbrev units2 : Measure (ℝ × ℝ) := unit.prod unit

/-- The law of three independent random numbers. -/
noncomputable abbrev units3 : Measure (ℝ × ℝ × ℝ) := unit.prod units2

/-- The law of four independent random numbers. -/
noncomputable abbrev units4 : Measure (ℝ × ℝ × ℝ × ℝ) := unit.prod units3

instance : IsProbabilityMeasure unit := ⟨by simp [unit]⟩

/-- `IsUniform size S numbers F` says: when the random numbers follow the law `numbers`,
the point `F` is uniform on `S`. The measure `size` is the volume, the area or the length. -/
structure IsUniform {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E]
    (size : Measure E) (S : Set E) (numbers : Measure Ω) (F : Ω → E) : Prop where
  measurable : Measurable F
  law : Measure.map F numbers = (size S)⁻¹ • size.restrict S

section Uniform

variable {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E] {μ : Measure E} {S : Set E}
  {P : Measure Ω} {F : Ω → E}

/-- It is enough to know the law up to a constant. The total must be 1, so there is only one
possible constant. -/
theorem IsUniform.of_smul [IsProbabilityMeasure P] {c : ℝ≥0∞} (hF : Measurable F)
    (h : Measure.map F P = c • μ.restrict S) : IsUniform μ S P F := by
  refine ⟨hF, ?_⟩
  have h1 : 1 = c * μ S := by
    have := congrArg (fun m => m univ) h
    simpa [Measure.map_apply hF MeasurableSet.univ] using this
  rw [h, ENNReal.eq_inv_of_mul_eq_one_left h1.symm]

/-- A uniform law is never empty talk: the size of the shape is not 0. -/
theorem IsUniform.size_ne_zero [IsProbabilityMeasure P] (h : IsUniform μ S P F) : μ S ≠ 0 := by
  intro h0
  have := congrArg (fun m => m univ) h.law
  simp [Measure.map_apply h.measurable MeasurableSet.univ, h0] at this

/-- A uniform law is never empty talk: the size of the shape is not infinite. -/
theorem IsUniform.size_ne_top [IsProbabilityMeasure P] (h : IsUniform μ S P F) : μ S ≠ ∞ := by
  intro h0
  have := congrArg (fun m => m univ) h.law
  simp [Measure.map_apply h.measurable MeasurableSet.univ, h0] at this

/-- The chance to land in `A` is the share of the shape that `A` takes. -/
theorem IsUniform.chance (h : IsUniform μ S P F) {A : Set E} (hA : MeasurableSet A) :
    P (F ⁻¹' A) = μ (A ∩ S) / μ S := by
  rw [← Measure.map_apply h.measurable hA, h.law]
  simp [Measure.restrict_apply hA, ENNReal.div_eq_inv_mul]

end Uniform

/-- `Carries F μ c ν`: the function `F` turns the measure `μ` into `c` times the measure `ν`.
The proofs are chains of such steps. -/
structure Carries {α β : Type*} [MeasurableSpace α] [MeasurableSpace β]
    (F : α → β) (μ : Measure α) (c : ℝ≥0∞) (ν : Measure β) : Prop where
  measurable : Measurable F
  map_eq : Measure.map F μ = c • ν

namespace Carries

variable {α β γ δ : Type*} [MeasurableSpace α] [MeasurableSpace β] [MeasurableSpace γ]
  [MeasurableSpace δ] {F : α → β} {G : β → γ} {μ : Measure α} {ν : Measure β} {ρ : Measure γ}
  {c d : ℝ≥0∞}

theorem comp (hG : Carries G ν d ρ) (hF : Carries F μ c ν) : Carries (G ∘ F) μ (c * d) ρ where
  measurable := hG.measurable.comp hF.measurable
  map_eq := by
    rw [← Measure.map_map hG.measurable hF.measurable, hF.map_eq, Measure.map_smul _
      hG.measurable.aemeasurable, hG.map_eq, smul_smul]

theorem of_measurePreserving (h : MeasurePreserving F μ ν) : Carries F μ 1 ν :=
  ⟨h.measurable, by rw [h.map_eq, one_smul]⟩

theorem restrict (h : Carries F μ c ν) {T : Set β} (hT : MeasurableSet T) :
    Carries F (μ.restrict (F ⁻¹' T)) c (ν.restrict T) :=
  ⟨h.measurable, by rw [← Measure.restrict_map h.measurable hT, h.map_eq, Measure.restrict_smul]⟩

theorem prod {F' : γ → δ} {μ' : Measure γ} {ν' : Measure δ} [SFinite μ] [SFinite μ'] [SFinite ν]
    [SFinite ν'] (h : Carries F μ c ν) (h' : Carries F' μ' d ν') :
    Carries (Prod.map F F') (μ.prod μ') (c * d) (ν.prod ν') where
  measurable := h.measurable.prodMap h'.measurable
  map_eq := by
    rw [← Measure.map_prod_map _ _ h.measurable h'.measurable, h.map_eq, h'.map_eq,
      Measure.prod_smul_left, Measure.prod_smul_right, smul_smul]

theorem congr_target {ν' : Measure β} (h : Carries F μ c ν) (e : ν = ν') : Carries F μ c ν' := e ▸ h

theorem congr_source {μ' : Measure α} (h : Carries F μ c ν) (e : μ = μ') : Carries F μ' c ν := e ▸ h

theorem isUniform [IsProbabilityMeasure μ] {S : Set β} (h : Carries F μ c (ν.restrict S)) :
    IsUniform ν S μ F := .of_smul h.measurable h.map_eq

/-- A formula with a constant Jacobian. -/
theorem of_jacobian {E : Type*} [NormedAddCommGroup E] [NormedSpace ℝ E] [FiniteDimensional ℝ E]
    [MeasurableSpace E] [BorelSpace E] {m : Measure E} [m.IsAddHaarMeasure] {f : E → E}
    {f' : E → E →L[ℝ] E} {U : Set E} {j : ℝ} (hU : MeasurableSet U) (hf : Measurable f)
    (hd : ∀ x ∈ U, HasFDerivAt f (f' x) x) (hi : InjOn f U) (hj : 0 < j)
    (hdet : ∀ x ∈ U, |(f' x).det| = j) :
    Carries f (m.restrict U) (ENNReal.ofReal j)⁻¹ (m.restrict (f '' U)) := by
  refine ⟨hf, ?_⟩
  have h := map_withDensity_abs_det_fderiv_eq_addHaar m hU.nullMeasurableSet
    (fun x hx => (hd x hx).hasFDerivWithinAt) hi
  have h2 : (m.restrict U).withDensity (fun x => ENNReal.ofReal |(f' x).det|)
      = ENNReal.ofReal j • m.restrict U := by
    rw [← withDensity_const]
    refine withDensity_congr_ae ?_
    filter_upwards [ae_restrict_mem hU] with x hx
    rw [hdet x hx]
  rw [h2, Measure.map_smul _ hf.aemeasurable] at h
  rw [← h, smul_smul, ENNReal.inv_mul_cancel (by simpa using hj) ENNReal.ofReal_ne_top, one_smul]

end Carries

/-- Moving and stretching one uniform number: `a + b * u` is uniform from `a` to `a + b`. -/
theorem carries_line (a : ℝ) {b : ℝ} (hb : 0 < b) :
    Carries (fun u => a + b * u) unit (ENNReal.ofReal b)⁻¹ (volume.restrict (Icc a (a + b))) := by
  have h : Carries (fun u : ℝ => a + b * u) volume (ENNReal.ofReal b)⁻¹ volume := by
    refine ⟨by fun_prop, ?_⟩
    have h1 : (fun u : ℝ => a + b * u) = (fun x => a + x) ∘ (fun u => b * u) := rfl
    rw [h1, ← Measure.map_map (by fun_prop) (by fun_prop), Real.map_volume_mul_left hb.ne',
      Measure.map_smul _ (by fun_prop), (measurePreserving_add_left volume a).map_eq, abs_inv,
      abs_of_pos hb, ENNReal.ofReal_inv_of_pos hb]
  refine ((h.restrict (measurableSet_Ico (a := a) (b := a + b))).congr_source ?_).congr_target
    (restrict_Ico_eq_restrict_Icc)
  congr 1
  ext u
  simp only [mem_preimage, mem_Ico]
  constructor
  · rintro ⟨h1, h2⟩
    constructor <;> nlinarith
  · rintro ⟨h1, h2⟩
    constructor <;> nlinarith

/-- A point of the plane from its two coordinates. -/
def point2 (p : ℝ × ℝ) : E2 := !₂[p.1, p.2]

/-- A point of the space from its three coordinates. -/
def point3 (p : ℝ × ℝ × ℝ) : E3 := !₂[p.1, p.2.1, p.2.2]

theorem point2_preserving : MeasurePreserving point2 volume volume :=
  (PiLp.volume_preserving_toLp (Fin 2)).comp (volume_preserving_finTwoArrow ℝ).symm

theorem point3_preserving : MeasurePreserving point3 volume volume := by
  have h := (PiLp.volume_preserving_toLp (Fin 3)).comp
    ((volume_preserving_piFinSuccAbove (fun _ : Fin 3 => ℝ) 0).symm.comp
      ((MeasurePreserving.id (volume : Measure ℝ)).prod (volume_preserving_finTwoArrow ℝ).symm))
  convert h using 1
  funext p
  ext i
  fin_cases i <;> rfl

end Umbrella
