import Umbrella.Basic

/-!
# Shapes made of parts

One random number picks a part. The other numbers give a uniform point in this part.
When each part is picked with a chance equal to its share of the size, the point is uniform in
the whole shape.
-/

open MeasureTheory Set
open scoped ENNReal

namespace Umbrella

section

variable {X Ω E ι : Type*} [MeasurableSpace X] [MeasurableSpace Ω] [MeasurableSpace E] [Fintype ι]
  [MeasurableSpace ι] [MeasurableSingletonClass ι]

/-- The law of a point whose part `K` is picked first: the mix of the laws of the parts. -/
theorem map_parts {m : Measure X} {P : Measure Ω} [SFinite m] [SFinite P] {K : X → ι}
    {G : ι → Ω → E} (hK : Measurable K) (hG : ∀ k, Measurable (G k)) :
    Measurable (fun x : X × Ω => G (K x.1) x.2) ∧
    Measure.map (fun x : X × Ω => G (K x.1) x.2) (m.prod P)
      = ∑ k, m (K ⁻¹' {k}) • Measure.map (G k) P := by
  have hF : Measurable fun x : X × Ω => G (K x.1) x.2 := by
    have : Measurable fun y : ι × Ω => G y.1 y.2 := measurable_from_prod_countable_right hG
    exact this.comp (hK.prodMap measurable_id)
  refine ⟨hF, ?_⟩
  ext A hA
  rw [Measure.map_apply hF hA, Measure.prod_apply (hF hA)]
  have h1 : ∀ x, P (Prod.mk x ⁻¹' ((fun x : X × Ω => G (K x.1) x.2) ⁻¹' A))
      = (fun k => P (G k ⁻¹' A)) (K x) := fun x => rfl
  rw [lintegral_congr h1, ← lintegral_map (f := fun k => P (G k ⁻¹' A)) (measurable_of_finite _) hK, lintegral_fintype, sum_apply]
  refine Finset.sum_congr rfl fun k _ => ?_
  rw [Measure.map_apply hK (measurableSet_singleton k), smul_apply,
    Measure.map_apply (hG k) hA, smul_eq_mul, mul_comm]

/-- **Shapes made of parts.** The part `k` is picked with the chance `w k`, and `G k` is uniform on
the part `S k`. The product `w k * c k` is the same number `C` for all parts: this says that the
chances follow the sizes. The parts can share only a set of size 0. Then the point is uniform on
all the parts together. -/
theorem carries_parts {m : Measure X} {P : Measure Ω} [SFinite m] [SFinite P] {μ : Measure E}
    {K : X → ι} {G : ι → Ω → E} {S : ι → Set E} {w c : ι → ℝ} {C : ℝ} (hK : Measurable K)
    (hw : ∀ k, m (K ⁻¹' {k}) = ENNReal.ofReal (w k)) (hw0 : ∀ k, 0 ≤ w k) (hC0 : 0 ≤ C)
    (hG : ∀ k, Carries (G k) P (c k) (μ.restrict (S k))) (hC : ∀ k, w k * c k = C)
    (hS : ∀ k, NullMeasurableSet (S k) μ) (hd : Pairwise (Function.onFun (AEDisjoint μ) S)) :
    Carries (fun x : X × Ω => G (K x.1) x.2) (m.prod P) C (μ.restrict (⋃ k, S k)) := by
  obtain ⟨hF, h⟩ := map_parts (m := m) (P := P) hK fun k => (hG k).measurable
  refine ⟨hF, hC0, ?_⟩
  rw [h, Measure.restrict_iUnion_ae hd hS, Measure.sum_fintype, Finset.smul_sum]
  refine Finset.sum_congr rfl fun k _ => ?_
  rw [hw, (hG k).map_eq, smul_smul, ← ENNReal.ofReal_mul (hw0 k), hC]

end

/-- The chance that a random number is below `p`. -/
theorem unit_lt {p : ℝ} (h1 : p ≤ 1) : unit {x | x < p} = ENNReal.ofReal p := by
  have : Iio p ∩ Ico (0 : ℝ) 1 = Ico 0 p := by
    ext x
    simp only [mem_inter_iff, mem_Iio, mem_Ico]
    constructor
    · rintro ⟨h, h', -⟩; exact ⟨h', h⟩
    · rintro ⟨h, h'⟩; exact ⟨h', h, h'.trans_le h1⟩
  change unit (Iio p) = _
  rw [unit, Measure.restrict_apply measurableSet_Iio, this]
  simp

/-- **Shapes made of two parts**, with an `if` like in the Rust code. -/
theorem carries_if {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E] {P : Measure Ω} [SFinite P]
    {μ : Measure E} {F₁ F₂ : Ω → E} {S₁ S₂ : Set E} {p c₁ c₂ C : ℝ} (hp0 : 0 ≤ p) (hp1 : p ≤ 1)
    (hC0 : 0 ≤ C) (h₁ : Carries F₁ P c₁ (μ.restrict S₁)) (h₂ : Carries F₂ P c₂ (μ.restrict S₂))
    (hC₁ : p * c₁ = C) (hC₂ : (1 - p) * c₂ = C) (hS₁ : NullMeasurableSet S₁ μ)
    (hS₂ : NullMeasurableSet S₂ μ) (hd : AEDisjoint μ S₁ S₂) :
    Carries (fun x : ℝ × Ω => if x.1 < p then F₁ x.2 else F₂ x.2) (unit.prod P) C
      (μ.restrict (S₁ ∪ S₂)) := by
  classical
  have hm : MeasurableSet {x : ℝ | x < p} := measurableSet_Iio
  have h := carries_parts (m := unit) (P := P) (μ := μ) (K := fun x : ℝ => decide (x < p))
    (G := fun b => cond b F₁ F₂) (S := fun b => cond b S₁ S₂) (w := fun b => cond b p (1 - p))
    (c := fun b => cond b c₁ c₂) (C := C) (measurable_to_bool (by simpa [preimage] using hm))
    ?_ ?_ hC0 ?_ ?_ ?_ ?_
  · refine (h.congr_target ?_).congr_fun ?_
    · congr 1; ext x; simp [or_comm]
    · rintro ⟨x, ω⟩
      by_cases hx : x < p <;> simp [hx]
  · rintro (_ | _)
    · have : (fun x : ℝ => decide (x < p)) ⁻¹' {false} = {x | x < p}ᶜ := by ext x; simp
      rw [this, prob_compl_eq_one_sub hm, unit_lt hp1, Bool.cond_false, ENNReal.ofReal_sub _ hp0,
        ENNReal.ofReal_one]
    · have : (fun x : ℝ => decide (x < p)) ⁻¹' {true} = {x | x < p} := by ext x; simp
      rw [this, unit_lt hp1, Bool.cond_true]
  · rintro (_ | _) <;> simp [hp0, hp1]
  · rintro (_ | _); exacts [h₂, h₁]
  · rintro (_ | _); exacts [hC₂, hC₁]
  · rintro (_ | _); exacts [hS₂, hS₁]
  · rintro (_ | _) (_ | _) h
    · exact absurd rfl h
    · exact hd.symm
    · exact hd
    · exact absurd rfl h

/-- **Shapes made of three parts**, with two `if` like in the Rust code. -/
theorem carries_if3 {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E] {P : Measure Ω} [SFinite P]
    {μ : Measure E} {F₁ F₂ F₃ : Ω → E} {S₁ S₂ S₃ : Set E} {p q c₁ c₂ c₃ C : ℝ} (hp : 0 ≤ p)
    (hpq : p ≤ q) (hq : q ≤ 1) (hC0 : 0 ≤ C) (h₁ : Carries F₁ P c₁ (μ.restrict S₁))
    (h₂ : Carries F₂ P c₂ (μ.restrict S₂)) (h₃ : Carries F₃ P c₃ (μ.restrict S₃))
    (hC₁ : p * c₁ = C) (hC₂ : (q - p) * c₂ = C) (hC₃ : (1 - q) * c₃ = C)
    (hS₁ : NullMeasurableSet S₁ μ) (hS₂ : NullMeasurableSet S₂ μ) (hS₃ : NullMeasurableSet S₃ μ)
    (hd₁₂ : AEDisjoint μ S₁ S₂) (hd₁₃ : AEDisjoint μ S₁ S₃) (hd₂₃ : AEDisjoint μ S₂ S₃) :
    Carries (fun x : ℝ × Ω => if x.1 < p then F₁ x.2 else if x.1 < q then F₂ x.2 else F₃ x.2)
      (unit.prod P) C (μ.restrict (S₁ ∪ S₂ ∪ S₃)) := by
  classical
  let K : ℝ → Fin 3 := fun x => if x < p then 0 else if x < q then 1 else 2
  have hK : Measurable K := Measurable.ite measurableSet_Iio measurable_const
    (Measurable.ite measurableSet_Iio measurable_const measurable_const)
  have k0 : K ⁻¹' {0} ∩ Ico 0 1 = Ico 0 p := by
    ext x
    simp only [K, mem_inter_iff, mem_preimage, mem_singleton_iff, mem_Ico]
    split_ifs with a b
    · simp; intros; constructor <;> intros <;> linarith
    · simp; intros; linarith
    · simp; intros; linarith
  have k1 : K ⁻¹' {1} ∩ Ico 0 1 = Ico p q := by
    ext x
    simp only [K, mem_inter_iff, mem_preimage, mem_singleton_iff, mem_Ico]
    split_ifs with a b
    · simp; intros; linarith
    · simp; exact ⟨fun h => ⟨by linarith, b⟩, fun h => ⟨by linarith, by linarith⟩⟩
    · simp; intros; linarith
  have k2 : K ⁻¹' {2} ∩ Ico 0 1 = Ico q 1 := by
    ext x
    simp only [K, mem_inter_iff, mem_preimage, mem_singleton_iff, mem_Ico]
    split_ifs with a b
    · simp; intros; linarith
    · simp; intros; linarith
    · simp; intros; constructor <;> intros <;> linarith
  have h := carries_parts (m := unit) (P := P) (μ := μ) (K := K) (G := ![F₁, F₂, F₃])
    (S := ![S₁, S₂, S₃]) (w := ![p, q - p, 1 - q]) (c := ![c₁, c₂, c₃]) (C := C) hK
    ?_ ?_ hC0 ?_ ?_ ?_ ?_
  · refine (h.congr_target ?_).congr_fun ?_
    · congr 1; ext x; simp [Fin.exists_fin_succ, or_assoc]
    · rintro ⟨x, ω⟩
      simp only [K]
      split_ifs <;> rfl
  · intro k
    rw [unit, Measure.restrict_apply (hK (measurableSet_singleton k))]
    fin_cases k
    · change volume (K ⁻¹' {0} ∩ _) = _; rw [k0]; simp
    · change volume (K ⁻¹' {1} ∩ _) = _; rw [k1]; simp
    · change volume (K ⁻¹' {2} ∩ _) = _; rw [k2]; simp
  · intro k; fin_cases k <;> simp <;> linarith
  · intro k; fin_cases k; exacts [h₁, h₂, h₃]
  · intro k; fin_cases k; exacts [hC₁, hC₂, hC₃]
  · intro k; fin_cases k; exacts [hS₁, hS₂, hS₃]
  · intro j k hjk
    fin_cases j <;> fin_cases k <;> first | exact absurd rfl hjk | assumption | (exact AEDisjoint.symm ‹_›)

/-- In Rust, `0.5f64.copysign(x)`: one half, with the sign of `x`. -/
noncomputable def halfWithSign (x : ℝ) : ℝ := if x < 0 then -0.5 else 0.5

/-- **Two sides of the same size.** The sign of a centered random number picks the side. -/
theorem carries_two_sides {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E] {P : Measure Ω}
    [SFinite P] {μ : Measure E} {F : ℝ → Ω → E} {S₁ S₂ : Set E} {c : ℝ}
    (h₁ : Carries (F (-0.5)) P c (μ.restrict S₁)) (h₂ : Carries (F 0.5) P c (μ.restrict S₂))
    (hS₁ : NullMeasurableSet S₁ μ) (hS₂ : NullMeasurableSet S₂ μ) (hd : AEDisjoint μ S₁ S₂) :
    Carries (fun x : ℝ × Ω => F (halfWithSign (x.1 - 0.5)) x.2) (unit.prod P) (c / 2)
      (μ.restrict (S₁ ∪ S₂)) := by
  refine (carries_if (p := 1 / 2) (by norm_num) (by norm_num) (div_nonneg h₁.nonneg two_pos.le) h₁ h₂
    (by ring) (by ring) hS₁ hS₂ hd).congr_fun ?_
  rintro ⟨x, ω⟩
  have : x - 0.5 < 0 ↔ x < 1 / 2 := by constructor <;> intro <;> linarith
  simp only [halfWithSign, this]
  split_ifs <;> rfl

/-! ## Parts picked with limits, like in `flat.rs` -/

section Limits

variable {n : ℕ}

/-- `to_limits`: the share of all the parts up to this one. -/
noncomputable def limits (size : Fin (n + 1) → ℝ) (k : Fin (n + 1)) : ℝ :=
  (∑ i with i ≤ k, size i) / ∑ i, size i

/-- `part_at`: the number of limits that are not above the random number. In Rust, the last limit
is 1 and the number is smaller, so the result is always a part. In Lean, `min` makes this clear. -/
noncomputable def partAt (limits : Fin (n + 1) → ℝ) (number : ℝ) : Fin (n + 1) :=
  ⟨min (Finset.univ.filter fun k => limits k ≤ number).card n, by omega⟩

/-- The share of the parts before this one. -/
noncomputable def start (size : Fin (n + 1) → ℝ) (k : Fin (n + 1)) : ℝ :=
  (∑ i with i < k, size i) / ∑ i, size i

variable {size : Fin (n + 1) → ℝ}

theorem limits_eq (k : Fin (n + 1)) : limits size k = start size k + size k / ∑ i, size i := by
  have : (Finset.univ.filter fun i => i ≤ k) = insert k (Finset.univ.filter fun i => i < k) := by
    ext i; simp [le_iff_eq_or_lt]
  rw [limits, start, this, Finset.sum_insert (by simp)]
  ring

theorem partAt_eq (h0 : ∀ k, 0 ≤ size k) {x : ℝ} {k : Fin (n + 1)} (h1 : start size k ≤ x)
    (h2 : x < limits size k) : partAt (limits size) x = k := by
  have hT : 0 ≤ ∑ i, size i := Finset.sum_nonneg fun i _ => h0 i
  have : (Finset.univ.filter fun i => limits size i ≤ x) = Finset.Iio k := by
    ext i
    simp only [Finset.mem_filter, Finset.mem_univ, true_and, Finset.mem_Iio]
    constructor
    · intro hi
      by_contra hik
      refine absurd (hi.trans_lt h2) (not_lt.2 ?_)
      refine div_le_div_of_nonneg_right (Finset.sum_le_sum_of_subset_of_nonneg ?_ fun i _ _ => h0 i) hT
      intro j hj
      simp only [Finset.mem_filter, Finset.mem_univ, true_and] at hj ⊢
      exact hj.trans (not_lt.1 hik)
    · intro hi
      refine le_trans ?_ h1
      refine div_le_div_of_nonneg_right (Finset.sum_le_sum_of_subset_of_nonneg ?_ fun i _ _ => h0 i) hT
      intro j hj
      simp only [Finset.mem_filter, Finset.mem_univ, true_and] at hj ⊢
      exact hj.trans_lt hi
  ext
  simp only [partAt, this, Fin.card_Iio]
  omega

theorem exists_part (hT : 0 < ∑ i, size i) {x : ℝ} (hx : x ∈ Ico (0 : ℝ) 1) :
    ∃ k, start size k ≤ x ∧ x < limits size k := by
  have hlast : x < limits size (Fin.last n) := by
    have : (Finset.univ.filter fun i => i ≤ Fin.last n) = Finset.univ := by
      ext i; simp [Fin.le_last]
    rw [limits, this, div_self hT.ne']
    exact hx.2
  have hne : (Finset.univ.filter fun k => x < limits size k).Nonempty := ⟨Fin.last n, by simpa⟩
  let k := (Finset.univ.filter fun k => x < limits size k).min' hne
  have hk : x < limits size k := by simpa using Finset.min'_mem _ hne
  refine ⟨k, ?_, hk⟩
  rcases Nat.eq_zero_or_pos k.val with h | h
  · have : (Finset.univ.filter fun i => i < k) = ∅ := by
      ext i; simp [Fin.lt_def, h]
    rw [start, this, Finset.sum_empty, zero_div]
    exact hx.1
  · let j : Fin (n + 1) := ⟨k.val - 1, by omega⟩
    have hj : (Finset.univ.filter fun i => i < k) = Finset.univ.filter fun i => i ≤ j := by
      ext i; simp only [Finset.mem_filter, Finset.mem_univ, true_and, Fin.lt_def, Fin.le_def, j]
      omega
    rw [start, hj]
    by_contra h'
    have h2 : j ∈ Finset.univ.filter fun k => x < limits size k := by
      simpa using (not_le.1 h' : x < limits size j)
    have h3 : k ≤ j := Finset.min'_le _ _ h2
    simp only [Fin.le_def, j] at h3
    omega

theorem measurable_partAt (l : Fin (n + 1) → ℝ) : Measurable (partAt l) := by
  have h1 : Measurable fun x : ℝ => (Finset.univ.filter fun k => l k ≤ x).card := by
    simp_rw [Finset.card_filter]
    exact Finset.measurable_sum _ fun k _ =>
      Measurable.ite measurableSet_Ici measurable_const measurable_const
  have h2 : Measurable fun m : ℕ => (⟨min m n, by omega⟩ : Fin (n + 1)) := measurable_from_nat
  exact h2.comp h1

/-- Each part is picked with a chance equal to its share. -/
theorem unit_partAt (h0 : ∀ k, 0 ≤ size k) (hT : 0 < ∑ i, size i) (k : Fin (n + 1)) :
    unit (partAt (limits size) ⁻¹' {k}) = ENNReal.ofReal (size k / ∑ i, size i) := by
  have hs : 0 ≤ start size k := div_nonneg (Finset.sum_nonneg fun i _ => h0 i) hT.le
  have hl : limits size k ≤ 1 := by
    rw [limits, div_le_one hT]
    exact Finset.sum_le_sum_of_subset_of_nonneg (Finset.filter_subset _ _) fun i _ _ => h0 i
  have : partAt (limits size) ⁻¹' {k} ∩ Ico 0 1 = Ico (start size k) (limits size k) := by
    ext x
    constructor
    · rintro ⟨hx, hx'⟩
      obtain ⟨k', h1, h2⟩ := exists_part hT hx'
      have := (partAt_eq h0 h1 h2).symm.trans hx
      subst this
      exact ⟨h1, h2⟩
    · rintro ⟨h1, h2⟩
      exact ⟨partAt_eq h0 h1 h2, hs.trans h1, h2.trans_le hl⟩
  rw [unit, Measure.restrict_apply (measurable_partAt _ (measurableSet_singleton k)), this,
    Real.volume_Ico, limits_eq]
  congr 1
  ring

/-- **Shapes made of many parts.** The Rust code picks the part `k` with `part_at`, from the limits
that `to_limits` makes of the sizes. If `G k` is uniform on the part `S k`, and the parts share
only sets of size 0, then the point is uniform on all the parts together. -/
theorem parts_uniform {Ω E : Type*} [MeasurableSpace Ω] [MeasurableSpace E] {P : Measure Ω}
    [IsProbabilityMeasure P] {μ : Measure E} {G : Fin (n + 1) → Ω → E} {S : Fin (n + 1) → Set E}
    {c : ℝ} (hc : 0 < c) (h0 : ∀ k, 0 < size k)
    (hG : ∀ k, Carries (G k) P (c * size k)⁻¹ (μ.restrict (S k)))
    (hS : ∀ k, NullMeasurableSet (S k) μ) (hd : Pairwise (Function.onFun (AEDisjoint μ) S)) :
    IsUniform μ (⋃ k, S k) (unit.prod P)
      (fun x : ℝ × Ω => G (partAt (limits size) x.1) x.2) := by
  have hT : 0 < ∑ i, size i := Finset.sum_pos (fun i _ => h0 i) Finset.univ_nonempty
  refine (carries_parts (C := (c * ∑ i, size i)⁻¹) (w := fun k => size k / ∑ i, size i)
    (measurable_partAt _) (unit_partAt (fun k => (h0 k).le) hT) (fun k => ?_) (by positivity) hG
    (fun k => ?_) hS hd).isUniform
  · have := h0 k; positivity
  · have := (h0 k).ne'
    field_simp

end Limits

end Umbrella
