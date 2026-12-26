import Umbrella.Flat

/-! # Rectangle (`rectangle.rs`) -/

open MeasureTheory Set

namespace Umbrella.Rectangle

/-- `Rectangle::at`: places a point of the unit square, centered on 0, in the rectangle. -/
def at_ (size center : E2) (x y : ℝ) : E2 := !₂[center 0 + size 0 * x, center 1 + size 1 * y]

/-- `Rectangle::inside`. -/
noncomputable def inside (size center : E2) : ℝ × ℝ → E2 := fun (x, y) =>
  at_ size center (x - 0.5) (y - 0.5)

/-- The points of the rectangle. -/
def solid (size center : E2) : Set E2 := {p | ∀ i, |p i - center i| ≤ size i / 2}

/-- `Rectangle::inside` gives a uniform point in the rectangle. -/
theorem inside_uniform {size : E2} (hs : ∀ i, 0 < size i) (center : E2) :
    IsUniform volume (solid size center) units2 (inside size center) := by
  have h := (carries_line (center 0 - size 0 / 2) (hs 0)).prod
    (carries_line (center 1 - size 1 / 2) (hs 1))
  rw [Measure.prod_restrict] at h
  have hS : MeasurableSet (solid size center) := by
    simp only [solid, ofPred_forall]
    exact .iInter fun i => measurableSet_le (by fun_prop) (by fun_prop)
  have h2 := (Carries.of_measurePreserving point2_preserving).restrict hS
  refine ((h2.congr_source ?_).comp h).isUniform.congr_fun ?_
  · rw [Measure.volume_eq_prod]
    congr 1
    ext ⟨x, y⟩
    simp only [solid, mem_preimage, mem_ofPred_eq, Fin.forall_fin_two, point2_zero, point2_one,
      abs_le, mem_prod, mem_Icc]
    constructor
    · rintro ⟨⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
    · rintro ⟨⟨_, _⟩, _, _⟩; refine ⟨⟨?_, ?_⟩, ?_, ?_⟩ <;> linarith
  · rintro ⟨x, y⟩
    ext i
    fin_cases i <;> simp [inside, at_] <;> ring

/-- Share of the outline taken by the two sides along x. -/
noncomputable def alongX (size : E2) : ℝ := 1 / (1 + size 1 / size 0)

/-- `Rectangle::on_surface`: the first number picks the two sides along x or the two others. -/
noncomputable def onSurface (size center : E2) : ℝ × ℝ × ℝ → E2 := fun (pick, x, y) =>
  let (x, y) := (x - 0.5, y - 0.5)
  if pick < alongX size then at_ size center x (withSign 0.5 y)
  else at_ size center (withSign 0.5 x) y

/-- The outline: the points of the rectangle that touch one of its sides. -/
def outline (size center : E2) : Set E2 :=
  {p | p ∈ solid size center ∧ ∃ i, |p i - center i| = size i / 2}

/-- The side along x at the relative height `y`. -/
def sideX (size center : E2) (y : ℝ) : Set E2 :=
  {p | |p 0 - center 0| ≤ size 0 / 2 ∧ p 1 = center 1 + size 1 * y}

/-- The side along y at the relative place `x`. -/
def sideY (size center : E2) (x : ℝ) : Set E2 :=
  {p | p 0 = center 0 + size 0 * x ∧ |p 1 - center 1| ≤ size 1 / 2}

theorem measurableSet_sideX (size center : E2) (y : ℝ) : MeasurableSet (sideX size center y) :=
  (measurableSet_le (f := fun p : E2 => |p 0 - center 0|) (g := fun _ => size 0 / 2) (by fun_prop)
    (by fun_prop)).inter (measurableSet_eq_fun (f := fun p : E2 => p 1) (by fun_prop) (by fun_prop))

theorem measurableSet_sideY (size center : E2) (x : ℝ) : MeasurableSet (sideY size center x) :=
  (measurableSet_eq_fun (f := fun p : E2 => p 0) (g := fun _ => center 0 + size 0 * x) (by fun_prop)
    (by fun_prop)).inter
  (measurableSet_le (f := fun p : E2 => |p 1 - center 1|) (by fun_prop) (by fun_prop))

theorem carries_sideX {size : E2} (hs : ∀ i, 0 < size i) (center : E2) (y : ℝ) :
    Carries (fun x => at_ size center (x - 0.5) y) unit (size 0)⁻¹
      (μHE[1].restrict (sideX size center y)) := by
  have h0 := hs 0
  have hd : dist (at_ size center (-0.5) y) (at_ size center 0.5 y) = size 0 := by
    rw [EuclideanSpace.dist_eq, Fin.sum_univ_two]
    have : dist (-(size 0 * 0.5)) (size 0 * 0.5) = size 0 := by
      rw [Real.dist_eq, abs_sub_comm, abs_of_pos] <;> linarith
    simp [at_, this, h0.le]
  have h := carries_onEdge (dist_pos.1 (hd ▸ h0))
  rw [hd] at h
  refine (h.congr_target ?_).congr_fun ?_
  · congr 1
    rw [segment_eq_image']
    ext p
    simp only [mem_image, sideX, mem_ofPred_eq, abs_le]
    constructor
    · rintro ⟨t, ⟨ht0, ht1⟩, rfl⟩
      simp [at_]
      constructor <;> nlinarith
    · rintro ⟨⟨h1, h2⟩, h3⟩
      refine ⟨(p 0 - center 0) / size 0 + 0.5, ⟨?_, ?_⟩, ?_⟩
      · have : -0.5 ≤ (p 0 - center 0) / size 0 := by rw [le_div_iff₀ h0]; linarith
        linarith
      · have : (p 0 - center 0) / size 0 ≤ 0.5 := by rw [div_le_iff₀ h0]; linarith
        linarith
      · ext i
        fin_cases i
        · simp [at_]; field_simp; ring
        · simp [at_, h3]
  · intro x
    ext i
    fin_cases i <;> simp [onEdge, at_]; ring

theorem carries_sideY {size : E2} (hs : ∀ i, 0 < size i) (center : E2) (x : ℝ) :
    Carries (fun y => at_ size center x (y - 0.5)) unit (size 1)⁻¹
      (μHE[1].restrict (sideY size center x)) := by
  have h0 := hs 1
  have hd : dist (at_ size center x (-0.5)) (at_ size center x 0.5) = size 1 := by
    rw [EuclideanSpace.dist_eq, Fin.sum_univ_two]
    have : dist (-(size 1 * 0.5)) (size 1 * 0.5) = size 1 := by
      rw [Real.dist_eq, abs_sub_comm, abs_of_pos] <;> linarith
    simp [at_, this, h0.le]
  have h := carries_onEdge (dist_pos.1 (hd ▸ h0))
  rw [hd] at h
  refine (h.congr_target ?_).congr_fun ?_
  · congr 1
    rw [segment_eq_image']
    ext p
    simp only [mem_image, sideY, mem_ofPred_eq, abs_le]
    constructor
    · rintro ⟨t, ⟨ht0, ht1⟩, rfl⟩
      simp [at_]
      constructor <;> nlinarith
    · rintro ⟨h3, h1, h2⟩
      refine ⟨(p 1 - center 1) / size 1 + 0.5, ⟨?_, ?_⟩, ?_⟩
      · have : -0.5 ≤ (p 1 - center 1) / size 1 := by rw [le_div_iff₀ h0]; linarith
        linarith
      · have : (p 1 - center 1) / size 1 ≤ 0.5 := by rw [div_le_iff₀ h0]; linarith
        linarith
      · ext i
        fin_cases i
        · simp [at_, h3]
        · simp [at_]; field_simp; ring
  · intro x
    ext i
    fin_cases i <;> simp [onEdge, at_]; ring

/-- A side along x and a side along y share only a corner. -/
theorem corner_null (size center : E2) (x y : ℝ) :
    AEDisjoint μHE[1] (sideX size center y) (sideY size center x) := by
  refine Set.Subsingleton.measure_zero ?_ _
  rintro p ⟨hp, hp'⟩ q ⟨hq, hq'⟩
  ext i
  fin_cases i
  · exact hp'.1.trans hq'.1.symm
  · exact hp.2.trans hq.2.symm

/-- `Rectangle::on_surface` gives a uniform point on the outline. The size is the length. -/
theorem onSurface_uniform {size : E2} (hs : ∀ i, 0 < size i) (center : E2) :
    IsUniform μHE[1] (outline size center) units3 (onSurface size center) := by
  have h0 := hs 0
  have h1 := hs 1
  have a1 := carries_two_sides (F := fun y x => at_ size center (x - 0.5) y)
    (carries_sideX hs center (-0.5)) (carries_sideX hs center 0.5)
    (measurableSet_sideX _ _ _).nullMeasurableSet (measurableSet_sideX _ _ _).nullMeasurableSet
    (by
      refine (disjoint_left.2 fun p hp hq => ?_).aedisjoint
      have := hp.2.symm.trans hq.2
      linarith)
  have a2 := carries_two_sides (F := fun x y => at_ size center x (y - 0.5))
    (carries_sideY hs center (-0.5)) (carries_sideY hs center 0.5)
    (measurableSet_sideY _ _ _).nullMeasurableSet (measurableSet_sideY _ _ _).nullMeasurableSet
    (by
      refine (disjoint_left.2 fun p hp hq => ?_).aedisjoint
      have := hp.1.symm.trans hq.1
      linarith)
  -- The first number of each pair is the one that gives the sign.
  have a1' := (a1.comp (.of_measurePreserving (Measure.measurePreserving_swap (μ := unit) (ν := unit))))
  have hp : alongX size = size 0 / (size 0 + size 1) := by unfold alongX; field_simp
  have h := carries_if (p := alongX size) (C := (2 * (size 0 + size 1))⁻¹) (by rw [hp]; positivity)
    (by rw [hp, div_le_one (by positivity)]; linarith) (by positivity) a1' a2
    (by rw [hp]; field_simp) (by rw [hp]; field_simp; ring)
    ((measurableSet_sideX _ _ _).union (measurableSet_sideX _ _ _)).nullMeasurableSet
    ((measurableSet_sideY _ _ _).union (measurableSet_sideY _ _ _)).nullMeasurableSet
    (by
      rw [AEDisjoint.union_left_iff, AEDisjoint.union_right_iff, AEDisjoint.union_right_iff]
      exact ⟨⟨corner_null _ _ _ _, corner_null _ _ _ _⟩, corner_null _ _ _ _, corner_null _ _ _ _⟩)
  refine (h.congr_target ?_).isUniform.congr_fun ?_
  · congr 1
    ext p
    simp only [outline, solid, sideX, sideY, mem_union, mem_ofPred_eq, Fin.exists_fin_two,
      Fin.forall_fin_two]
    have e : ∀ i, |p i - center i| = size i / 2 ↔
        p i = center i + size i * -0.5 ∨ p i = center i + size i * 0.5 := fun i => by
      rw [abs_eq (by have := hs i; positivity)]
      constructor
      · rintro (h | h); exacts [.inr (by linarith), .inl (by linarith)]
      · rintro (h | h); exacts [.inr (by linarith), .inl (by linarith)]
    have e0 := e 0
    have e1 := e 1
    constructor
    · rintro ((⟨h, h'⟩ | ⟨h, h'⟩) | (⟨h, h'⟩ | ⟨h, h'⟩))
      · exact ⟨⟨h, (e1.2 (.inl h')).le⟩, .inr (e1.2 (.inl h'))⟩
      · exact ⟨⟨h, (e1.2 (.inr h')).le⟩, .inr (e1.2 (.inr h'))⟩
      · exact ⟨⟨(e0.2 (.inl h)).le, h'⟩, .inl (e0.2 (.inl h))⟩
      · exact ⟨⟨(e0.2 (.inr h)).le, h'⟩, .inl (e0.2 (.inr h))⟩
    · rintro ⟨⟨h, h'⟩, h'' | h''⟩
      · rcases e0.1 h'' with a | a
        exacts [.inr (.inl ⟨a, h'⟩), .inr (.inr ⟨a, h'⟩)]
      · rcases e1.1 h'' with a | a
        exacts [.inl (.inl ⟨h, a⟩), .inl (.inr ⟨h, a⟩)]
  · rintro ⟨pick, x, y⟩
    simp [onSurface]

end Umbrella.Rectangle
