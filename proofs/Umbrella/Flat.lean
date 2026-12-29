import Umbrella.Parts
import Umbrella.Turn

/-!
# Edges, triangles and tetrahedra (`flat.rs`)

`on_edge` and `in_triangle` work in the plane and in the space, so the proofs do too.
-/

open MeasureTheory Set
open scoped ENNReal

namespace Umbrella

section

variable {n : ℕ}

/-- `on_edge`: a point on a straight edge. -/
noncomputable def onEdge (a b : EuclideanSpace ℝ (Fin n)) (number : ℝ) : EuclideanSpace ℝ (Fin n) :=
  a + number • (b - a)

/-- `in_triangle`: two random numbers give a point in a triangle. -/
noncomputable def inTriangle (a b c : EuclideanSpace ℝ (Fin n)) :
    ℝ × ℝ → EuclideanSpace ℝ (Fin n) := fun (s, t) =>
  let (s, t) := if s + t > 1 then (1 - s, 1 - t) else (s, t)
  a + s • (b - a) + t • (c - a)

/-- The square of the area of the parallelogram on two vectors: `|u|² |v|² - (u · v)²`. -/
def gram (u v : EuclideanSpace ℝ (Fin n)) : ℝ :=
  (∑ i, u i ^ 2) * (∑ i, v i ^ 2) - (∑ i, u i * v i) ^ 2

/-! ## Edges -/

theorem isClosed_edge (a b : EuclideanSpace ℝ (Fin n)) : IsClosed (segment ℝ a b) := by
  rw [← convexHull_pair]; exact (Set.toFinite _).isClosed_convexHull ℝ

/-- `on_edge` gives a uniform point on the edge. The constant is 1 divided by the length. -/
theorem carries_onEdge {a b : EuclideanSpace ℝ (Fin n)} (hab : a ≠ b) :
    Carries (onEdge a b) unit (dist a b)⁻¹ (μHE[1].restrict (segment ℝ a b)) := by
  have hd : 0 < dist a b := dist_pos.2 hab
  have hm : Continuous (onEdge a b) := by unfold onEdge; fun_prop
  have hi : Function.Injective (onEdge a b) := fun s t h => by
    simp only [onEdge, add_right_inj] at h
    exact smul_left_injective ℝ (sub_ne_zero.2 hab.symm) h
  have h := curve_length (g := onEdge a b) (a := fun i _ => b i - a i) (J := fun _ => dist a b)
    (U := univ) isOpen_univ hm.measurable ?_ hi.injOn ?_ (fun _ _ => hd) continuousOn_const
  · have h1 := (Carries.of_density (μ := volume) MeasurableSet.univ hm.measurable h hd
      fun _ _ => rfl).restrict (isClosed_edge a b).measurableSet
    have hpre : onEdge a b ⁻¹' segment ℝ a b = Icc 0 1 := by
      rw [segment_eq_image']
      exact hi.preimage_image _
    rw [hpre, Measure.restrict_univ, Measure.restrict_restrict (isClosed_edge a b).measurableSet]
      at h1
    refine (h1.congr_source ?_).congr_target ?_
    · rw [unit, restrict_Ico_eq_restrict_Icc]
    · congr 1
      refine inter_eq_left.2 ?_
      rw [segment_eq_image']
      rintro _ ⟨t, -, rfl⟩
      exact ⟨t, trivial, rfl⟩
  · intro t _ i
    have := (((hasStrictDerivAt_id t).mul_const (b i - a i)).const_add (a i))
    simpa [onEdge] using this
  · intro t _
    rw [EuclideanSpace.dist_eq, Real.sq_sqrt (by positivity)]
    refine Finset.sum_congr rfl fun i _ => ?_
    rw [Real.dist_eq, sq_abs]; ring

/-! ## Triangles -/

/-- The half of the unit square below its diagonal. -/
def halfSquare : Set (ℝ × ℝ) := {p | 0 ≤ p.1 ∧ 0 ≤ p.2 ∧ p.1 + p.2 ≤ 1}

/-- Points above the diagonal are turned around the middle of the square. -/
noncomputable def fold (p : ℝ × ℝ) : ℝ × ℝ := if p.1 + p.2 > 1 then (1 - p.1, 1 - p.2) else p

theorem measurableSet_halfSquare : MeasurableSet halfSquare :=
  (measurableSet_le measurable_const measurable_fst).inter
    ((measurableSet_le measurable_const measurable_snd).inter
      (measurableSet_le (measurable_fst.add measurable_snd) measurable_const))

theorem carries_fold : Carries fold units2 2 (volume.restrict halfSquare) := by
  have hD : MeasurableSet {p : ℝ × ℝ | p.1 + p.2 > 1} :=
    measurableSet_lt measurable_const (by fun_prop)
  have hm : Measurable fold := Measurable.ite hD (by fun_prop) measurable_id
  refine ⟨hm, by norm_num, ?_⟩
  have hflip : MeasurePreserving (fun p : ℝ × ℝ => (1 - p.1, 1 - p.2)) volume volume :=
    (Measure.measurePreserving_sub_left (volume : Measure ℝ) 1).prod
      (Measure.measurePreserving_sub_left (volume : Measure ℝ) 1)
  have hdiag := ae_ne_graph (g := fun t => 1 - t) (by fun_prop)
  have h0 := ae_ne_graph (g := fun _ => 0) (by fun_prop)
  have h1 := ae_ne_line 0
  rw [units2_eq, ← Measure.restrict_add_restrict_compl
    (μ := volume.restrict (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)) hD, Measure.map_add _ _ hm]
  have e1 : Measure.map fold ((volume.restrict (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)).restrict
      {p | p.1 + p.2 > 1}) = volume.restrict halfSquare := by
    have : Measure.map fold ((volume.restrict (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)).restrict
        {p | p.1 + p.2 > 1}) = Measure.map (fun p : ℝ × ℝ => (1 - p.1, 1 - p.2))
          (volume.restrict ((fun p : ℝ × ℝ => (1 - p.1, 1 - p.2)) ⁻¹' halfSquare)) := by
      rw [Measure.restrict_restrict hD]
      have hs : ({p : ℝ × ℝ | p.1 + p.2 > 1} ∩ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 : Set (ℝ × ℝ))
          =ᵐ[volume] ((fun p : ℝ × ℝ => (1 - p.1, 1 - p.2)) ⁻¹' halfSquare : Set (ℝ × ℝ)) := by
        have h2 := ae_ne_graph (g := fun _ => 1) (by fun_prop)
        filter_upwards [hdiag, h2, ae_ne_line 1] with p hp hp1 hp2
        change (p.1 + p.2 > 1 ∧ (0 < p.1 ∧ p.1 < 1) ∧ (0 < p.2 ∧ p.2 < 1)) ↔
          (0 ≤ 1 - p.1 ∧ 0 ≤ 1 - p.2 ∧ (1 - p.1) + (1 - p.2) ≤ 1)
        constructor
        · rintro ⟨h, ⟨_, _⟩, _, _⟩
          refine ⟨?_, ?_, ?_⟩ <;> linarith
        · rintro ⟨h, h', h''⟩
          have a1 : p.1 < 1 := lt_of_le_of_ne (by linarith) hp1
          have a2 : p.2 < 1 := lt_of_le_of_ne (by linarith) hp2
          have a3 : p.1 + p.2 > 1 := lt_of_le_of_ne (by linarith) fun h => hp (by linarith)
          refine ⟨a3, ⟨?_, a1⟩, ?_, a2⟩ <;> linarith
      rw [← Measure.restrict_congr_set hs]
      refine Measure.map_congr ?_
      have hD' : MeasurableSet ({p : ℝ × ℝ | p.1 + p.2 > 1} ∩ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1) :=
        hD.inter (measurableSet_Ioo.prod measurableSet_Ioo)
      filter_upwards [ae_restrict_mem hD'] with p hp
      exact ite_eq_left hp.1
    rw [this]
    exact (hflip.restrict_preimage measurableSet_halfSquare).map_eq
  have e2 : Measure.map fold ((volume.restrict (Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)).restrict
      {p | p.1 + p.2 > 1}ᶜ) = volume.restrict halfSquare := by
    rw [Measure.restrict_restrict hD.compl]
    have hs : ({p : ℝ × ℝ | p.1 + p.2 > 1}ᶜ ∩ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1 : Set (ℝ × ℝ))
        =ᵐ[volume] halfSquare := by
      filter_upwards [h0, h1] with p hp1 hp2
      change (¬(p.1 + p.2 > 1) ∧ (0 < p.1 ∧ p.1 < 1) ∧ (0 < p.2 ∧ p.2 < 1)) ↔
        (0 ≤ p.1 ∧ 0 ≤ p.2 ∧ p.1 + p.2 ≤ 1)
      constructor
      · rintro ⟨h, ⟨_, _⟩, _, _⟩
        refine ⟨?_, ?_, ?_⟩ <;> linarith
      · rintro ⟨h, h', h''⟩
        have a1 : 0 < p.1 := lt_of_le_of_ne h (Ne.symm hp1)
        have a2 : 0 < p.2 := lt_of_le_of_ne h' (Ne.symm hp2)
        refine ⟨not_lt.2 h'', ⟨a1, ?_⟩, a2, ?_⟩ <;> linarith
    have hid : fold =ᵐ[volume.restrict ({p : ℝ × ℝ | p.1 + p.2 > 1}ᶜ ∩ Ioo (0 : ℝ) 1 ×ˢ Ioo (0 : ℝ) 1)] id := by
      filter_upwards [ae_restrict_mem (hD.compl.inter (measurableSet_Ioo.prod measurableSet_Ioo))]
        with p hp
      exact ite_eq_right hp.1
    rw [Measure.map_congr hid, Measure.map_id, Measure.restrict_congr_set hs]
  rw [e1, e2, ← two_smul ℝ≥0∞]
  simp

/-- The triangle is made of the points `a + s (b - a) + t (c - a)`, with positive `s` and `t`
and `s + t ≤ 1`. -/
theorem convexHull_triangle (a b c : EuclideanSpace ℝ (Fin n)) :
    convexHull ℝ {a, b, c} = (fun p : ℝ × ℝ => a + p.1 • (b - a) + p.2 • (c - a)) '' halfSquare := by
  apply subset_antisymm
  · refine convexHull_min ?_ ?_
    · rintro x (rfl | rfl | rfl)
      · exact ⟨(0, 0), ⟨le_rfl, le_rfl, by norm_num⟩, by simp⟩
      · exact ⟨(1, 0), ⟨zero_le_one, le_rfl, by norm_num⟩, by simp⟩
      · exact ⟨(0, 1), ⟨le_rfl, zero_le_one, by norm_num⟩, by simp⟩
    · rintro _ ⟨p, ⟨hp1, hp2, hp3⟩, rfl⟩ _ ⟨q, ⟨hq1, hq2, hq3⟩, rfl⟩ α β hα hβ hαβ
      refine ⟨(α * p.1 + β * q.1, α * p.2 + β * q.2), ⟨by positivity, by positivity, ?_⟩, ?_⟩
      · simp only; nlinarith
      · have : α = 1 - β := by linarith
        subst this
        simp only
        module
  · rintro _ ⟨⟨s, t⟩, ⟨h1, h2, h3⟩, rfl⟩
    simp only at h1 h2 h3
    refine mem_convexHull_of_exists_fintype ![1 - s - t, s, t] ![a, b, c] ?_ ?_ ?_ ?_
    · intro i; fin_cases i <;> simp <;> linarith
    · simp [Fin.sum_univ_three]; ring
    · intro i; fin_cases i <;> simp
    · simp only [Fin.sum_univ_three, Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.cons_val_two,
        Matrix.tail_cons, Matrix.head_cons]
      module

/-- A flat piece of surface: the start `a` plus a share of the vectors `u` and `v`. -/
def flat (a u v : EuclideanSpace ℝ (Fin n)) (p : ℝ × ℝ) : EuclideanSpace ℝ (Fin n) :=
  a + p.1 • u + p.2 • v

theorem continuous_flat (a u v : EuclideanSpace ℝ (Fin n)) : Continuous (flat a u v) := by
  unfold flat; fun_prop

/-- Two vectors with an area are not on one line: each point has its own two shares. -/
theorem flat_injective {a u v : EuclideanSpace ℝ (Fin n)} (hg : 0 < gram u v) :
    Function.Injective (flat a u v) := by
  rintro ⟨s, t⟩ ⟨s', t'⟩ h
  have hz : ∀ i, (s - s') * u i + (t - t') * v i = 0 := fun i => by
    have := congrArg (fun x : EuclideanSpace ℝ (Fin n) => x i) h
    simp [flat] at this
    linear_combination this
  have e1 : ∑ i, ((s - s') * u i + (t - t') * v i) * v i = 0 :=
    Finset.sum_eq_zero fun i _ => by rw [hz i, zero_mul]
  have e2 : ∑ i, ((s - s') * u i + (t - t') * v i) * u i = 0 :=
    Finset.sum_eq_zero fun i _ => by rw [hz i, zero_mul]
  have e1' : (s - s') * ∑ i, u i * v i + (t - t') * ∑ i, v i ^ 2 = 0 := by
    rw [← e1, Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun i _ => by ring
  have e2' : (s - s') * ∑ i, u i ^ 2 + (t - t') * ∑ i, u i * v i = 0 := by
    rw [← e2, Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun i _ => by ring
  have f1 : (s - s') * gram u v = 0 := by
    unfold gram; linear_combination (∑ i, v i ^ 2) * e2' - (∑ i, u i * v i) * e1'
  have f2 : (t - t') * gram u v = 0 := by
    unfold gram; linear_combination (∑ i, u i ^ 2) * e1' - (∑ i, u i * v i) * e2'
  have g1 := (mul_eq_zero.1 f1).resolve_right hg.ne'
  have g2 := (mul_eq_zero.1 f2).resolve_right hg.ne'
  simp only [Prod.mk.injEq]
  constructor <;> linarith

theorem measurableSet_flat {a u v : EuclideanSpace ℝ (Fin n)} (hg : 0 < gram u v) {T : Set (ℝ × ℝ)}
    (hT : MeasurableSet T) : MeasurableSet (flat a u v '' T) :=
  hT.image_of_continuousOn_injOn (continuous_flat a u v).continuousOn (flat_injective hg).injOn

/-- Uniform shares give a uniform point on the flat piece. The constant is 1 divided by the area of
the parallelogram on `u` and `v`. -/
theorem carries_flat {a u v : EuclideanSpace ℝ (Fin n)} {J : ℝ} (hJ : 0 < J)
    (hg : J ^ 2 = gram u v) {T : Set (ℝ × ℝ)} (hT : MeasurableSet T) :
    Carries (flat a u v) (volume.restrict T) J⁻¹ (μHE[2].restrict (flat a u v '' T)) := by
  have hg0 : 0 < gram u v := by rw [← hg]; positivity
  have hi := flat_injective (a := a) hg0
  have hG := continuous_flat a u v
  have h := surface_area (g := flat a u v) (L := fun i _ =>
      u i • ContinuousLinearMap.fst ℝ ℝ ℝ + v i • ContinuousLinearMap.snd ℝ ℝ ℝ)
    (J := fun _ => J) (U := univ) isOpen_univ hG.measurable ?_ hi.injOn ?_ (fun _ _ => hJ)
    continuousOn_const
  · have hC := measurableSet_flat (a := a) hg0 hT
    have h1 := (Carries.of_density (μ := volume) MeasurableSet.univ hG.measurable h hJ
      fun _ _ => rfl).restrict hC
    rwa [hi.preimage_image, Measure.restrict_univ, Measure.restrict_restrict hC,
      inter_eq_left.2 (image_mono (subset_univ T))] at h1
  · intro p _ i
    have h1 := HasStrictDerivAt.comp_fst (p := p) ((hasStrictDerivAt_id p.1).mul_const (u i))
    have h2 := HasStrictDerivAt.comp_snd (p := p) ((hasStrictDerivAt_id p.2).mul_const (v i))
    have := (h1.const_add (a i)).add h2
    rw [one_mul, one_mul] at this
    exact this
  · intro p _
    rw [hg]; simp [gram]

theorem units2_eq_Icc : units2 = volume.restrict (Icc (0 : ℝ) 1 ×ˢ Icc (0 : ℝ) 1) := by
  rw [units2, unit, restrict_Ico_eq_restrict_Icc, Measure.prod_restrict, Measure.volume_eq_prod]

/-- `in_triangle` gives a uniform point in the triangle, in the plane and in the space.
The constant is 1 divided by the area `J / 2`. -/
theorem carries_inTriangle {a b c : EuclideanSpace ℝ (Fin n)} {J : ℝ} (hJ : 0 < J)
    (hg : J ^ 2 = gram (b - a) (c - a)) :
    Carries (inTriangle a b c) units2 (J / 2)⁻¹ (μHE[2].restrict (convexHull ℝ {a, b, c})) := by
  have h := (carries_flat (a := a) hJ hg measurableSet_halfSquare).comp carries_fold
  refine ((h.congr_const (by field_simp)).congr_target ?_).congr_fun ?_
  · rw [convexHull_triangle]; rfl
  · rintro ⟨s, t⟩
    simp only [Function.comp, fold, inTriangle, flat]

/-- Two sides of a triangle share only their common vertex. -/
theorem sides_share_one_point {a b c : EuclideanSpace ℝ (Fin n)} (hg : 0 < gram (b - a) (c - a)) :
    (segment ℝ a b ∩ segment ℝ a c).Subsingleton := by
  have key : ∀ x ∈ segment ℝ a b ∩ segment ℝ a c, x = a := by
    rintro x ⟨h1, h2⟩
    rw [segment_eq_image'] at h1 h2
    obtain ⟨s, -, hs⟩ := h1
    obtain ⟨t, -, ht⟩ := h2
    have : flat a (b - a) (c - a) (s, 0) = flat a (b - a) (c - a) (0, t) := by
      simp only [flat, zero_smul, add_zero]; exact hs.trans ht.symm
    have := flat_injective hg this
    simp only [Prod.mk.injEq] at this
    rw [← hs, this.1]; simp
  exact fun x hx y hy => (key x hx).trans (key y hy).symm

theorem gram_rotate (a b c : EuclideanSpace ℝ (Fin n)) :
    gram (c - b) (a - b) = gram (b - a) (c - a) := by
  set u := b - a
  set v := c - a
  have h1 : c - b = v - u := by simp [u, v]
  have h2 : a - b = -u := by simp [u]
  have e1 : ∑ i, (v - u) i ^ 2 = ∑ i, v i ^ 2 - 2 * ∑ i, u i * v i + ∑ i, u i ^ 2 := by
    rw [Finset.mul_sum, ← Finset.sum_sub_distrib, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun i _ => by simp; ring
  have e2 : ∑ i, (-u) i ^ 2 = ∑ i, u i ^ 2 := Finset.sum_congr rfl fun i _ => by simp
  have e3 : ∑ i, (v - u) i * (-u) i = ∑ i, u i ^ 2 - ∑ i, u i * v i := by
    rw [← Finset.sum_sub_distrib]
    exact Finset.sum_congr rfl fun i _ => by simp; ring
  rw [h1, h2, gram, e1, e2, e3, gram]
  ring

instance : NullSingletonClass (μHE[1] : Measure (EuclideanSpace ℝ (Fin n))) where
  measure_singleton x := by
    have := Measure.nullSingletonClass_hausdorff (EuclideanSpace ℝ (Fin n)) (d := 1) one_pos
    simp [Measure.euclideanHausdorffMeasure_def]

/-- An edge has no area. -/
theorem edge_no_area (a b : EuclideanSpace ℝ (Fin n)) : μHE[2] (segment ℝ a b) = 0 := by
  refine (Measure.euclideanHausdorffMeasure_zero_or_top one_lt_two _).resolve_right ?_
  rw [Measure.euclideanHausdorffMeasure_def, smul_apply, ENNReal.smul_def, smul_eq_mul]
  have : (μH[(1 : ℕ)] : Measure (EuclideanSpace ℝ (Fin n))) (segment ℝ a b) = edist a b := by
    simp
  rw [this]
  exact ENNReal.mul_ne_top ENNReal.coe_ne_top (edist_ne_top _ _)

/-! ## Shapes made of edges or triangles -/

/-- **Outlines.** The edges are picked with limits made of their lengths. When two edges never
share more than one point, the point is uniform on all the edges together. -/
theorem edges_uniform {m : ℕ} {a b : Fin (m + 1) → EuclideanSpace ℝ (Fin n)}
    (hab : ∀ k, a k ≠ b k)
    (hd : ∀ j k, j ≠ k → (segment ℝ (a j) (b j) ∩ segment ℝ (a k) (b k)).Subsingleton) :
    IsUniform μHE[1] (⋃ k, segment ℝ (a k) (b k)) units2 (fun (pick, share) =>
      let edge := partAt (limits fun k => dist (a k) (b k)) pick
      onEdge (a edge) (b edge) share) :=
  parts_uniform (c := 1) (G := fun k => onEdge (a k) (b k)) one_pos (fun k => dist_pos.2 (hab k))
    (fun k => (carries_onEdge (hab k)).congr_const (by rw [one_mul]))
    (fun k => (isClosed_edge _ _).measurableSet.nullMeasurableSet)
    fun j k hjk => (hd j k hjk).measure_zero _

/-- **Shapes made of triangles.** The triangles are picked with limits made of their areas. When
two triangles never share more than a set of area 0, the point is uniform on all of them. -/
theorem triangles_uniform {m : ℕ} {a b c : Fin (m + 1) → EuclideanSpace ℝ (Fin n)}
    {size : Fin (m + 1) → ℝ} {r : ℝ} (hr : 0 < r) (h0 : ∀ k, 0 < size k)
    (hg : ∀ k, (r * size k) ^ 2 = gram (b k - a k) (c k - a k))
    (hd : Pairwise (Function.onFun (AEDisjoint μHE[2]) fun k => convexHull ℝ {a k, b k, c k})) :
    IsUniform μHE[2] (⋃ k, convexHull ℝ {a k, b k, c k}) units3 (fun (pick, s, t) =>
      let k := partAt (limits size) pick
      inTriangle (a k) (b k) (c k) (s, t)) :=
  parts_uniform (c := r / 2) (G := fun k => inTriangle (a k) (b k) (c k)) (by positivity) h0
    (fun k => (carries_inTriangle (mul_pos hr (h0 k)) (hg k)).congr_const (by ring_nf))
    (fun k => ((Set.toFinite _).isClosed_convexHull ℝ).measurableSet.nullMeasurableSet) hd

end

end Umbrella
