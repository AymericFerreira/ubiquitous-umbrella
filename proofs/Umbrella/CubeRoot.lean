import Umbrella.Basic

/-!
# The cube root

In Rust, `cube_root` accepts numbers from -1 to 1.
-/

open Set

namespace Umbrella

/-- The real number whose cube is `x`. It is negative when `x` is negative. -/
noncomputable def cubeRoot (x : ℝ) : ℝ := if 0 ≤ x then x ^ (1 / 3 : ℝ) else -(-x) ^ (1 / 3 : ℝ)

@[fun_prop] theorem measurable_cubeRoot : Measurable cubeRoot :=
  Measurable.ite measurableSet_Ici (by fun_prop) (by fun_prop)

theorem rpow_third_pow_three {x : ℝ} (h : 0 ≤ x) : (x ^ (1 / 3 : ℝ)) ^ 3 = x := by
  rw [← Real.rpow_natCast, ← Real.rpow_mul h]; norm_num

@[simp] theorem cubeRoot_pow_three (x : ℝ) : cubeRoot x ^ 3 = x := by
  unfold cubeRoot
  split_ifs with h
  · exact rpow_third_pow_three h
  · have := rpow_third_pow_three (x := -x) (by linarith)
    linear_combination -this

theorem cube_strictMono : StrictMono fun x : ℝ => x ^ 3 := Odd.strictMono_pow (by decide)

@[simp] theorem cubeRoot_cube (x : ℝ) : cubeRoot (x ^ 3) = x :=
  cube_strictMono.injective (cubeRoot_pow_three (x ^ 3))

theorem cubeRoot_strictMono : StrictMono cubeRoot := fun x y h => by
  rw [← cube_strictMono.lt_iff_lt]
  simpa using h

@[simp] theorem cubeRoot_zero : cubeRoot 0 = 0 := by simpa using cubeRoot_cube 0

@[simp] theorem cubeRoot_one : cubeRoot 1 = 1 := by simpa using cubeRoot_cube 1

theorem cubeRoot_neg (x : ℝ) : cubeRoot (-x) = -cubeRoot x := by
  apply cube_strictMono.injective
  simp only [cubeRoot_pow_three]
  linear_combination cubeRoot_pow_three x

theorem cubeRoot_pos {x : ℝ} (h : 0 < x) : 0 < cubeRoot x := by
  simpa using cubeRoot_strictMono h

theorem cubeRoot_mem {x : ℝ} (h : x ∈ Ioo (0 : ℝ) 1) : cubeRoot x ∈ Ioo (0 : ℝ) 1 :=
  ⟨cubeRoot_pos h.1, by simpa using cubeRoot_strictMono h.2⟩

theorem continuous_cubeRoot : Continuous cubeRoot :=
  cubeRoot_strictMono.monotone.continuous_of_surjective fun x => ⟨x ^ 3, cubeRoot_cube x⟩

theorem hasStrictDerivAt_cubeRoot {x : ℝ} (h : x ≠ 0) :
    HasStrictDerivAt cubeRoot (1 / (3 * cubeRoot x ^ 2)) x := by
  have h0 : cubeRoot x ≠ 0 := fun h' => h (by simpa [h'] using (cubeRoot_pow_three x).symm)
  have h1 : HasStrictDerivAt (fun y : ℝ => y ^ 3) (3 * cubeRoot x ^ 2) (cubeRoot x) := by
    simpa using hasStrictDerivAt_pow 3 (cubeRoot x)
  rw [one_div]
  exact h1.of_local_left_inverse continuous_cubeRoot.continuousAt (by positivity)
    (.of_forall cubeRoot_pow_three)

end Umbrella
