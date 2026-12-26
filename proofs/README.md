# Proofs that the points are uniform

This folder has proofs that the formulas of this library give exactly uniform points.
They are written in [Lean 4](https://lean-lang.org), with its math library [Mathlib](https://github.com/leanprover-community/mathlib4).
The computer checks every step, so a wrong step stops the build.

**The proofs are about real numbers, not about `f64`.**
A computer rounds every result a little, so the real code is only very close to uniform.
No theorem here says how close.

## What a proof says

A shape takes a few random numbers and turns them into a point, with a formula `F`.
The random numbers are independent, and uniform from 0 (included) to 1 (excluded).
Each main theorem says this:

> The law of the point `F` is the size measure on the shape, divided by the size of the shape.

So the chance to land in any part of the shape is the size of this part, divided by the size of the shape.
The theorem `IsUniform.chance` says it in this form.

For example, this is the theorem for the inside of a cone:

```lean
theorem inside_uniform {radius height : ℝ} (hr : 0 < radius) (hh : 0 < height) (center : E3) :
    IsUniform volume (solid radius height center) units3 (inside radius height center)
```

- `volume` is the usual volume.
- `solid radius height center` is the set of the points of the cone.
- `units3` is the law of three random numbers.
- `inside radius height center` is the formula of `Cone::inside` in `cone.rs`.

`IsUniform` is defined in `Umbrella/Basic.lean`.

## What is proven

Each shape has its own file in `Umbrella/`, with the same names as the Rust code.
"Proven" means: for every center and all valid sizes, with no other condition.
So 12 of the 13 shapes are proven, inside and on the surface.
The polygon is not: its theorems need conditions that are not proven here.

| Shape | Inside | Surface or outline |
| --- | --- | --- |
| Rectangle | proven | proven |
| Disk | proven | proven |
| Triangle | proven, when it is not flat | proven, when it is not flat |
| Polygon | **not complete**: only after the cutting into triangles | **not complete**: only for edges that are already checked |
| Cuboid | proven | proven |
| Sphere | proven | proven |
| Cylinder | proven | proven |
| Cone | proven | proven |
| Capsule | proven | proven |
| Ellipsoid | proven | proven |
| Torus | proven, when the tube is not thicker than the ring (`minor <= major`) | proven, same condition |
| Tetrahedron | proven, when it is not flat | proven, when it is not flat |
| Triangle in 3D | proven, when it is not flat | proven, when it is not flat |

The Rust code refuses flat triangles, flat tetrahedra, and a tube that is too thick.
So these conditions leave out no valid shape.

There are also general theorems:

- `parts_uniform`: a shape made of parts, when a part is picked by its size.
- `flip_law`: the mirror trick of the torus.
- `retry_uniform`: refuse a candidate and try again, with any test.
- `retry_inside`: a candidate that is uniform in a large set, and kept when it is in `S`, is uniform in `S`.
- `area_formula`: how a smooth formula changes lengths and areas.

`Umbrella/Mesh.lean` uses them for the meshes.
These theorems have conditions too, see the next part.

## What is not proven

- **Rounding.**
  See the first part of this page.
- **The preparation of a polygon.**
  The Rust code cuts a polygon into triangles.
  The theorem starts after this cutting.
  Its conditions are: no triangle is flat, the triangles do not overlap, and together they are the polygon.
  For the outline, the condition is that two edges share at most one point.
- **The preparation of a mesh.**
  The theorems start after it, with conditions of the same kind for the tetrahedra, the boxes and the triangles.
  The test "is this point in the solid?" is taken as right.
  The boxes can be turned in the Rust code, and this turn is not in the theorem.
- **The random numbers.**
  The proofs take perfect random numbers.
  The Rust code makes them with ChaCha, in steps of `2^-53`.
- **The copy of the formulas.**
  A person or an agent reads the Rust code and writes the same formula in Lean.
  No program checks that the two are the same.
  When a formula changes in Rust, change it in Lean too.
- **The other ways to run the formulas.**
  This is the fast loop for many points, the GPU part, and the packages for other languages.

## Lengths and areas

A curved surface needs a definition of its area.
The proofs use the one of Mathlib, written `μHE[2]`, and `μHE[1]` for lengths.
It is the Hausdorff measure: cover the surface with very small pieces, and add their sizes.
It is scaled to give the usual area on a flat surface.

This is the right one for three reasons:

- It needs no formula for the surface, so it cannot hide a mistake in such a formula.
- It does not change when the shape moves or turns.
- `Umbrella/Areas.lean` proves that it gives the known results, such as `4 * π * radius ^ 2` for a sphere.

In this version, we found no area formula for curved surfaces in Mathlib.
So `Umbrella/AreaFormula.lean` proves the one that we need.
It is not an axiom.

## Differences between the Lean code and the Rust code

- Lean uses the real sine, cosine and cube root.
  Rust uses its own versions, with a small error.
- Rust computes the shares of the parts once, when it creates the shape.
  Lean writes them inside the formula.
- Rust first divides huge or tiny vertices by a power of two, and uses halves in `mix`.
  This avoids too large numbers, and changes nothing for real numbers.
- In `part_at`, Lean limits the result to the last part.
  In Rust, the last limit is 1 and the number is smaller, so the result is the same.
- `Triangle` in Rust keeps only two limits, because the last one is always 1, and counts them with its own line of code.
  The edge is the same.
- `copysign` is an `if x < 0`.
  The two differ only for the number `-0.0`, which does not exist for real numbers.
- "Try again" takes the first good candidate of an infinite list of independent candidates.
  Rust takes the next candidates from another place of the same random stream.

## Run the check

You need `git`, `curl` and about 8 GB of disk.

First install [elan](https://github.com/leanprover/elan), the tool that installs Lean.
It reads the right version from the file `lean-toolchain`.

Then run this in the folder `proofs/`:

```bash
lake exe cache get $(sed -n 's/^public import //p' Umbrella/Imports.lean)
lake build
```

The first command downloads the parts of Mathlib that we need, already checked and compiled.
Do not skip it: without it, `lake build` compiles Mathlib for hours.
The second command checks our proofs.
It takes about 1 minute with 4 threads.

At the end you must see `Build completed successfully`.
The build also runs `Umbrella/Axioms.lean`.
This file stops the build if a proof has a hole (`sorry`), a new axiom, or `native_decide`.
Only the three usual axioms of Lean are allowed: `propext`, `Classical.choice` and `Quot.sound`.

The versions are fixed: Lean 4.37.1 and Mathlib v4.37.1.

The formulas were copied from the Rust code of the commit `bf9d974`.

## Where to start reading

1. `Basic.lean`: what "uniform" means.
2. `Disk.lean` and `Cylinder.lean`: two short shapes.
3. `Turn.lean`: from a flat drawing to a solid that turns around an axis.
4. `Parts.lean`: shapes made of parts.
5. `AreaFormula.lean`, `Jacobian.lean` and `Curved.lean`: lengths and areas.
6. `Retry.lean` and `EllipsoidSurface.lean`: refuse and try again.
