import Umbrella.Basic

/-!
# Refuse and try again

Some shapes make a candidate, test it, and make a new one when the test refuses it. Here `P` is the
law of the numbers of one candidate. The candidates are independent. This is the law of the first
candidate that passes the test.
-/

open MeasureTheory Set
open scoped ENNReal

namespace Umbrella

section

variable {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E]

/-- The first candidate that is in the set `A` of the accepted ones. If there is none, it is the
candidate 0. This happens with chance 0. -/
noncomputable def firstKept (A : Set Ω) (ω : ℕ → Ω) : Ω := by
  classical
  exact if h : ∃ n, ω n ∈ A then ω (Nat.find h) else ω 0

/-- All the candidates before `n` are refused, and the candidate `n` is in `B`. -/
def keptAt (A B : Set Ω) (n : ℕ) : Set (ℕ → Ω) := {ω | (∀ i < n, ω i ∉ A) ∧ ω n ∈ B}

omit [MeasurableSpace Ω] in
theorem keptAt_eq (A B : Set Ω) (n : ℕ) :
    keptAt A B n = Set.pi (Finset.range (n + 1)) fun i => if i < n then Aᶜ else B := by
  ext ω
  simp only [keptAt, mem_ofPred_eq, Set.mem_pi, Finset.coe_range, mem_Iio]
  constructor
  · rintro ⟨h1, h2⟩ i hi
    split_ifs with h
    · exact h1 i h
    · rwa [show i = n by omega]
  · intro h
    constructor
    · intro i hi
      have := h i (by omega)
      rwa [ite_eq_left hi] at this
    · have := h n (by omega)
      rwa [ite_eq_right (lt_irrefl n)] at this

theorem measurableSet_keptAt {A B : Set Ω} (hA : MeasurableSet A) (hB : MeasurableSet B) (n : ℕ) :
    MeasurableSet (keptAt A B n) := by
  rw [keptAt_eq]
  refine MeasurableSet.pi (Finset.countable_toSet _) fun i _ => ?_
  split_ifs
  exacts [hA.compl, hB]

omit [MeasurableSpace Ω] in
theorem firstKept_preimage (A B : Set Ω) :
    firstKept A ⁻¹' B = (⋃ n, keptAt A (A ∩ B) n) ∪ ((⋃ n, keptAt A A n)ᶜ ∩ {ω | ω 0 ∈ B}) := by
  classical
  have hex : ∀ ω : ℕ → Ω, ω ∈ ⋃ n, keptAt A A n ↔ ∃ n, ω n ∈ A := by
    intro ω
    rw [mem_iUnion]
    constructor
    · rintro ⟨n, h⟩; exact ⟨n, h.2⟩
    · intro h; exact ⟨Nat.find h, fun i hi => Nat.find_min h hi, Nat.find_spec h⟩
  ext ω
  rw [mem_union, mem_inter_iff, mem_compl_iff, hex]
  by_cases h : ∃ n, ω n ∈ A
  · have e : firstKept A ω = ω (Nat.find h) := by simp only [firstKept, dite_eq_left h]
    simp only [mem_preimage, e, h, not_true_eq_false, false_and, or_false, mem_iUnion]
    constructor
    · intro hB
      exact ⟨Nat.find h, fun i hi => Nat.find_min h hi, Nat.find_spec h, hB⟩
    · rintro ⟨n, h1, h2⟩
      have : Nat.find h = n := (Nat.find_eq_iff h).2 ⟨h2.1, h1⟩
      rw [this]; exact h2.2
  · have e : firstKept A ω = ω 0 := by simp only [firstKept, dite_eq_right h]
    simp only [mem_preimage, e, h, not_false_eq_true, true_and, mem_ofPred_eq, mem_iUnion]
    refine ⟨.inr, ?_⟩
    rintro (⟨n, -, h2⟩ | h2)
    · exact absurd ⟨n, h2.1⟩ h
    · exact h2

theorem measurable_firstKept {A : Set Ω} (hA : MeasurableSet A) : Measurable (firstKept A) := by
  intro B hB
  rw [firstKept_preimage]
  exact (MeasurableSet.iUnion fun n => measurableSet_keptAt hA (hA.inter hB) n).union
    ((MeasurableSet.iUnion fun n => measurableSet_keptAt hA hA n).compl.inter
      (measurable_pi_apply 0 hB))

variable {P : Measure Ω} [IsProbabilityMeasure P]

theorem keptAt_chance {A B : Set Ω} (hA : MeasurableSet A) (hB : MeasurableSet B) (n : ℕ) :
    Measure.infinitePi (fun _ : ℕ => P) (keptAt A B n) = P Aᶜ ^ n * P B := by
  rw [keptAt_eq, Measure.infinitePi_pi _ fun i _ => by split_ifs; exacts [hA.compl, hB],
    Finset.prod_range_succ, ite_eq_right (lt_irrefl n)]
  congr 1
  rw [Finset.prod_congr rfl (g := fun _ => P Aᶜ) fun i hi => by rw [ite_eq_left (Finset.mem_range.1 hi)]]
  simp

theorem keptAt_sum {A B : Set Ω} (hA : MeasurableSet A) (hB : MeasurableSet B) (hBA : B ⊆ A) :
    Measure.infinitePi (fun _ : ℕ => P) (⋃ n, keptAt A B n) = (P A)⁻¹ * P B := by
  rw [measure_iUnion _ fun n => measurableSet_keptAt hA hB n]
  · simp_rw [keptAt_chance hA hB]
    rw [ENNReal.tsum_mul_right, ENNReal.tsum_geometric, prob_compl_eq_one_sub hA,
      ENNReal.sub_sub_cancel ENNReal.one_ne_top prob_le_one]
  · intro m n hmn
    refine disjoint_left.2 fun ω h1 h2 => ?_
    rcases lt_or_gt_of_ne hmn with h | h
    · exact h2.1 m h (hBA h1.2)
    · exact h1.1 n h (hBA h2.2)

/-- **The law of the first accepted candidate.** It is the law of a candidate, limited to the
accepted ones, and divided by the chance to be accepted. -/
theorem firstKept_law {A : Set Ω} (hA : MeasurableSet A) (h0 : P A ≠ 0) :
    Measure.map (firstKept A) (Measure.infinitePi fun _ : ℕ => P) = (P A)⁻¹ • P.restrict A := by
  ext B hB
  have hnone : Measure.infinitePi (fun _ : ℕ => P) (⋃ n, keptAt A A n)ᶜ = 0 := by
    rw [prob_compl_eq_zero_iff (.iUnion fun n => measurableSet_keptAt hA hA n),
      keptAt_sum hA hA subset_rfl, ENNReal.inv_mul_cancel h0 (measure_ne_top _ _)]
  rw [Measure.map_apply (measurable_firstKept hA) hB, firstKept_preimage,
    measure_congr (union_ae_eq_left_of_ae_eq_empty
      (ae_eq_empty.2 (measure_mono_null inter_subset_left hnone))),
    keptAt_sum hA (hA.inter hB) inter_subset_left, smul_apply, Measure.restrict_apply hB,
    inter_comm, smul_eq_mul]

/-- **Refuse and try again, with any test.** If the accepted candidates have a constant density on
`S`, then the first accepted one is uniform in `S`. -/
theorem retry_uniform {size : Measure E} {S : Set E} {F : Ω → E} {A : Set Ω} {c : ℝ}
    (hA : MeasurableSet A) (h0 : P A ≠ 0) (h : Carries F (P.restrict A) c (size.restrict S)) :
    IsUniform size S (Measure.infinitePi fun _ : ℕ => P) (F ∘ firstKept A) := by
  refine .of_smul (c := (P A)⁻¹ * ENNReal.ofReal c) (h.measurable.comp (measurable_firstKept hA)) ?_
  rw [← Measure.map_map h.measurable (measurable_firstKept hA), firstKept_law hA h0,
    Measure.map_smul _ h.measurable.aemeasurable, h.map_eq, smul_smul]

/-- **Refuse the points outside.** If a candidate is uniform in `B`, and only the candidates in
`S` are kept, then the result is uniform in `S`. A mesh does this, with a set of small boxes as
`B`. -/
theorem retry_inside {size : Measure E} {S B : Set E} {F : Ω → E} (h : IsUniform size B P F)
    (hS : MeasurableSet S) (hSB : S ⊆ B) (h0 : size S ≠ 0) :
    IsUniform size S (Measure.infinitePi fun _ : ℕ => P) (F ∘ firstKept (F ⁻¹' S)) := by
  have h1 := (Carries.of_isUniform h).restrict hS
  rw [Measure.restrict_restrict hS, inter_eq_left.2 hSB] at h1
  refine retry_uniform (h.measurable hS) ?_ h1
  rw [h.chance hS, inter_eq_left.2 hSB]
  exact ENNReal.div_ne_zero.2 ⟨h0, h.size_ne_top⟩

end

end Umbrella
