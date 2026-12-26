import Umbrella.Areas
import Umbrella.Capsule
import Umbrella.Cone
import Umbrella.Cuboid
import Umbrella.Cylinder
import Umbrella.Disk
import Umbrella.EllipsoidSurface
import Umbrella.Mesh
import Umbrella.Polygon
import Umbrella.Rectangle
import Umbrella.Sphere
import Umbrella.Tetrahedron
import Umbrella.Torus
import Umbrella.Triangle
import Umbrella.Triangle3D

/-!
# The axioms behind the proofs

Lean itself needs three axioms: `propext`, `Classical.choice` and `Quot.sound`. All of Mathlib uses
them. A proof with a hole (`sorry`), with a new axiom, or with `native_decide` would show another
name here, and then the build stops.
-/

open Lean Elab Command

/-! ## Everything in this project -/

run_cmd do
  let env ← getEnv
  let known := [``propext, ``Classical.choice, ``Quot.sound]
  let mut count : Nat := 0
  for (moduleName, data) in env.header.moduleNames.zip env.header.moduleData do
    unless (`Umbrella).isPrefixOf moduleName do continue
    for name in data.constNames do
      if let some (.axiomInfo _) := env.find? name then throwError "{name} is a new axiom"
      for a in ← liftCoreM (collectAxioms name) do
        unless known.contains a do throwError "{name} uses the axiom {a}"
      count := count + 1
  -- This stops the build if the list above is empty by mistake.
  if count < 300 then throwError "only {count} declarations were checked"
  logInfo m!"{count} declarations checked"

/-! ## The main theorems, one by one -/

/-- info: 'Umbrella.Rectangle.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Rectangle.inside_uniform

/-- info: 'Umbrella.Rectangle.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Rectangle.onSurface_uniform

/-- info: 'Umbrella.Cuboid.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Cuboid.inside_uniform

/-- info: 'Umbrella.Cuboid.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Cuboid.onSurface_uniform

/-- info: 'Umbrella.Triangle.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Triangle.inside_uniform

/-- info: 'Umbrella.Triangle.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Triangle.onSurface_uniform

/-- info: 'Umbrella.Triangle3D.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Triangle3D.inside_uniform

/-- info: 'Umbrella.Triangle3D.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Triangle3D.onSurface_uniform

/-- info: 'Umbrella.Tetrahedron.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Tetrahedron.inside_uniform

/-- info: 'Umbrella.Tetrahedron.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Tetrahedron.onSurface_uniform

/-- info: 'Umbrella.Disk.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Disk.inside_uniform

/-- info: 'Umbrella.Disk.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Disk.onSurface_uniform

/-- info: 'Umbrella.Sphere.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Sphere.inside_uniform

/-- info: 'Umbrella.Sphere.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Sphere.onSurface_uniform

/-- info: 'Umbrella.Cylinder.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Cylinder.inside_uniform

/-- info: 'Umbrella.Cylinder.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Cylinder.onSurface_uniform

/-- info: 'Umbrella.Cone.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Cone.inside_uniform

/-- info: 'Umbrella.Cone.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Cone.onSurface_uniform

/-- info: 'Umbrella.Ellipsoid.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Ellipsoid.inside_uniform

/-- info: 'Umbrella.Ellipsoid.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Ellipsoid.onSurface_uniform

/-- info: 'Umbrella.Capsule.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Capsule.inside_uniform

/-- info: 'Umbrella.Capsule.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Capsule.onSurface_uniform

/-- info: 'Umbrella.Torus.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Torus.inside_uniform

/-- info: 'Umbrella.Torus.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Torus.onSurface_uniform

/-- info: 'Umbrella.Polygon.inside_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Polygon.inside_uniform

/-- info: 'Umbrella.Polygon.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Polygon.onSurface_uniform

/-- info: 'Umbrella.Mesh.onSurface_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Mesh.onSurface_uniform

/-- info: 'Umbrella.Mesh.insideConvex_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Mesh.insideConvex_uniform

/-- info: 'Umbrella.Mesh.insideAny_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.Mesh.insideAny_uniform

/-- info: 'Umbrella.parts_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.parts_uniform

/-- info: 'Umbrella.retry_uniform' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.retry_uniform

/-- info: 'Umbrella.retry_inside' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.retry_inside

/-- info: 'Umbrella.area_formula' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.area_formula

/-- info: 'Umbrella.sphere_area' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs (whitespace := lax) in
#print axioms Umbrella.sphere_area
