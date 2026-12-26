import Umbrella.Cone
import Umbrella.Cylinder
import Umbrella.Sphere

/-!
# The known areas

The area `μHE[2]` comes from Mathlib. These theorems show that it gives the formulas of the school
books. They are not needed for the uniform laws.
-/

open MeasureTheory Set Real

namespace Umbrella

/-- The constant of a step gives the size of the shape. -/
theorem Carries.size_eq {α β : Type*} [MeasurableSpace α] [MeasurableSpace β] {F : α → β}
    {μ : Measure α} [IsProbabilityMeasure μ] {ν : Measure β} {S : Set β} {a : ℝ} (ha : 0 < a)
    (h : Carries F μ a⁻¹ (ν.restrict S)) : ν S = ENNReal.ofReal a := by
  have h1 : 1 = ENNReal.ofReal a⁻¹ * ν S := by
    have := congrArg (fun m => m univ) h.map_eq
    simpa [Measure.map_apply h.measurable MeasurableSet.univ] using this
  rw [ENNReal.ofReal_inv_of_pos ha] at h1
  rw [← one_mul (ν S), ← ENNReal.mul_inv_cancel (a := ENNReal.ofReal a) (by simpa using ha)
    ENNReal.ofReal_ne_top, mul_assoc, ← h1, mul_one]

/-- The area of a sphere is `4 * π * radius ^ 2`. -/
theorem sphere_area {radius : ℝ} (hr : 0 < radius) :
    μHE[2] (Metric.sphere (0 : E3) radius) = ENNReal.ofReal (4 * π * radius ^ 2) := by
  have hpi := pi_pos
  have hS : caps radius 0 = Metric.sphere (0 : E3) radius := by
    ext p
    rw [mem_sphere_zero_iff_norm, ← sq_eq_sq₀ (norm_nonneg _) hr.le, EuclideanSpace.real_norm_sq_eq]
    simp [caps, Fin.sum_univ_three]
  rw [← hS]
  exact (carries_caps hr le_rfl).size_eq (by positivity)

/-- The area of the side of a cylinder is `2 * π * radius * height`. -/
theorem cylinderSide_area {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    μHE[2] (cylinderSide radius height) = ENNReal.ofReal (2 * π * radius * height) :=
  (carries_cylinderSide hr hh).size_eq (by have := pi_pos; positivity)

/-- The area of the side of a cone is `π * radius` times the length of the side. -/
theorem coneSide_area {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) :
    μHE[2] (coneSide radius height) = ENNReal.ofReal (π * radius * √(radius ^ 2 + height ^ 2)) :=
  (carries_coneSide hr hh).size_eq (by
    have := pi_pos
    have : 0 < √(radius ^ 2 + height ^ 2) := sqrt_pos.2 (by positivity)
    positivity)

end Umbrella
