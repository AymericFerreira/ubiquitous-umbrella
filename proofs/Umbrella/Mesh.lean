import Umbrella.Retry
import Umbrella.Tetrahedron

/-!
# Mesh (`mesh.rs` and `solid.rs`)

The Rust code prepares a mesh first: it finds the convex solids, cuts them into tetrahedra, and
covers the other solids with boxes. This preparation is **not** proven here. The theorems start after
it: their hypotheses say what the preparation must give.
-/

open MeasureTheory Set

namespace Umbrella.Mesh

variable {m : ℕ}

/-! ## The surface -/

/-- The surface point of a mesh: a triangle picked by its area, then a point in it. -/
noncomputable def onSurface (a b c : Fin (m + 1) → E3) : ℝ × ℝ × ℝ → E3 := fun (pick, s, t) =>
  let k := partAt (limits fun k => triangleArea (a k) (b k) (c k)) pick
  inTriangle (a k) (b k) (c k) (s, t)

/-- The surface point of a mesh is uniform on all the triangles, **if** no triangle is flat and two
triangles share only a set of area 0. -/
theorem onSurface_uniform {a b c : Fin (m + 1) → E3}
    (hflat : ∀ k, triangleArea (a k) (b k) (c k) ≠ 0)
    (hoverlap : ∀ j k, j ≠ k →
      μHE[2] (convexHull ℝ {a j, b j, c j} ∩ convexHull ℝ {a k, b k, c k}) = 0) :
    IsUniform μHE[2] (⋃ k, convexHull ℝ {a k, b k, c k}) units3 (onSurface a b c) :=
  triangles_uniform two_pos (fun k => triangleArea_pos (hflat k)) (fun _ => triangleArea_sq _ _ _)
    fun j k hjk => hoverlap j k hjk

/-! ## A convex solid -/

/-- The inner point of a convex mesh: a tetrahedron picked by its volume, then a point in it. All the
tetrahedra have the corner `top`. -/
noncomputable def insideConvex (top : E3) (a b c : Fin (m + 1) → E3) : ℝ × ℝ × ℝ × ℝ → E3 :=
  fun (pick, r, s, t) =>
    let k := partAt (limits fun k => |sixVolumes top (a k) (b k) (c k)|) pick
    inTetrahedron top (a k) (b k) (c k) (r, s, t)

/-- The inner point of a convex mesh is uniform in the solid `S`, **if** the cutting is right: the
tetrahedra have a volume, they do not overlap, and together they are `S`. -/
theorem insideConvex_uniform {top : E3} {a b c : Fin (m + 1) → E3} {S : Set E3}
    (hvolume : ∀ k, sixVolumes top (a k) (b k) (c k) ≠ 0)
    (hoverlap : ∀ j k, j ≠ k →
      volume (convexHull ℝ {top, a j, b j, c j} ∩ convexHull ℝ {top, a k, b k, c k}) = 0)
    (hcover : (⋃ k, convexHull ℝ {top, a k, b k, c k}) =ᵐ[volume] S) :
    IsUniform volume S units4 (insideConvex top a b c) :=
  (parts_uniform (c := 1 / 6) (G := fun k => inTetrahedron top (a k) (b k) (c k)) (by norm_num)
    (fun k => abs_pos.2 (hvolume k))
    (fun k => (carries_inTetrahedron (hvolume k)).congr_const (by ring_nf))
    (fun k => ((Set.toFinite _).isClosed_convexHull ℝ).measurableSet.nullMeasurableSet)
    fun j k hjk => hoverlap j k hjk).congr_set hcover

/-! ## Any solid -/

/-- A box, from its lowest corner and its sizes. -/
def box (low size : E3) : Set E3 := {p | ∀ i, low i ≤ p i ∧ p i ≤ low i + size i}

/-- A point of a box. -/
def inBox (low size : E3) : ℝ × ℝ × ℝ → E3 := fun (x, y, z) =>
  !₂[low 0 + size 0 * x, low 1 + size 1 * y, low 2 + size 2 * z]

theorem measurableSet_box (low size : E3) : MeasurableSet (box low size) := by
  have : box low size = ⋂ i, {p : E3 | low i ≤ p i} ∩ {p | p i ≤ low i + size i} := by
    ext p; simp [box]
  rw [this]
  exact .iInter fun i => (measurableSet_le (by fun_prop) (by fun_prop)).inter
    (measurableSet_le (by fun_prop) (by fun_prop))

theorem carries_inBox {size : E3} (hs : ∀ i, 0 < size i) (low : E3) :
    Carries (inBox low size) units3 (size 0 * size 1 * size 2)⁻¹ (volume.restrict (box low size)) := by
  have h := (carries_line (low 0) (hs 0)).prod
    ((carries_line (low 1) (hs 1)).prod (carries_line (low 2) (hs 2)))
  rw [Measure.prod_restrict, Measure.prod_restrict, ← Measure.volume_eq_prod,
    ← Measure.volume_eq_prod] at h
  have h2 := (Carries.of_measurePreserving point3_preserving).restrict (measurableSet_box low size)
  have hpre : point3 ⁻¹' box low size = Icc (low 0) (low 0 + size 0) ×ˢ
      Icc (low 1) (low 1 + size 1) ×ˢ Icc (low 2) (low 2 + size 2) := by
    ext ⟨x, y, z⟩
    simp [box, Fin.forall_fin_succ]; tauto
  rw [hpre] at h2
  refine ((h2.comp h).congr_const ?_).congr_fun fun _ => rfl
  rw [mul_one, mul_inv, mul_inv, mul_assoc]

/-- The candidate for any solid: a box picked by its volume, then a point in it. -/
noncomputable def candidate (low size : Fin (m + 1) → E3) : ℝ × ℝ × ℝ × ℝ → E3 :=
  fun (pick, x, y, z) =>
    let k := partAt (limits fun k => size k 0 * size k 1 * size k 2) pick
    inBox (low k) (size k) (x, y, z)

/-- The inner point of any mesh: the first candidate that is in the solid `S`. -/
noncomputable def insideAny (S : Set E3) (low size : Fin (m + 1) → E3) :
    (ℕ → ℝ × ℝ × ℝ × ℝ) → E3 := candidate low size ∘ firstKept (candidate low size ⁻¹' S)

/-- The inner point of any mesh is uniform in the solid `S`, **if** the boxes are right: they do not
overlap, and they cover `S`. The boxes can be larger than `S`. -/
theorem insideAny_uniform {S : Set E3} {low size : Fin (m + 1) → E3} (hs : ∀ k i, 0 < size k i)
    (hoverlap : ∀ j k, j ≠ k → volume (box (low j) (size j) ∩ box (low k) (size k)) = 0)
    (hS : MeasurableSet S) (hvolume : volume S ≠ 0) (hcover : S ⊆ ⋃ k, box (low k) (size k)) :
    IsUniform volume S (Measure.infinitePi fun _ : ℕ => units4) (insideAny S low size) :=
  retry_inside (parts_uniform (c := 1) (G := fun k => inBox (low k) (size k)) one_pos
    (fun k => mul_pos (mul_pos (hs k 0) (hs k 1)) (hs k 2))
    (fun k => (carries_inBox (hs k) (low k)).congr_const (by rw [one_mul]))
    (fun k => (measurableSet_box _ _).nullMeasurableSet) fun j k hjk => hoverlap j k hjk)
    hS hcover hvolume

end Umbrella.Mesh
