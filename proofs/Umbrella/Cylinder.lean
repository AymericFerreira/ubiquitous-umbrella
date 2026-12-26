import Umbrella.Curved
import Umbrella.Parts
import Umbrella.Turn

/-! # Cylinder (`cylinder.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Cylinder

/-- `Cylinder::at`: `level` goes from -0.5 at the bottom to 0.5 at the top. -/
noncomputable def at_ (height : ℝ) (center : E3) (r turn level : ℝ) : E3 :=
  !₂[center 0 + r * cosTurn turn, center 1 + r * sinTurn turn, center 2 + height * level]

/-- `Cylinder::inside`. -/
noncomputable def inside (radius height : ℝ) (center : E3) : ℝ × ℝ × ℝ → E3 :=
  fun (share, turn, level) => at_ height center (radius * √share) turn (level - 0.5)

/-- The points of the cylinder. -/
def solid (radius height : ℝ) (center : E3) : Set E3 :=
  {p | (p 0 - center 0) ^ 2 + (p 1 - center 1) ^ 2 ≤ radius ^ 2 ∧ |p 2 - center 2| ≤ height / 2}

/-- The square distances to the axis and the heights of the points of the cylinder. -/
noncomputable def Ω (radius height : ℝ) : Set (ℝ × ℝ) := Iic (radius ^ 2) ×ˢ Icc (-(height / 2)) (height / 2)

theorem measurableSet_Ω (radius height : ℝ) : MeasurableSet (Ω radius height) :=
  measurableSet_Iic.prod measurableSet_Icc

theorem solid_eq (radius height : ℝ) (center : E3) :
    {p | p - center ∈ turned (Ω radius height)} = solid radius height center := by
  ext p
  simp [turned, Ω, solid, abs_le]

/-- The square distance and the height are uniform. -/
theorem carries_profile {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    Carries (fun p : ℝ × ℝ => (radius ^ 2 * p.1, height * (p.2 - 0.5))) units2
      ((radius ^ 2)⁻¹ * height⁻¹) (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω radius height)) := by
  have h := (carries_line 0 (show 0 < radius ^ 2 by positivity)).prod
    (carries_line (-(height / 2)) hh)
  refine (h.congr_target ?_).congr_fun ?_
  · rw [Ω, prod_inter_prod, univ_inter, Ioi_inter_Iic, Measure.volume_eq_prod,
      ← Measure.prod_restrict, restrict_Ioc_eq_restrict_Icc, zero_add]
    congr 3; ring
  · rintro ⟨u, v⟩
    simp only [Prod.map, Prod.mk.injEq]
    constructor <;> ring

/-- `Cylinder::inside` gives a uniform point in the cylinder. -/
theorem inside_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform volume (solid radius height center) units3 (inside radius height center) := by
  have h := (carries_turn (measurableSet_Ω _ _) (carries_profile hr hh)).isUniform.shift center
    (measurePreserving_add_left volume center)
  rw [solid_eq] at h
  -- The Rust code takes the angle before the height.
  have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ => ((p.1, p.2.2), p.2.1)) units3 (units2.prod unit) :=
    (measurePreserving_prodAssoc unit unit unit).symm.comp
      ((MeasurePreserving.id unit).prod Measure.measurePreserving_swap)
  refine (h.comp_numbers e).congr_fun ?_
  rintro ⟨share, turn, level⟩
  have : √(radius ^ 2 * share) = radius * √share := by
    rw [sqrt_mul (by positivity), sqrt_sq hr.le]
  ext i
  fin_cases i <;> simp [inside, at_, turnSpace, this]

/-- `Cylinder::on_surface`. The value `side` is the share of the surface taken by the side. -/
noncomputable def onSurface (radius height : ℝ) (center : E3) : ℝ × ℝ × ℝ × ℝ → E3 :=
  fun (pick, turn, level, share) =>
    let side := 1 / (1 + radius / height)
    let level := level - 0.5
    let (rOfEnd, theEnd) := (radius * √share, withSign 0.5 level)
    let r := if pick < side then radius else rOfEnd
    at_ height center r turn (if pick < side then level else theEnd)

/-- The surface: the points of the cylinder that are on the side or on one of the two ends. -/
def surface (radius height : ℝ) (center : E3) : Set E3 :=
  {p | p ∈ solid radius height center ∧
    ((p 0 - center 0) ^ 2 + (p 1 - center 1) ^ 2 = radius ^ 2 ∨ |p 2 - center 2| = height / 2)}

/-- `Cylinder::on_surface` gives a uniform point on the side and the two ends. The size is the
area. -/
theorem onSurface_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform μHE[2] (surface radius height center) units4 (onSurface radius height center) := by
  have hpi := pi_pos
  have h1 := (carries_cylinderSide hr hh).comp
    (.of_measurePreserving (numbers_swap.comp numbers_drop_last))
  have h2 := (carries_two_sides (F := fun x => turnCurve (fun t => radius * √t) fun _ => height * x)
    (carries_flatEnd hr _) (carries_flatEnd hr _) (measurableSet_flatEnd _ _).nullMeasurableSet
    (measurableSet_flatEnd _ _).nullMeasurableSet (by
      refine (disjoint_left.2 fun p hp hq => ?_).aedisjoint
      have := hp.2.symm.trans hq.2
      linarith)).comp (.of_measurePreserving numbers_first_last)
  have hN : ∀ x, |x| = height / 2 →
      AEDisjoint μHE[2] (cylinderSide radius height) (flatEnd radius x) := fun x hx =>
    measure_mono_null (t := circle radius x)
      (fun p hp => ⟨by rw [hp.1.1, sqrt_sq hr.le], hp.2.2⟩) (circle_no_area radius x)
  have h := (carries_if (p := 1 / (1 + radius / height)) (C := (2 * π * radius * (height + radius))⁻¹)
    (by positivity) (by rw [div_le_one (by positivity)]; linarith [div_pos hr hh]) (by positivity)
    h1 h2 (by field_simp) (by field_simp; ring) (measurableSet_cylinderSide _ _).nullMeasurableSet
    ((measurableSet_flatEnd _ _).union (measurableSet_flatEnd _ _)).nullMeasurableSet
    (AEDisjoint.union_right_iff.2 ⟨hN _ (by rw [abs_of_neg] <;> linarith),
      hN _ (by rw [abs_of_pos] <;> linarith)⟩)).isUniform.shift center (shift_preserving 2 center)
  have hS : {p | p - center ∈ cylinderSide radius height ∪
      (flatEnd radius (height * -0.5) ∪ flatEnd radius (height * 0.5))}
      = surface radius height center := by
    ext p
    simp only [mem_ofPred_eq, mem_union, cylinderSide, flatEnd, surface, solid, PiLp.sub_apply,
      abs_eq (show 0 ≤ height / 2 by positivity)]
    have e1 : height * -0.5 = -(height / 2) := by ring
    have e2 : height * 0.5 = height / 2 := by ring
    rw [e1, e2]
    constructor
    · rintro (⟨a, b⟩ | ⟨a, b⟩ | ⟨a, b⟩)
      · exact ⟨⟨a.le, b⟩, .inl a⟩
      · exact ⟨⟨a, by rw [b, abs_neg, abs_of_pos (by positivity)]⟩, .inr (.inr b)⟩
      · exact ⟨⟨a, by rw [b, abs_of_pos (by positivity)]⟩, .inr (.inl b)⟩
    · rintro ⟨⟨a, b⟩, c | c | c⟩
      exacts [.inl ⟨c, b⟩, .inr (.inr ⟨a, c⟩), .inr (.inl ⟨a, c⟩)]
  rw [hS] at h
  refine h.congr_fun ?_
  rintro ⟨pick, turn, level, share⟩
  simp only [onSurface, Function.comp]
  split_ifs <;> ext i <;> fin_cases i <;> simp [at_, turnCurve]

end Umbrella.Cylinder
