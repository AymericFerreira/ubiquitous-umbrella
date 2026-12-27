//! Writes points from the core on this computer, as raw f64 numbers. The tests
//! in web/ compare them with the points made by the WebAssembly file.
//!
//! It uses the core directly and not this crate. So a mistake in the order of
//! the parameters cannot hide.

use std::io::{BufWriter, Write};

use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Polygon, Rectangle, Shape, Sphere,
    Tetrahedron, Torus, Triangle, Triangle3D,
};

const SEED: u64 = 42;
/// More than one block, and the last block is not full.
const N: usize = 40_000;

fn write<const D: usize>(out: &mut impl Write, shape: impl Shape<D>) -> std::io::Result<()> {
    for points in [
        shape.sample_interior(N, SEED),
        shape.sample_surface(N, SEED),
    ] {
        for value in points.as_flattened() {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    Ok(())
}

/// The shapes and their order are the same as in web/tests/wasm.test.ts.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("give the output file")?;
    let out = &mut BufWriter::new(std::fs::File::create(path)?);
    let flat = [3.0, -7.0];
    let center = [3.0, -7.0, 11.0];
    let crown = [[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [3.0, 0.6], [0.0, 3.0]];
    write(out, Disk::new(2.5, flat)?)?;
    write(out, Rectangle::new([5.0, 0.8], flat)?)?;
    write(out, Triangle::new([[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]])?)?;
    write(out, Polygon::new(&crown)?)?;
    write(out, Sphere::new(2.5, center)?)?;
    write(out, Cuboid::new([4.0, 2.0, 0.6], center)?)?;
    write(out, Cylinder::new(1.0, 3.0, center)?)?;
    write(out, Cone::new(2.5, 1.5, center)?)?;
    write(out, Capsule::new(1.5, 2.5, center)?)?;
    write(out, Ellipsoid::new([4.0, 2.0, 1.0], center)?)?;
    write(out, Torus::new(1.5, 1.0, center)?)?;
    write(
        out,
        Tetrahedron::new([[0.0; 3], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])?,
    )?;
    write(
        out,
        Triangle3D::new([[0.0; 3], [4.0, 0.0, 1.0], [1.0, 3.0, 2.0]])?,
    )?;
    Ok(())
}
