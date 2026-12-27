import Umbrella.Cylinder
import Umbrella.Sphere

/-! # Capsule (`capsule.rs`) -/

open MeasureTheory Set Real

namespace Umbrella.Capsule

/-- `Capsule::on_cylinder`: a distance to the axis and a height. -/
noncomputable def onCylinder (height r level : ℝ) : ℝ × ℝ := (r, height / 2 * level)

/-- `Capsule::on_balls`: the same for the two half balls. -/
noncomputable def onBalls (height r level : ℝ) : ℝ × ℝ :=
  let ring := √(1 - level * level)
  let theEnd := withSign (height / 2) level
  (r * ring, theEnd + r * level)

/-- `Capsule::at`. -/
noncomputable def at_ (center : E3) (r turn z : ℝ) : E3 :=
  !₂[center 0 + r * cosTurn turn, center 1 + r * sinTurn turn, center 2 + z]

/-- `Capsule::inside`. The value `cylinderVolume` is the share of the volume taken by the cylinder. -/
noncomputable def inside (radius height : ℝ) (center : E3) : ℝ × ℝ × ℝ × ℝ → E3 :=
  fun (pick, share, turn, level) =>
    let cylinderVolume := 1 / (1 + 4 / 3 * (radius / height))
    let level := 2 * level - 1
    let (r, z) := if pick < cylinderVolume then onCylinder height (radius * √share) level
      else onBalls height (radius * cubeRoot share) level
    at_ center r turn z

/-- `Capsule::on_surface`. The value `cylinderSurface` is the share of the surface taken by the side
of the cylinder. -/
noncomputable def onSurface (radius height : ℝ) (center : E3) : ℝ × ℝ × ℝ → E3 :=
  fun (pick, turn, level) =>
    let cylinderSurface := 1 / (1 + 2 * (radius / height))
    let level := 2 * level - 1
    let (r, z) := if pick < cylinderSurface then onCylinder height radius level
      else onBalls height radius level
    at_ center r turn z

/-- The square distance to the axis segment, which is the middle line of the cylinder part. -/
noncomputable def distanceSq (height : ℝ) (center p : E3) : ℝ :=
  (p 0 - center 0) ^ 2 + (p 1 - center 1) ^ 2 + max (|p 2 - center 2| - height / 2) 0 ^ 2

/-- The points of the capsule: at most `radius` away from the axis segment. -/
def solid (radius height : ℝ) (center : E3) : Set E3 := {p | distanceSq height center p ≤ radius ^ 2}

/-- The surface: exactly `radius` away from the axis segment. -/
def surface (radius height : ℝ) (center : E3) : Set E3 :=
  {p | distanceSq height center p = radius ^ 2}

/-- The square distances to the axis and the heights of the points of the capsule. -/
def Ω (radius height : ℝ) : Set (ℝ × ℝ) :=
  {p | p.1 + max (|p.2| - height / 2) 0 ^ 2 ≤ radius ^ 2}

theorem measurableSet_Ω (radius height : ℝ) : MeasurableSet (Ω radius height) :=
  measurableSet_le (by fun_prop) (by fun_prop)

theorem measurable_withSign (a : ℝ) : Measurable (withSign a) :=
  Measurable.ite measurableSet_Iio measurable_const measurable_const

/-- Cutting a line in two halves and moving them apart keeps the lengths. -/
theorem carries_split {half : ℝ} (hh : 0 ≤ half) :
    Carries (fun z => withSign half z + z) volume 1 (volume.restrict {z : ℝ | half ≤ |z|}) := by
  have hm : Measurable fun z => withSign half z + z := (measurable_withSign half).add measurable_id
  refine ⟨hm, zero_le_one, ?_⟩
  have h1 : (volume.restrict (Iio (0 : ℝ))).map (fun z => withSign half z + z)
      = volume.restrict (Iio (-half)) := by
    have e : (fun z => withSign half z + z) =ᵐ[volume.restrict (Iio (0 : ℝ))] fun z => -half + z := by
      filter_upwards [ae_restrict_mem measurableSet_Iio] with z hz
      rw [withSign, ite_eq_left (show z < 0 from hz)]
    rw [Measure.map_congr e, ← ((measurePreserving_add_left (volume : Measure ℝ) (-half)).restrict_preimage
      (measurableSet_Iio (a := -half))).map_eq]
    congr 2; ext z; simp
  have h2 : (volume.restrict (Iio (0 : ℝ))ᶜ).map (fun z => withSign half z + z)
      = volume.restrict (Ici half) := by
    have e : (fun z => withSign half z + z) =ᵐ[volume.restrict (Iio (0 : ℝ))ᶜ] fun z => half + z := by
      filter_upwards [ae_restrict_mem measurableSet_Iio.compl] with z hz
      rw [withSign, ite_eq_right (show ¬z < 0 from hz)]
    rw [Measure.map_congr e, ← ((measurePreserving_add_left (volume : Measure ℝ) half).restrict_preimage
      (measurableSet_Ici (a := half))).map_eq]
    congr 2; ext z; simp
  conv_lhs => rw [← Measure.restrict_add_restrict_compl (μ := volume) (measurableSet_Iio (a := (0 : ℝ)))]
  rw [Measure.map_add _ _ hm, h1, h2, ENNReal.ofReal_one, one_smul, ← Measure.restrict_union]
  · refine Measure.restrict_congr_set ?_
    filter_upwards [Measure.ae_ne volume (-half)] with z hz
    change (z < -half ∨ half ≤ z) ↔ half ≤ |z|
    rw [le_abs]
    constructor
    · rintro (h | h); exacts [.inr (by linarith), .inl h]
    · rintro (h | h); exacts [.inr h, .inl (lt_of_le_of_ne (by linarith) hz)]
  · refine disjoint_left.2 fun z hz hz' => ?_
    simp only [mem_Iio, mem_Ici] at hz hz'
    linarith
  · exact measurableSet_Ici

theorem abs_split {half : ℝ} (hh : 0 ≤ half) (z : ℝ) : |withSign half z + z| = half + |z| := by
  unfold withSign
  split_ifs with h
  · rw [abs_of_neg h, abs_of_nonpos (by linarith)]; ring
  · rw [abs_of_nonneg (not_lt.1 h), abs_of_nonneg (by linarith [not_lt.1 h])]

/-- The two half balls: the square distance and the height are uniform. -/
theorem carries_balls {radius half : ℝ} (hr : 0 < radius) (hh : 0 ≤ half) :
    Carries (fun p => ((Sphere.profile radius p).1,
        withSign half (Sphere.profile radius p).2 + (Sphere.profile radius p).2)) units2
      (4 / 3 * radius ^ 3)⁻¹ (volume.restrict
        {p : ℝ × ℝ | (0 < p.1 ∧ p.1 + (|p.2| - half) ^ 2 ≤ radius ^ 2) ∧ half ≤ |p.2|}) := by
  have h1 := (Carries.of_measurePreserving (.id (volume : Measure ℝ))).prod (carries_split hh)
  let T : Set (ℝ × ℝ) := {p | 0 < p.1 ∧ p.1 + (|p.2| - half) ^ 2 ≤ radius ^ 2}
  have hT : MeasurableSet T := (measurableSet_lt (f := fun _ : ℝ × ℝ => (0 : ℝ)) (g := fun p => p.1)
    (by fun_prop) (by fun_prop)).inter
    (measurableSet_le (f := fun p : ℝ × ℝ => p.1 + (|p.2| - half) ^ 2) (by fun_prop) (by fun_prop))
  have h2 := h1.restrict hT
  have hpre : Prod.map id (fun z => withSign half z + z) ⁻¹' T = Ioi 0 ×ˢ univ ∩ Sphere.Ω radius := by
    ext ⟨q, z⟩
    simp only [T, mem_preimage, Prod.map, mem_ofPred_eq, abs_split hh, Sphere.Ω, mem_inter_iff,
      mem_prod, mem_Ioi, mem_univ, and_true, id, add_sub_cancel_left, sq_abs]
  rw [← Measure.volume_eq_prod, hpre] at h2
  refine ((h2.comp (Sphere.carries_profile hr)).congr_const (by ring)).congr_target ?_
  have hu : (volume : Measure ℝ).prod (volume.restrict {z : ℝ | half ≤ |z|})
      = volume.restrict (univ ×ˢ {z : ℝ | half ≤ |z|}) := by
    rw [Measure.volume_eq_prod, ← Measure.prod_restrict, Measure.restrict_univ]
  rw [hu, Measure.restrict_restrict hT]
  congr 1
  ext p
  simp [T]

/-- The square distance and the height are uniform. -/
theorem carries_profile {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    Carries (fun x : ℝ × ℝ × ℝ => if x.1 < 1 / (1 + 4 / 3 * (radius / height))
        then (radius ^ 2 * x.2.1, height * (x.2.2 - 0.5))
        else ((Sphere.profile radius x.2).1,
          withSign (height / 2) (Sphere.profile radius x.2).2 + (Sphere.profile radius x.2).2))
      units3 (radius ^ 2 * height + 4 / 3 * radius ^ 3)⁻¹
      (volume.restrict (Ioi 0 ×ˢ univ ∩ Ω radius height)) := by
  have hh2 : 0 ≤ height / 2 := by positivity
  have hS1 : MeasurableSet (Ioi 0 ×ˢ univ ∩ Cylinder.Ω radius height) :=
    (measurableSet_Ioi.prod .univ).inter (Cylinder.measurableSet_Ω _ _)
  have hS2 : MeasurableSet {p : ℝ × ℝ |
      (0 < p.1 ∧ p.1 + (|p.2| - height / 2) ^ 2 ≤ radius ^ 2) ∧ height / 2 ≤ |p.2|} :=
    ((measurableSet_lt (f := fun _ : ℝ × ℝ => (0 : ℝ)) (g := fun p => p.1)
      (by fun_prop) (by fun_prop)).inter
      (measurableSet_le (f := fun p : ℝ × ℝ => p.1 + (|p.2| - height / 2) ^ 2)
        (g := fun _ => radius ^ 2) (by fun_prop)
        (by fun_prop))).inter
      (measurableSet_le (f := fun _ : ℝ × ℝ => height / 2) (g := fun p => |p.2|) (by fun_prop)
        (by fun_prop))
  have h := carries_if (p := 1 / (1 + 4 / 3 * (radius / height)))
    (C := (radius ^ 2 * height + 4 / 3 * radius ^ 3)⁻¹) (by positivity)
    (by rw [div_le_one (by positivity)]; linarith [div_pos hr hh]) (by positivity)
    (Cylinder.carries_profile hr hh) (carries_balls hr hh2) (by field_simp) (by field_simp; ring)
    hS1.nullMeasurableSet hS2.nullMeasurableSet ?_
  · refine h.congr_target ?_
    congr 1
    ext ⟨q, z⟩
    simp only [mem_union, mem_inter_iff, mem_prod, mem_Ioi, mem_univ, and_true, Cylinder.Ω, mem_Iic,
      mem_Icc, mem_ofPred_eq, Ω]
    rw [← abs_le]
    constructor
    · rintro (⟨h1, h2, h3⟩ | ⟨⟨h1, h2⟩, h3⟩)
      · exact ⟨h1, by rw [max_eq_right (by linarith)]; linarith⟩
      · exact ⟨h1, by rwa [max_eq_left (by linarith)]⟩
    · rintro ⟨h1, h2⟩
      rcases le_total |z| (height / 2) with h3 | h3
      · rw [max_eq_right (by linarith)] at h2
        exact .inl ⟨h1, by linarith, h3⟩
      · rw [max_eq_left (by linarith)] at h2
        exact .inr ⟨⟨h1, h2⟩, h3⟩
  · refine measure_mono_null (t := {p : ℝ × ℝ | p.2 = height / 2} ∪ {p | p.2 = -(height / 2)}) ?_
      (measure_union_null (line_null _) (line_null _))
    rintro ⟨q, z⟩ ⟨⟨-, -, h1, h2⟩, -, h3⟩
    simp only at h1 h2 h3
    rcases le_abs.1 h3 with h4 | h4
    · exact .inl (le_antisymm h2 h4)
    · exact .inr (show z = _ by linarith)

/-- `Capsule::inside` gives a uniform point in the capsule. -/
theorem inside_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform volume (solid radius height center) units4 (inside radius height center) := by
  have h := (carries_turn (measurableSet_Ω _ _) (carries_profile hr hh)).isUniform.shift center
    (measurePreserving_add_left volume center)
  have hS : {p | p - center ∈ turned (Ω radius height)} = solid radius height center := by
    ext p
    simp [turned, Ω, solid, distanceSq]
  rw [hS] at h
  -- The Rust code takes the angle before the level.
  have e0 : MeasurePreserving (fun p : ℝ × ℝ × ℝ => ((p.1, p.2.2), p.2.1)) units3 (units2.prod unit) :=
    (measurePreserving_prodAssoc unit unit unit).symm.comp
      ((MeasurePreserving.id unit).prod Measure.measurePreserving_swap)
  have e : MeasurePreserving (fun p : ℝ × ℝ × ℝ × ℝ => ((p.1, p.2.1, p.2.2.2), p.2.2.1)) units4
      (units3.prod unit) :=
    (measurePreserving_prodAssoc unit units2 unit).symm.comp ((MeasurePreserving.id unit).prod e0)
  have hm : Measurable (inside radius height center) := by
    have hw := measurable_withSign (height / 2)
    have h1 : Measurable fun p : ℝ × ℝ × ℝ × ℝ =>
        if p.1 < 1 / (1 + 4 / 3 * (radius / height))
        then onCylinder height (radius * √p.2.1) (2 * p.2.2.2 - 1)
        else onBalls height (radius * cubeRoot p.2.1) (2 * p.2.2.2 - 1) := by
      refine Measurable.ite (measurableSet_lt (by fun_prop) (by fun_prop)) ?_ ?_
      · unfold onCylinder; fun_prop
      · unfold onBalls; fun_prop
    have h2 : Measurable fun p : (ℝ × ℝ) × ℝ => at_ center p.1.1 p.2 p.1.2 := by
      unfold at_; fun_prop
    have h3 : Measurable fun p : ℝ × ℝ × ℝ × ℝ => p.2.2.1 := by fun_prop
    convert h2.comp (h1.prodMk h3) using 1
    funext ⟨pick, share, turn, level⟩
    simp only [inside, Function.comp]
  refine IsUniform.congr_ae (h.comp_numbers e) hm ?_
  have hu : ∀ᵐ u ∂unit, u ∈ Ioo (0 : ℝ) 1 := by rw [unit_eq_Ioo]; exact ae_restrict_mem measurableSet_Ioo
  filter_upwards [ae_snd (μ := unit) (ae_fst (ν := units2) hu)] with p hp
  obtain ⟨pick, share, turn, level⟩ := p
  have ht : 0 < cubeRoot share := cubeRoot_pos hp.1
  have e1 : √((radius * cubeRoot share) ^ 2 * (1 - (2 * level - 1) ^ 2))
      = radius * cubeRoot share * √(1 - (2 * level - 1) * (2 * level - 1)) := by
    rw [sqrt_mul (by positivity), sqrt_sq (by positivity), sq (2 * level - 1)]
  have e2 : √(radius ^ 2 * share) = radius * √share := by
    rw [sqrt_mul (by positivity), sqrt_sq hr.le]
  have e3 : withSign (height / 2) (radius * cubeRoot share * (2 * level - 1))
      = withSign (height / 2) (2 * level - 1) := by
    have : radius * cubeRoot share * (2 * level - 1) < 0 ↔ 2 * level - 1 < 0 := by
      rw [mul_neg_iff]
      constructor
      · rintro (h | h)
        · exact h.2
        · exact absurd h.1 (not_lt.2 (by positivity))
      · exact fun h => .inl ⟨by positivity, h⟩
    simp only [withSign, this]
  simp only [Function.comp, inside, Sphere.profile]
  split_ifs <;> ext i <;> fin_cases i <;>
    simp [at_, turnSpace, onCylinder, onBalls, e1, e2, e3]; ring

/-- `Capsule::on_surface` gives a uniform point on the surface. The size is the area. -/
theorem onSurface_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform μHE[2] (surface radius height center) units3 (onSurface radius height center) := by
  have hpi := pi_pos
  have hh2 : 0 ≤ height / 2 := by positivity
  have h1 := (carries_cylinderSide hr hh).comp (.of_measurePreserving numbers_swap)
  have h2 := (carries_caps hr hh2).comp (.of_measurePreserving numbers_swap)
  have h := (carries_if (p := 1 / (1 + 2 * (radius / height)))
    (C := (2 * π * radius * height + 4 * π * radius ^ 2)⁻¹)
    (by positivity) (by rw [div_le_one (by positivity)]; linarith [div_pos hr hh]) (by positivity)
    h1 h2 (by field_simp; ring) (by field_simp; ring) (measurableSet_cylinderSide _ _).nullMeasurableSet
    (measurableSet_caps _ _).nullMeasurableSet ?_).isUniform.shift center (shift_preserving 2 center)
  · have hS : {p | p - center ∈ cylinderSide radius height ∪ caps radius (height / 2)}
        = surface radius height center := by
      ext p
      simp only [mem_ofPred_eq, mem_union, cylinderSide, caps, surface, distanceSq, PiLp.sub_apply]
      constructor
      · rintro (⟨a, b⟩ | ⟨a, b⟩)
        · rw [max_eq_right (by linarith), a]; ring
        · rwa [max_eq_left (by linarith)]
      · intro h
        rcases le_total |p 2 - center 2| (height / 2) with h3 | h3
        · rw [max_eq_right (by linarith)] at h
          exact .inl ⟨by linarith, h3⟩
        · rw [max_eq_left (by linarith)] at h
          exact .inr ⟨h, h3⟩
    rw [hS] at h
    refine h.congr_fun ?_
    rintro ⟨pick, turn, level⟩
    simp only [onSurface, Function.comp]
    split_ifs <;> ext i <;> fin_cases i <;> simp [at_, turnCurve, onCylinder, onBalls]; ring
  · refine measure_mono_null (t := circle radius (height / 2) ∪ circle radius (-(height / 2))) ?_
      (measure_union_null (circle_no_area _ _) (circle_no_area _ _))
    rintro p ⟨⟨h1, h2⟩, -, h3⟩
    have hs : √(p 0 ^ 2 + p 1 ^ 2) = radius := by rw [h1, sqrt_sq hr.le]
    have h4 := abs_le.1 h2
    rcases le_abs.1 h3 with h5 | h5
    · exact .inl ⟨hs, le_antisymm h4.2 h5⟩
    · exact .inr ⟨hs, by linarith⟩

end Umbrella.Capsule
