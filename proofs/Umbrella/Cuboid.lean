import Umbrella.Flat

/-! # Cuboid (`cuboid.rs`) -/

open MeasureTheory Set

namespace Umbrella.Cuboid

/-- `Cuboid::at`: places a point of the unit cube, centered on 0, in the cuboid. -/
def at_ (size center : E3) (x y z : ℝ) : E3 :=
  !₂[center 0 + size 0 * x, center 1 + size 1 * y, center 2 + size 2 * z]

/-- `Cuboid::inside`. -/
noncomputable def inside (size center : E3) : ℝ × ℝ × ℝ → E3 := fun (x, y, z) =>
  at_ size center (x - 0.5) (y - 0.5) (z - 0.5)

/-- The points of the cuboid. -/
def solid (size center : E3) : Set E3 := {p | ∀ i, |p i - center i| ≤ size i / 2}

/-- `Cuboid::inside` gives a uniform point in the cuboid. -/
theorem inside_uniform {size : E3} (hs : ∀ i, 0 < size i) (center : E3) :
    IsUniform volume (solid size center) units3 (inside size center) := by
  have h := (carries_line (center 0 - size 0 / 2) (hs 0)).prod
    ((carries_line (center 1 - size 1 / 2) (hs 1)).prod
      (carries_line (center 2 - size 2 / 2) (hs 2)))
  rw [Measure.prod_restrict, Measure.prod_restrict] at h
  have hS : MeasurableSet (solid size center) := by
    simp only [solid, ofPred_forall]
    exact .iInter fun i => measurableSet_le (by fun_prop) (by fun_prop)
  have h2 := (Carries.of_measurePreserving point3_preserving).restrict hS
  refine ((h2.congr_source ?_).comp h).isUniform.congr_fun ?_
  · rw [Measure.volume_eq_prod, Measure.volume_eq_prod]
    congr 1
    ext ⟨x, y, z⟩
    simp only [solid, mem_preimage, mem_ofPred_eq, Fin.forall_fin_succ, Fin.isValue, Fin.succ_zero_eq_one,
      Fin.succ_one_eq_two, point3_zero, point3_one, point3_two, abs_le, mem_prod, mem_Icc,
      IsEmpty.forall_iff, and_true]
    constructor
    · rintro ⟨⟨_, _⟩, ⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
    · rintro ⟨⟨_, _⟩, ⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
  · rintro ⟨x, y, z⟩
    ext i
    fin_cases i <;> simp [inside, at_] <;> ring

/-- Share of the surface taken by the faces across x, then across x or y. The Rust code first
divides the sizes by the largest one. -/
noncomputable def faceLimits (size : E3) : ℝ × ℝ :=
  let largest := max (max (size 0) (size 1)) (size 2)
  let (x, y, z) := (size 0 / largest, size 1 / largest, size 2 / largest)
  let total := y * z + x * z + x * y
  (y * z / total, (y * z + x * z) / total)

/-- `Cuboid::on_surface`: the first number picks a pair of faces. -/
noncomputable def onSurface (size center : E3) : ℝ × ℝ × ℝ × ℝ → E3 := fun (pick, x, y, z) =>
  let (x, y, z) := (x - 0.5, y - 0.5, z - 0.5)
  if pick < (faceLimits size).1 then at_ size center (halfWithSign x) y z
  else if pick < (faceLimits size).2 then at_ size center x (halfWithSign y) z
  else at_ size center x y (halfWithSign z)

/-- The surface: the points of the cuboid that touch one of its faces. -/
def surface (size center : E3) : Set E3 :=
  {p | p ∈ solid size center ∧ ∃ i, |p i - center i| = size i / 2}

/-- The face across the axis `i`, at the relative place `t`. -/
def face (size center : E3) (i : Fin 3) (t : ℝ) : Set E3 :=
  {p | p i = center i + size i * t ∧ ∀ l, l ≠ i → |p l - center l| ≤ size l / 2}

theorem measurableSet_face (size center : E3) (i : Fin 3) (t : ℝ) :
    MeasurableSet (face size center i t) := by
  have h : face size center i t = {p : E3 | p i = center i + size i * t} ∩
      ⋂ l, ⋂ (_ : l ≠ i), {p : E3 | |p l - center l| ≤ size l / 2} := by
    ext p; simp [face]
  rw [h]
  exact (measurableSet_eq_fun (by fun_prop) (by fun_prop)).inter
    (.iInter fun l => .iInter fun _ => measurableSet_le (by fun_prop) (by fun_prop))

/-- A point on a face, from two shares along the axes `j` and `k`. -/
noncomputable def onFace (size center : E3) (i j k : Fin 3) (t : ℝ) (q : ℝ × ℝ) : E3 :=
  WithLp.toLp 2 fun l => if l = i then center i + size i * t else
    if l = j then center j + size j * (q.1 - 0.5) else center k + size k * (q.2 - 0.5)

theorem carries_face {size : E3} (hs : ∀ i, 0 < size i) (center : E3) {i j k : Fin 3} (hij : i ≠ j)
    (hik : i ≠ k) (hjk : j ≠ k) (t : ℝ) :
    Carries (onFace size center i j k t) units2 (size j * size k)⁻¹
      (μHE[2].restrict (face size center i t)) := by
  have hall : ∀ l, l = i ∨ l = j ∨ l = k := by omega
  have hj := hs j
  have hk := hs k
  let a : E3 := onFace size center i j k t (0, 0)
  let u : E3 := EuclideanSpace.single j (size j)
  let v : E3 := EuclideanSpace.single k (size k)
  have hG : (size j * size k) ^ 2 = gram u v := by
    have : ∀ l, u l * v l = 0 := fun l => by
      simp only [u, v, PiLp.single_apply]
      split_ifs with h1 h2
      · exact absurd (h1.symm.trans h2) hjk
      all_goals simp
    simp only [gram, this]
    simp [u, v, PiLp.single_apply, mul_pow]
  have hflat : ∀ q, flat a u v q = onFace size center i j k t q := by
    intro q
    ext l
    rcases hall l with rfl | rfl | rfl
    · simp [flat, a, u, v, onFace, hij, hik]
    · simp [flat, a, u, v, onFace, hij.symm, hjk]; ring
    · simp [flat, a, u, v, onFace, hik.symm, hjk.symm]; ring
  have h := (carries_flat (a := a) (mul_pos hj hk) hG
    (measurableSet_Icc.prod measurableSet_Icc)).congr_source units2_eq_Icc.symm
  refine (h.congr_target ?_).congr_fun hflat
  congr 1
  ext p
  constructor
  · rintro ⟨⟨x, y⟩, ⟨⟨h1, h2⟩, h3, h4⟩, rfl⟩
    simp only at h1 h2 h3 h4
    rw [hflat]
    refine ⟨by simp [onFace], fun l hl => ?_⟩
    rcases (hall l).resolve_left hl with rfl | rfl
    · simp only [onFace, ite_eq_right hl, ite_true, abs_le]
      constructor <;> nlinarith
    · simp only [onFace, ite_eq_right hl, ite_eq_right hjk.symm, abs_le]
      constructor <;> nlinarith
  · rintro ⟨h1, h2⟩
    have hj' := abs_le.1 (h2 j hij.symm)
    have hk' := abs_le.1 (h2 k hik.symm)
    refine ⟨((p j - center j) / size j + 0.5, (p k - center k) / size k + 0.5),
      ⟨⟨?_, ?_⟩, ?_, ?_⟩, ?_⟩
    · have : -0.5 ≤ (p j - center j) / size j := by rw [le_div_iff₀ hj]; linarith
      simp only; linarith
    · have : (p j - center j) / size j ≤ 0.5 := by rw [div_le_iff₀ hj]; linarith
      simp only; linarith
    · have : -0.5 ≤ (p k - center k) / size k := by rw [le_div_iff₀ hk]; linarith
      simp only; linarith
    · have : (p k - center k) / size k ≤ 0.5 := by rw [div_le_iff₀ hk]; linarith
      simp only; linarith
    · rw [hflat]
      ext l
      rcases hall l with rfl | rfl | rfl
      · simp [onFace, h1]
      · simp [onFace, hij.symm]; field_simp; ring
      · simp [onFace, hik.symm, hjk.symm]; field_simp; ring

/-- Two faces across different axes share only an edge. -/
theorem faces_overlap {size : E3} (hs : ∀ i, 0 < size i) (center : E3) {i j : Fin 3} (hij : i ≠ j)
    (s t : ℝ) : AEDisjoint μHE[2] (face size center i s) (face size center j t) := by
  obtain ⟨k, hik, hjk⟩ : ∃ k : Fin 3, i ≠ k ∧ j ≠ k := by
    revert i j; decide
  have hall : ∀ l, l = i ∨ l = j ∨ l = k := by omega
  have hk := hs k
  let e (r : ℝ) : E3 := WithLp.toLp 2 fun l => if l = i then center i + size i * s else
    if l = j then center j + size j * t else center k + size k * r
  refine measure_mono_null ?_ (edge_no_area (e (-0.5)) (e 0.5))
  rintro p ⟨hp, hq⟩
  have hk' := abs_le.1 (hp.2 k hik.symm)
  rw [segment_eq_image']
  refine ⟨(p k - center k) / size k + 0.5, ⟨?_, ?_⟩, ?_⟩
  · have : -0.5 ≤ (p k - center k) / size k := by rw [le_div_iff₀ hk]; linarith
    linarith
  · have : (p k - center k) / size k ≤ 0.5 := by rw [div_le_iff₀ hk]; linarith
    linarith
  · ext l
    rcases hall l with rfl | rfl | rfl
    · simp [e, hp.1]
    · simp [e, hij.symm, hq.1]
    · simp [e, hik.symm, hjk.symm]; field_simp; ring

/-- The two faces across one axis. -/
theorem carries_two_faces {size : E3} (hs : ∀ i, 0 < size i) (center : E3) {i j k : Fin 3}
    (hij : i ≠ j) (hik : i ≠ k) (hjk : j ≠ k) :
    Carries (fun x : ℝ × ℝ × ℝ => onFace size center i j k (halfWithSign (x.1 - 0.5)) x.2) units3
      ((size j * size k)⁻¹ / 2)
      (μHE[2].restrict (face size center i (-0.5) ∪ face size center i 0.5)) :=
  carries_two_sides (F := onFace size center i j k) (carries_face hs center hij hik hjk _)
    (carries_face hs center hij hik hjk _) (measurableSet_face _ _ _ _).nullMeasurableSet
    (measurableSet_face _ _ _ _).nullMeasurableSet
    (by
      refine (disjoint_left.2 fun p hp hq => ?_).aedisjoint
      have := hp.1.symm.trans hq.1
      have := hs i
      linarith)

/-- `Cuboid::on_surface` gives a uniform point on the six faces. The size is the area. -/
theorem onSurface_uniform {size : E3} (hs : ∀ i, 0 < size i) (center : E3) :
    IsUniform μHE[2] (surface size center) units4 (onSurface size center) := by
  have h0 := hs 0
  have h1 := hs 1
  have h2 := hs 2
  let A := size 1 * size 2 + size 0 * size 2 + size 0 * size 1
  have hA : 0 < A := by positivity
  have hl : 0 < max (max (size 0) (size 1)) (size 2) := lt_max_of_lt_right h2
  have l1 : (faceLimits size).1 = size 1 * size 2 / A := by
    simp only [faceLimits, A]; field_simp
  have l2 : (faceLimits size).2 = (size 1 * size 2 + size 0 * size 2) / A := by
    simp only [faceLimits, A]; field_simp
  -- In Rust, the sign comes from x, from y or from z.
  have e1 : MeasurePreserving (fun x : ℝ × ℝ × ℝ => (x.2.1, x.1, x.2.2)) units3 units3 :=
    (measurePreserving_prodAssoc unit unit unit).comp
      ((Measure.measurePreserving_swap.prod (MeasurePreserving.id unit)).comp
        (measurePreserving_prodAssoc unit unit unit).symm)
  have e2 : MeasurePreserving (fun x : ℝ × ℝ × ℝ => (x.2.2, x.1, x.2.1)) units3 units3 :=
    Measure.measurePreserving_swap.comp (measurePreserving_prodAssoc unit unit unit).symm
  have f0 := carries_two_faces hs center (i := 0) (j := 1) (k := 2) (by decide) (by decide) (by decide)
  have f1 := (carries_two_faces hs center (i := 1) (j := 0) (k := 2) (by decide) (by decide)
    (by decide)).comp (.of_measurePreserving e1)
  have f2 := (carries_two_faces hs center (i := 2) (j := 0) (k := 1) (by decide) (by decide)
    (by decide)).comp (.of_measurePreserving e2)
  have hm : ∀ i, NullMeasurableSet (face size center i (-0.5) ∪ face size center i 0.5) μHE[2] :=
    fun i => ((measurableSet_face _ _ _ _).union (measurableSet_face _ _ _ _)).nullMeasurableSet
  have hd : ∀ i j, i ≠ j → AEDisjoint μHE[2] (face size center i (-0.5) ∪ face size center i 0.5)
      (face size center j (-0.5) ∪ face size center j 0.5) := fun i j hij => by
    rw [AEDisjoint.union_left_iff, AEDisjoint.union_right_iff, AEDisjoint.union_right_iff]
    exact ⟨⟨faces_overlap hs _ hij _ _, faces_overlap hs _ hij _ _⟩,
      faces_overlap hs _ hij _ _, faces_overlap hs _ hij _ _⟩
  have h := carries_if3 (p := (faceLimits size).1) (q := (faceLimits size).2) (C := (2 * A)⁻¹)
    (by rw [l1]; positivity) (by rw [l1, l2]; gcongr; linarith [mul_pos h0 h2])
    (by rw [l2, div_le_one hA]; simp only [A]; linarith [mul_pos h0 h1]) (by positivity) f0 f1 f2
    (by rw [l1]; field_simp) (by rw [l1, l2]; field_simp; ring)
    (by rw [l2]; field_simp; simp only [A]; ring) (hm 0) (hm 1) (hm 2) (hd 0 1 (by decide))
    (hd 0 2 (by decide)) (hd 1 2 (by decide))
  refine (h.congr_target ?_).isUniform.congr_fun ?_
  · congr 1
    ext p
    have e : ∀ i, |p i - center i| = size i / 2 ↔
        p i = center i + size i * -0.5 ∨ p i = center i + size i * 0.5 := fun i => by
      rw [abs_eq (by have := hs i; positivity)]
      constructor
      · rintro (h | h); exacts [.inr (by linarith), .inl (by linarith)]
      · rintro (h | h); exacts [.inr (by linarith), .inl (by linarith)]
    have e3 : ∀ i, p ∈ face size center i (-0.5) ∪ face size center i 0.5 ↔
        p ∈ solid size center ∧ |p i - center i| = size i / 2 := by
      intro i
      rw [e i]
      constructor
      · rintro (⟨h, h'⟩ | ⟨h, h'⟩)
        · refine ⟨fun l => ?_, .inl h⟩
          by_cases hl : l = i
          · rw [hl]; exact ((e i).2 (.inl h)).le
          · exact h' l hl
        · refine ⟨fun l => ?_, .inr h⟩
          by_cases hl : l = i
          · rw [hl]; exact ((e i).2 (.inr h)).le
          · exact h' l hl
      · rintro ⟨h, h' | h'⟩
        exacts [.inl ⟨h', fun l _ => h l⟩, .inr ⟨h', fun l _ => h l⟩]
    rw [mem_union, mem_union, e3, e3, e3]
    simp only [surface, mem_ofPred_eq, Fin.exists_fin_succ, Fin.isValue, Fin.succ_zero_eq_one,
      Fin.succ_one_eq_two, IsEmpty.exists_iff, or_false]
    tauto
  · rintro ⟨pick, x, y, z⟩
    simp only [onSurface, Function.comp]
    split_ifs <;> ext i <;> fin_cases i <;> simp [onFace, at_]

end Umbrella.Cuboid
