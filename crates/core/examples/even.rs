//! Shows how many random points it takes to match even points.
//!
//!     cargo run --release -p ubiquitous-umbrella --example even
//!
//! It computes the mean of a function over a shape again and again, with other
//! seeds. The spread of these means is the usual error. For random points, it
//! follows from the spread of the function itself.

use rayon::prelude::*;
use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Rectangle, Shape, Sphere,
    Tetrahedron, Torus, Triangle, Triangle3D,
};

const SEEDS: u64 = 64;

/// A smooth function, and one with a jump.
fn smooth(p: &[f64]) -> f64 {
    let sum = p.iter().zip([0.9, -0.6, 0.4]).map(|(v, a)| a * v);
    sum.sum::<f64>().exp()
}

fn jump(p: &[f64]) -> f64 {
    let sum = p.iter().zip([0.9, -0.6, 0.4]).map(|(v, a)| a * v);
    f64::from(sum.sum::<f64>() > 0.1)
}

fn mean(values: impl ExactSizeIterator<Item = f64>) -> f64 {
    let n = values.len() as f64;
    values.sum::<f64>() / n
}

fn variance(values: &[f64]) -> f64 {
    let middle = mean(values.iter().copied());
    mean(values.iter().map(|v| (v - middle).powi(2)))
}

fn show<const D: usize>(name: &str, shape: &impl Shape<D>) {
    for (part, inside) in [("inside", true), ("surface", false)] {
        print!("{name:<13} {part:<8}");
        let sample = |n, seed, even| match (inside, even) {
            (true, true) => shape.sample_interior_even(n, seed),
            (true, false) => shape.sample_interior(n, seed),
            (false, true) => shape.sample_surface_even(n, seed),
            (false, false) => shape.sample_surface(n, seed),
        };
        let random = sample(1 << 18, 1, false);
        for function in [smooth, jump] {
            let values: Vec<_> = random.iter().map(|p| function(p)).collect();
            for n in [1 << 10, 1 << 14] {
                let means: Vec<_> = (0..SEEDS)
                    .into_par_iter()
                    .map(|seed| mean(sample(n, seed, true).iter().map(|p| function(p))))
                    .collect();
                // The variance of a mean of random points is variance / n.
                let gain = variance(&values) / (variance(&means) * n as f64);
                print!("{gain:>11.0}");
            }
        }
        println!();
    }
}

/// A block with a step: it is not convex.
fn stairs() -> Mesh {
    let outline = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    let vertices: Vec<_> = [0.0, 1.0]
        .iter()
        .flat_map(|z| outline.map(|[x, y]| [x - 0.8, y - 0.8, z - 0.5]))
        .collect();
    let mut faces = vec![vec![0, 1, 2, 3, 4, 5], vec![6, 7, 8, 9, 10, 11]];
    faces.extend((0..6).map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6]));
    Mesh::new(&vertices, &faces).unwrap()
}

/// A torus made of flat triangles, listed in rows.
fn ring(rows: usize, columns: usize) -> Mesh {
    let place = |i: usize, j: usize| {
        let (a, b) = (
            i as f64 / rows as f64 * std::f64::consts::TAU,
            j as f64 / columns as f64 * std::f64::consts::TAU,
        );
        let out = 1.0 + 0.4 * b.cos();
        [out * a.cos(), out * a.sin(), 0.4 * b.sin()]
    };
    let number = |i: usize, j: usize| (i % rows) * columns + j % columns;
    let cells = || (0..rows).flat_map(|i| (0..columns).map(move |j| (i, j)));
    let vertices: Vec<_> = cells().map(|(i, j)| place(i, j)).collect();
    let faces: Vec<_> = cells()
        .flat_map(|(i, j)| {
            let [a, b, c, d] =
                [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| number(i, j));
            [[a, b, c], [a, c, d]]
        })
        .collect();
    Mesh::new(&vertices, &faces).unwrap()
}

fn main() {
    println!("Random points needed to match one even point, on average");
    println!(
        "{:<22}{:>22}{:>22}",
        "", "smooth function", "function with a jump"
    );
    println!(
        "{:<22}{:>11}{:>11}{:>11}{:>11}",
        "even points:", 1024, 16384, 1024, 16384
    );
    show("Disk", &Disk::new(1.0, [0.0; 2]).unwrap());
    show("Rectangle", &Rectangle::new([2.0, 1.0], [0.0; 2]).unwrap());
    show(
        "Triangle",
        &Triangle::new([[-1.0, -0.7], [1.0, -0.5], [0.1, 0.9]]).unwrap(),
    );
    let l = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    show(
        "Polygon",
        &Polygon::new(&l.map(|p| p.map(|v| v - 0.8))).unwrap(),
    );
    show("Sphere", &Sphere::new(1.0, [0.0; 3]).unwrap());
    show("Cuboid", &Cuboid::new([2.0, 1.0, 1.5], [0.0; 3]).unwrap());
    show("Cylinder", &Cylinder::new(0.8, 1.6, [0.0; 3]).unwrap());
    show("Cone", &Cone::new(0.9, 1.6, [0.0; 3]).unwrap());
    show("Capsule", &Capsule::new(0.6, 1.0, [0.0; 3]).unwrap());
    show(
        "Ellipsoid",
        &Ellipsoid::new([1.3, 0.8, 0.4], [0.0; 3]).unwrap(),
    );
    show("Torus", &Torus::new(1.0, 0.4, [0.0; 3]).unwrap());
    let corners = [
        [-1.0, -0.7, -0.5],
        [1.0, -0.5, -0.4],
        [0.1, 0.9, -0.3],
        [0.0, 0.1, 1.0],
    ];
    show("Tetrahedron", &Tetrahedron::new(corners).unwrap());
    show(
        "Triangle3D",
        &Triangle3D::new([corners[0], corners[1], corners[2]]).unwrap(),
    );
    let points = Sphere::new(1.0, [0.0; 3]).unwrap().sample_surface(300, 1);
    show("Mesh, hull", &Mesh::convex_hull(&points).unwrap());
    show("Mesh, stairs", &stairs());
    show("Mesh, ring", &ring(60, 24));
}
