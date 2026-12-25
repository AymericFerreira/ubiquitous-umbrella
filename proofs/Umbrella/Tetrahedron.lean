import Umbrella.Triangle3D

/-! # Tetrahedron (`tetrahedron.rs`) -/

open MeasureTheory Set
open scoped ENNReal

namespace Umbrella

/-- `orient3d`: 6 times the volume of a tetrahedron, with a sign. It is 0 when the vertices are in
one plane. -/
def sixVolumes (a b c d : E3) : ℝ :=
  (b 0 - a 0) * ((c 1 - a 1) * (d 2 - a 2) - (c 2 - a 2) * (d 1 - a 1))
  - (b 1 - a 1) * ((c 0 - a 0) * (d 2 - a 2) - (c 2 - a 2) * (d 0 - a 0))
  + (b 2 - a 2) * ((c 0 - a 0) * (d 1 - a 1) - (c 1 - a 1) * (d 0 - a 0))

/-- The three gaps before the sorted numbers: from 0 to the lowest, to the middle one, to the
highest. -/
noncomputable def gaps (p : ℝ × ℝ × ℝ) : ℝ × ℝ × ℝ :=
  let (x, y, z) := p
  let low := min (min x y) z
  let middle := max (min x y) (min (max x y) z)
  let high := max (max x y) z
  (low, middle - low, high - middle)

/-- `in_tetrahedron`: three random numbers give a point in a tetrahedron. -/
noncomputable def inTetrahedron (a b c d : E3) (p : ℝ × ℝ × ℝ) : E3 :=
  a + (gaps p).1 • (b - a) + (gaps p).2.1 • (c - a) + (gaps p).2.2 • (d - a)

/-- The positive shares with a sum of at most 1. -/
def corner : Set (ℝ × ℝ × ℝ) := {p | 0 ≤ p.1 ∧ 0 ≤ p.2.1 ∧ 0 ≤ p.2.2 ∧ p.1 + p.2.1 + p.2.2 ≤ 1}

theorem measurable_gaps : Measurable gaps := by unfold gaps; fun_prop

/-! ## The sorted numbers

There are 6 orders for three numbers. All have the same chance, and in each one the gaps are
uniform. -/

/-- Swaps the first two numbers. -/
def swap12 (p : ℝ × ℝ × ℝ) : ℝ × ℝ × ℝ := (p.2.1, p.1, p.2.2)

/-- Swaps the last two numbers. -/
def swap23 (p : ℝ × ℝ × ℝ) : ℝ × ℝ × ℝ := (p.1, p.2.2, p.2.1)

theorem swap23_preserving {μ : Measure ℝ} [SFinite μ] :
    MeasurePreserving swap23 (μ.prod (μ.prod μ)) (μ.prod (μ.prod μ)) :=
  (MeasurePreserving.id μ).prod Measure.measurePreserving_swap

theorem swap12_preserving {μ : Measure ℝ} [SFinite μ] :
    MeasurePreserving swap12 (μ.prod (μ.prod μ)) (μ.prod (μ.prod μ)) :=
  (measurePreserving_prodAssoc μ μ μ).comp
    ((Measure.measurePreserving_swap.prod (MeasurePreserving.id μ)).comp
      (measurePreserving_prodAssoc μ μ μ).symm)

/-- The 6 ways to change the order. -/
def reorder : Fin 6 → ℝ × ℝ × ℝ → ℝ × ℝ × ℝ :=
  ![id, swap12, swap23, swap12 ∘ swap23, swap23 ∘ swap12, swap12 ∘ swap23 ∘ swap12]

theorem reorder_preserving (i : Fin 6) : MeasurePreserving (reorder i) units3 units3 := by
  fin_cases i
  exacts [.id _, swap12_preserving, swap23_preserving, swap12_preserving.comp swap23_preserving,
    swap23_preserving.comp swap12_preserving,
    swap12_preserving.comp (swap23_preserving.comp swap12_preserving)]

theorem gaps_swap12 (p : ℝ × ℝ × ℝ) : gaps (swap12 p) = gaps p := by
  simp only [gaps, swap12, min_comm p.2.1, max_comm p.2.1]

theorem gaps_swap23 (p : ℝ × ℝ × ℝ) : gaps (swap23 p) = gaps p := by
  obtain ⟨x, y, z⟩ := p
  have h1 : min (min x z) y = min (min x y) z := min_right_comm _ _ _
  have h3 : max (max x z) y = max (max x y) z := max_right_comm _ _ _
  have h2 : max (min x z) (min (max x z) y) = max (min x y) (min (max x y) z) := by
    rcases le_total x y with a | a <;> rcases le_total y z with b | b <;>
      rcases le_total x z with c | c <;> simp [a, b, c] <;> linarith
  simp only [gaps, swap23, h1, h2, h3]

theorem gaps_reorder (i : Fin 6) (p : ℝ × ℝ × ℝ) : gaps (reorder i p) = gaps p := by
  fin_cases i <;> simp [reorder, gaps_swap12, gaps_swap23]

/-- The numbers that are already sorted. -/
def sorted : Set (ℝ × ℝ × ℝ) := {p | p.1 < p.2.1 ∧ p.2.1 < p.2.2}

theorem measurableSet_sorted : MeasurableSet sorted :=
  (measurableSet_lt (f := fun p : ℝ × ℝ × ℝ => p.1) (g := fun p => p.2.1) (by fun_prop)
    (by fun_prop)).inter (measurableSet_lt (f := fun p : ℝ × ℝ × ℝ => p.2.1) (g := fun p => p.2.2)
      (by fun_prop) (by fun_prop))

theorem ae_units2_ne : ∀ᵐ p ∂units2, p.1 ≠ p.2 := by
  rw [units2_eq]
  exact ae_restrict_of_ae (ae_ne_graph (g := fun t => t) measurable_id)

/-- Almost all triples have exactly one order that sorts them. -/
theorem restrict_orders : units3 = Measure.sum fun i => units3.restrict (reorder i ⁻¹' sorted) := by
  rw [← Measure.restrict_iUnion]
  · refine (Measure.restrict_eq_self_of_ae_mem ?_).symm
    have h23 := ae_snd (μ := unit) ae_units2_ne
    have h12 := swap23_preserving.quasiMeasurePreserving.ae
      (swap12_preserving.quasiMeasurePreserving.ae h23)
    have h13 := swap12_preserving.quasiMeasurePreserving.ae h23
    filter_upwards [h23, h12, h13] with ⟨x, y, z⟩ h1 h2 h3
    simp only [swap12, swap23] at h1 h2 h3
    simp only [mem_iUnion, Fin.exists_fin_succ, reorder, sorted, mem_preimage, mem_ofPred_eq]
    simp [swap12, swap23]
    rcases lt_or_gt_of_ne h1 with a | a <;> rcases lt_or_gt_of_ne h2 with b | b <;>
      rcases lt_or_gt_of_ne h3 with c | c <;> simp [a, b, c, not_lt_of_gt]
  · intro i j hij
    rw [Function.onFun, disjoint_left]
    rintro ⟨x, y, z⟩ h1 h2
    fin_cases i <;> fin_cases j <;>
      simp [reorder, sorted, swap12, swap23] at hij h1 h2 <;> linarith [h1.1, h1.2, h2.1, h2.2]
  · exact fun i => (reorder_preserving i).measurable measurableSet_sorted

theorem carries_gaps : Carries gaps units3 6 (volume.restrict corner) := by
  refine ⟨measurable_gaps, by norm_num, ?_⟩
  have hi : ∀ i, Measure.map gaps (units3.restrict (reorder i ⁻¹' sorted))
      = volume.restrict corner := by
    intro i
    have h1 : gaps = gaps ∘ reorder i := funext fun p => (gaps_reorder i p).symm
    have h2 := (reorder_preserving i).restrict_preimage measurableSet_sorted
    rw [h1, ← Measure.map_map measurable_gaps (reorder_preserving i).measurable, h2.map_eq]
    -- On sorted numbers, the gaps are simple differences, and these keep the volume.
    let g : ℝ × ℝ × ℝ → ℝ × ℝ × ℝ := fun p => (p.1, -p.1 + p.2.1, -p.2.1 + p.2.2)
    have hg : MeasurePreserving g volume volume := by
      have s1 : MeasurePreserving (fun p : ℝ × ℝ × ℝ => (p.1, p.2.1, -p.2.1 + p.2.2)) volume volume :=
        (MeasurePreserving.id (volume : Measure ℝ)).prod
          (measurePreserving_prod_neg_add (volume : Measure ℝ) volume)
      have s2 : MeasurePreserving (fun p : ℝ × ℝ × ℝ => (p.1, -p.1 + p.2.1, p.2.2)) volume volume :=
        (measurePreserving_prodAssoc (volume : Measure ℝ) volume volume).comp
          (((measurePreserving_prod_neg_add (volume : Measure ℝ) volume).prod
            (MeasurePreserving.id (volume : Measure ℝ))).comp
          (measurePreserving_prodAssoc (volume : Measure ℝ) volume volume).symm)
      exact s2.comp s1
    have hu : units3 = volume.restrict (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1) := by
      rw [units3, units2, unit_eq_Ioo, Measure.prod_restrict, Measure.prod_restrict]; rfl
    have hq : MeasurableSet (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1) :=
      measurableSet_Ioo.prod (measurableSet_Ioo.prod measurableSet_Ioo)
    rw [hu, Measure.restrict_restrict measurableSet_sorted]
    have h3 : gaps =ᵐ[volume.restrict (sorted ∩ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)] g := by
      filter_upwards [ae_restrict_mem (measurableSet_sorted.inter hq)] with ⟨x, y, z⟩ hp
      obtain ⟨a, b⟩ := hp.1
      simp only at a b
      simp only [gaps, g, min_eq_left a.le, max_eq_right a.le, min_eq_left b.le, max_eq_right b.le,
        min_eq_left (a.trans b).le]
      simp only [Prod.mk.injEq, true_and]
      constructor <;> ring
    -- The sides of the corner have no volume.
    let inner : Set (ℝ × ℝ × ℝ) := {p | 0 < p.1 ∧ 0 < p.2.1 ∧ 0 < p.2.2 ∧ p.1 + p.2.1 + p.2.2 < 1}
    have hinner : g ⁻¹' inner = sorted ∩ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 := by
      ext ⟨x, y, z⟩
      simp only [g, inner, sorted, mem_preimage, mem_ofPred_eq, mem_inter_iff, mem_prod, mem_Ioo]
      constructor
      · rintro ⟨h1, h2, h3, h4⟩
        refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩, ⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
      · rintro ⟨⟨h1, h2⟩, ⟨h3, h4⟩, ⟨h5, h6⟩, h7, h8⟩
        refine ⟨?_, ?_, ?_, ?_⟩ <;> linarith
    have hne : inner =ᵐ[volume] corner := by
      have a1 : ∀ᵐ p : ℝ × ℝ × ℝ, p.1 ≠ 0 := ae_fst (Measure.ae_ne volume 0)
      have a2 : ∀ᵐ p : ℝ × ℝ × ℝ, p.2.1 ≠ 0 := ae_snd (μ := (volume : Measure ℝ))
        (ae_fst (Measure.ae_ne volume 0))
      have a3 : ∀ᵐ p : ℝ × ℝ × ℝ, p.2.2 ≠ 0 := ae_snd (μ := (volume : Measure ℝ))
        (ae_snd (μ := (volume : Measure ℝ)) (Measure.ae_ne volume 0))
      have a4 : ∀ᵐ p : ℝ × ℝ × ℝ, p.1 + p.2.1 + p.2.2 ≠ 1 := by
        have hm : MeasurableSet {p : ℝ × ℝ × ℝ | p.1 + p.2.1 + p.2.2 ≠ 1} :=
          (measurableSet_eq_fun (by fun_prop) (by fun_prop)).compl
        refine (Measure.ae_prod_iff_ae_ae hm).2 (.of_forall fun x => ?_)
        filter_upwards [ae_ne_graph (g := fun t => 1 - x - t) (by fun_prop)] with q hq h
        have h' : x + q.1 + q.2 = 1 := h
        exact hq (by linarith)
      filter_upwards [a1, a2, a3, a4] with p b1 b2 b3 b4
      constructor
      · rintro ⟨h1, h2, h3, h4⟩
        exact ⟨h1.le, h2.le, h3.le, h4.le⟩
      · rintro ⟨h1, h2, h3, h4⟩
        exact ⟨lt_of_le_of_ne h1 b1.symm, lt_of_le_of_ne h2 b2.symm, lt_of_le_of_ne h3 b3.symm,
          lt_of_le_of_ne h4 b4⟩
    have hinnerm : MeasurableSet inner :=
      (measurableSet_lt (f := fun _ : ℝ × ℝ × ℝ => (0 : ℝ)) (g := fun p => p.1) (by fun_prop)
        (by fun_prop)).inter
      ((measurableSet_lt (f := fun _ : ℝ × ℝ × ℝ => (0 : ℝ)) (g := fun p => p.2.1) (by fun_prop)
        (by fun_prop)).inter
      ((measurableSet_lt (f := fun _ : ℝ × ℝ × ℝ => (0 : ℝ)) (g := fun p => p.2.2) (by fun_prop)
        (by fun_prop)).inter
      (measurableSet_lt (f := fun p : ℝ × ℝ × ℝ => p.1 + p.2.1 + p.2.2) (g := fun _ => (1 : ℝ))
        (by fun_prop) (by fun_prop))))
    rw [Measure.map_congr h3, ← hinner, (hg.restrict_preimage hinnerm).map_eq,
      Measure.restrict_congr_set hne]
  conv_lhs => rw [restrict_orders]
  rw [Measure.map_sum measurable_gaps.aemeasurable, Measure.sum_fintype]
  simp_rw [hi]
  rw [Finset.sum_const, Finset.card_univ, Fintype.card_fin, ← Nat.cast_smul_eq_nsmul ℝ≥0∞]
  simp

/-! ## The tetrahedron -/

/-- A point of the space from three shares. -/
def fill (a u v w : E3) (p : ℝ × ℝ × ℝ) : E3 := a + p.1 • u + p.2.1 • v + p.2.2 • w

/-- The tetrahedron is made of the points with positive shares and a sum of at most 1. -/
theorem convexHull_tetrahedron (a b c d : E3) :
    convexHull ℝ {a, b, c, d} = fill a (b - a) (c - a) (d - a) '' corner := by
  apply subset_antisymm
  · refine convexHull_min ?_ ?_
    · rintro x (rfl | rfl | rfl | rfl)
      · exact ⟨(0, 0, 0), by simp [corner], by simp [fill]⟩
      · exact ⟨(1, 0, 0), by simp [corner], by simp [fill]⟩
      · exact ⟨(0, 1, 0), by simp [corner], by simp [fill]⟩
      · exact ⟨(0, 0, 1), by simp [corner], by simp [fill]⟩
    · rintro _ ⟨p, ⟨hp1, hp2, hp3, hp4⟩, rfl⟩ _ ⟨q, ⟨hq1, hq2, hq3, hq4⟩, rfl⟩ α β hα hβ hαβ
      refine ⟨(α * p.1 + β * q.1, α * p.2.1 + β * q.2.1, α * p.2.2 + β * q.2.2),
        ⟨by positivity, by positivity, by positivity, ?_⟩, ?_⟩
      · simp only; nlinarith
      · have : α = 1 - β := by linarith
        subst this
        simp only [fill]
        module
  · rintro _ ⟨⟨x, y, z⟩, ⟨h1, h2, h3, h4⟩, rfl⟩
    simp only at h1 h2 h3 h4
    refine mem_convexHull_of_exists_fintype ![1 - x - y - z, x, y, z] ![a, b, c, d] ?_ ?_ ?_ ?_
    · intro i; fin_cases i <;> simp <;> linarith
    · simp [Fin.sum_univ_four]; ring
    · intro i; fin_cases i <;> simp
    · simp [Fin.sum_univ_four, fill]
      module

/-- When the vertices are not in one plane, each point has its own three shares. -/
theorem fill_injective {a b c d : E3} (h : sixVolumes a b c d ≠ 0) :
    Function.Injective (fill a (b - a) (c - a) (d - a)) := by
  rintro ⟨x, y, z⟩ ⟨x', y', z'⟩ e
  have e0 := congrArg (fun p : E3 => p 0) e
  have e1 := congrArg (fun p : E3 => p 1) e
  have e2 := congrArg (fun p : E3 => p 2) e
  simp [fill] at e0 e1 e2
  have h1 : (x - x') * sixVolumes a b c d = 0 := by
    unfold sixVolumes
    linear_combination ((c 1 - a 1) * (d 2 - a 2) - (c 2 - a 2) * (d 1 - a 1)) * e0
      - ((c 0 - a 0) * (d 2 - a 2) - (c 2 - a 2) * (d 0 - a 0)) * e1
      + ((c 0 - a 0) * (d 1 - a 1) - (c 1 - a 1) * (d 0 - a 0)) * e2
  have h2 : (y - y') * sixVolumes a b c d = 0 := by
    unfold sixVolumes
    linear_combination -((b 1 - a 1) * (d 2 - a 2) - (b 2 - a 2) * (d 1 - a 1)) * e0
      + ((b 0 - a 0) * (d 2 - a 2) - (b 2 - a 2) * (d 0 - a 0)) * e1
      - ((b 0 - a 0) * (d 1 - a 1) - (b 1 - a 1) * (d 0 - a 0)) * e2
  have h3 : (z - z') * sixVolumes a b c d = 0 := by
    unfold sixVolumes
    linear_combination ((b 1 - a 1) * (c 2 - a 2) - (b 2 - a 2) * (c 1 - a 1)) * e0
      - ((b 0 - a 0) * (c 2 - a 2) - (b 2 - a 2) * (c 0 - a 0)) * e1
      + ((b 0 - a 0) * (c 1 - a 1) - (b 1 - a 1) * (c 0 - a 0)) * e2
  have k1 := (mul_eq_zero.1 h1).resolve_right h
  have k2 := (mul_eq_zero.1 h2).resolve_right h
  have k3 := (mul_eq_zero.1 h3).resolve_right h
  simp only [Prod.mk.injEq]
  refine ⟨?_, ?_, ?_⟩ <;> linarith

/-- Three shares with a constant density give a point with a constant density. -/
theorem carries_fill {a b c d : E3} (h : sixVolumes a b c d ≠ 0) :
    Carries (fill a (b - a) (c - a) (d - a)) volume |sixVolumes a b c d|⁻¹ volume := by
  -- The linear map that sends the three axes to the three sides.
  let M : Matrix (Fin 3) (Fin 3) ℝ := Matrix.of fun i j => ![(b - a) i, (c - a) i, (d - a) i] j
  let L : E3 →ₗ[ℝ] E3 := Matrix.toLpLin 2 2 M
  have hdet : LinearMap.det L = sixVolumes a b c d := by
    simp [L, M, Matrix.det_fin_three, sixVolumes]; ring
  have hL : Carries L volume |sixVolumes a b c d|⁻¹ volume := by
    refine ⟨L.continuous_of_finiteDimensional.measurable, by positivity, ?_⟩
    rw [Measure.map_linearMap_addHaar_eq_smul_addHaar _ (by rwa [hdet]), hdet, abs_inv]
  have h2 := (Carries.of_measurePreserving (measurePreserving_add_left volume a)).comp
    (hL.comp (.of_measurePreserving point3_preserving))
  rw [one_mul, mul_one] at h2
  refine h2.congr_fun ?_
  rintro ⟨x, y, z⟩
  ext i
  fin_cases i <;>
    simp [L, M, fill, Matrix.toLpLin_apply, Matrix.mulVec, dotProduct, Fin.sum_univ_three] <;> ring

/-- `in_tetrahedron` gives a uniform point in the tetrahedron. The constant is 1 divided by the
volume. -/
theorem carries_inTetrahedron {a b c d : E3} (h : sixVolumes a b c d ≠ 0) :
    Carries (inTetrahedron a b c d) units3 (|sixVolumes a b c d| / 6)⁻¹
      (volume.restrict (convexHull ℝ {a, b, c, d})) := by
  have h1 := (carries_fill h).restrict (T := convexHull ℝ {a, b, c, d})
    ((Set.toFinite _).isClosed_convexHull ℝ).measurableSet
  have hpre : fill a (b - a) (c - a) (d - a) ⁻¹' convexHull ℝ {a, b, c, d} = corner := by
    rw [convexHull_tetrahedron]; exact (fill_injective h).preimage_image _
  rw [hpre] at h1
  have := abs_pos.2 h
  exact (h1.comp carries_gaps).congr_const (by field_simp)

namespace Tetrahedron

/-- `Tetrahedron::inside`. -/
noncomputable def inside (a b c d : E3) : ℝ × ℝ × ℝ → E3 := inTetrahedron a b c d

/-- `Tetrahedron::inside` gives a uniform point in the tetrahedron. -/
theorem inside_uniform {a b c d : E3} (h : sixVolumes a b c d ≠ 0) :
    IsUniform volume (convexHull ℝ {a, b, c, d}) units3 (inside a b c d) :=
  (carries_inTetrahedron h).isUniform

/-- The vertices of each face. -/
def faces : Fin 4 → Fin 3 → Fin 4 := ![![1, 2, 3], ![0, 2, 3], ![0, 1, 3], ![0, 1, 2]]

/-- `Tetrahedron::on_surface`: the first number picks a face. The limits come from the areas. -/
noncomputable def onSurface (v : Fin 4 → E3) : ℝ × ℝ × ℝ → E3 := fun (pick, s, t) =>
  let area := fun k => triangleArea (v (faces k 0)) (v (faces k 1)) (v (faces k 2))
  let face := faces (partAt (limits area) pick)
  inTriangle (v (face 0)) (v (face 1)) (v (face 2)) (s, t)

/-- The surface: the four faces. -/
def surface (v : Fin 4 → E3) : Set E3 :=
  ⋃ k, convexHull ℝ {v (faces k 0), v (faces k 1), v (faces k 2)}

end Tetrahedron

/-- An edge has no area. -/
theorem edge_no_area {n : ℕ} (a b : EuclideanSpace ℝ (Fin n)) : μHE[2] (segment ℝ a b) = 0 := by
  refine (Measure.euclideanHausdorffMeasure_zero_or_top one_lt_two _).resolve_right ?_
  rw [Measure.euclideanHausdorffMeasure_def, smul_apply, ENNReal.smul_def, smul_eq_mul]
  have : (μH[(1 : ℕ)] : Measure (EuclideanSpace ℝ (Fin n))) (segment ℝ a b) = edist a b := by
    simp
  rw [this]
  exact ENNReal.mul_ne_top ENNReal.coe_ne_top (edist_ne_top _ _)

/-- Two faces of a tetrahedron share only an edge. -/
theorem faces_overlap {p q r s : E3} (h : sixVolumes p q r s ≠ 0) :
    μHE[2] (convexHull ℝ {p, q, r} ∩ convexHull ℝ {p, q, s}) = 0 := by
  refine measure_mono_null ?_ (edge_no_area p q)
  rw [convexHull_triangle, convexHull_triangle]
  rintro _ ⟨⟨⟨x, y⟩, ⟨h1, h2, h3⟩, rfl⟩, ⟨x', y'⟩, -, e⟩
  have : fill p (q - p) (r - p) (s - p) (x', 0, y') = fill p (q - p) (r - p) (s - p) (x, y, 0) := by
    simpa [fill] using e
  have := fill_injective h this
  simp only [Prod.mk.injEq] at this
  rw [segment_eq_image']
  simp only at h1 h2 h3
  refine ⟨x, ⟨h1, by linarith⟩, ?_⟩
  simp [← this.2.1]

/-- A tetrahedron with a volume has no flat face. -/
theorem face_area_ne_zero {p q r s : E3} (h : sixVolumes p q r s ≠ 0) : triangleArea p q r ≠ 0 := by
  intro h0
  have h1 : cross (q - p) (r - p) = 0 := by
    rw [triangleArea, div_eq_zero_iff] at h0
    exact norm_eq_zero.1 (h0.resolve_right two_ne_zero)
  have e0 := congrArg (fun p : E3 => p 0) h1
  have e1 := congrArg (fun p : E3 => p 1) h1
  have e2 := congrArg (fun p : E3 => p 2) h1
  simp [cross] at e0 e1 e2
  refine h ?_
  unfold sixVolumes
  linear_combination (s 0 - p 0) * e0 + (s 1 - p 1) * e1 + (s 2 - p 2) * e2

/-- `Tetrahedron::on_surface` gives a uniform point on the four faces. The size is the area. -/
theorem Tetrahedron.onSurface_uniform {v : Fin 4 → E3} (h : sixVolumes (v 0) (v 1) (v 2) (v 3) ≠ 0) :
    IsUniform μHE[2] (Tetrahedron.surface v) units3 (Tetrahedron.onSurface v) := by
  -- The order of the vertices only changes the sign of the volume.
  have p0 : sixVolumes (v 1) (v 2) (v 3) (v 0) ≠ 0 := fun e => h (by
    unfold sixVolumes at e ⊢; linear_combination -e)
  have p1 : sixVolumes (v 0) (v 2) (v 3) (v 1) ≠ 0 := fun e => h (by
    unfold sixVolumes at e ⊢; linear_combination e)
  have p2 : sixVolumes (v 0) (v 1) (v 3) (v 2) ≠ 0 := fun e => h (by
    unfold sixVolumes at e ⊢; linear_combination -e)
  have q01 : sixVolumes (v 2) (v 3) (v 1) (v 0) ≠ 0 := fun e => h (by
    unfold sixVolumes at e ⊢; linear_combination -e)
  have q02 : sixVolumes (v 1) (v 3) (v 2) (v 0) ≠ 0 := fun e => h (by
    unfold sixVolumes at e ⊢; linear_combination e)
  have r1 : ∀ x y z : E3, ({x, y, z} : Set E3) = {y, z, x} := fun x y z => by
    ext; simp only [mem_insert_iff, mem_singleton_iff]; tauto
  have r2 : ∀ x y z : E3, ({x, y, z} : Set E3) = {x, z, y} := fun x y z => by
    ext; simp only [mem_insert_iff, mem_singleton_iff]; tauto
  have o01 := faces_overlap q01
  have o02 := faces_overlap q02
  have o03 := faces_overlap p0
  have o12 : μHE[2] (convexHull ℝ {v 0, v 3, v 2} ∩ convexHull ℝ {v 0, v 3, v 1}) = 0 :=
    faces_overlap fun e => h (by unfold sixVolumes at e ⊢; linear_combination -e)
  have o13 := faces_overlap p1
  have o23 := faces_overlap p2
  refine triangles_uniform (r := 2) two_pos (fun k => triangleArea_pos ?_)
    (fun k => triangleArea_sq _ _ _) ?_
  · fin_cases k
    exacts [face_area_ne_zero p0, face_area_ne_zero p1, face_area_ne_zero p2, face_area_ne_zero h]
  · have key : ∀ j k : Fin 4, j < k →
        μHE[2] (convexHull ℝ {v (Tetrahedron.faces j 0), v (Tetrahedron.faces j 1),
          v (Tetrahedron.faces j 2)} ∩ convexHull ℝ {v (Tetrahedron.faces k 0),
          v (Tetrahedron.faces k 1), v (Tetrahedron.faces k 2)}) = 0 := by
      intro j k hjk
      fin_cases j <;> fin_cases k <;> simp at hjk
      · change μHE[2] (convexHull ℝ {v 1, v 2, v 3} ∩ convexHull ℝ {v 0, v 2, v 3}) = 0
        rw [r1 (v 1), r1 (v 0)]; exact o01
      · change μHE[2] (convexHull ℝ {v 1, v 2, v 3} ∩ convexHull ℝ {v 0, v 1, v 3}) = 0
        rw [r2 (v 1), r1 (v 0)]; exact o02
      · change μHE[2] (convexHull ℝ {v 1, v 2, v 3} ∩ convexHull ℝ {v 0, v 1, v 2}) = 0
        rw [r1 (v 0)]; exact o03
      · change μHE[2] (convexHull ℝ {v 0, v 2, v 3} ∩ convexHull ℝ {v 0, v 1, v 3}) = 0
        rw [r2 (v 0) (v 2), r2 (v 0) (v 1)]; exact o12
      · change μHE[2] (convexHull ℝ {v 0, v 2, v 3} ∩ convexHull ℝ {v 0, v 1, v 2}) = 0
        rw [r2 (v 0) (v 1)]; exact o13
      · exact o23
    intro j k hjk
    rcases lt_or_gt_of_ne hjk with h' | h'
    · exact key j k h'
    · exact (measure_congr (by rw [inter_comm])).trans (key k j h')

end Umbrella
