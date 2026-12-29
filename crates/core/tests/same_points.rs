//! The points of a seed must stay the same from one version to the next. The
//! numbers here come from the first version with meshes.

use ubiquitous_umbrella::{Mesh, Shape};

type Points = Vec<[f64; 3]>;
type Faces = Vec<Vec<usize>>;

fn cuboid(low: [f64; 3], high: [f64; 3]) -> (Points, Faces) {
    let points = (0..8)
        .map(|i| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low[k] } else { high[k] }))
        .collect();
    let faces = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    (points, faces.map(|f| f.to_vec()).to_vec())
}

fn both(first: (Points, Faces), second: (Points, Faces)) -> (Points, Faces) {
    let (mut points, mut faces) = first;
    let shift = points.len();
    let moved = |face: Vec<usize>| face.iter().map(|i| i + shift).collect();
    faces.extend(second.1.into_iter().map(moved));
    points.extend(second.0);
    (points, faces)
}

fn l_shape() -> (Points, Faces) {
    let outline = [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.5],
        [0.0, 2.5],
    ];
    let level = |z: f64| outline.map(|[x, y]| [x, y, z]);
    let mut faces: Faces = (0..6)
        .map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6])
        .collect();
    faces.push((0..6).rev().collect());
    faces.push((6..12).collect());
    ([level(0.0), level(0.7)].concat(), faces)
}

/// A height above each place of a grid, closed below by a flat floor.
fn hills() -> (Points, Faces) {
    const SIDE: usize = 12;
    let at = |i: usize, j: usize, top: usize| 2 * (i * (SIDE + 1) + j) + top;
    let mut points = Vec::new();
    for i in 0..=SIDE {
        for j in 0..=SIDE {
            let height = 1.0 + ((i * i + 3 * i * j + 5 * j) % 7) as f64 / 8.0;
            points.push([i as f64, j as f64, 0.0]);
            points.push([i as f64, j as f64, height]);
        }
    }
    let mut faces = Vec::new();
    for i in 0..SIDE {
        for j in 0..SIDE {
            for top in 0..2 {
                let square = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(k, l)| at(i + k, j + l, top));
                let [a, b, c, d] = square;
                faces.extend([vec![a, b, c], vec![a, c, d]]);
            }
        }
        for (from, to) in [
            ((i, 0), (i + 1, 0)),
            ((i, SIDE), (i + 1, SIDE)),
            ((0, i), (0, i + 1)),
            ((SIDE, i), (SIDE, i + 1)),
        ] {
            let low = [at(from.0, from.1, 0), at(to.0, to.1, 0)];
            faces.push(vec![low[0], low[1], low[1] + 1, low[0] + 1]);
        }
    }
    (points, faces)
}

/// Turns a mesh with basic operations only, so every system gets the same one.
fn turned((points, faces): (Points, Faces)) -> (Points, Faces) {
    let turn = |[x, y, z]: [f64; 3]| {
        let (x, y) = (0.6 * x - 0.8 * y, 0.8 * x + 0.6 * y);
        let (y, z) = (0.28 * y - 0.96 * z, 0.96 * y + 0.28 * z);
        [x, y, z]
    };
    (points.into_iter().map(turn).collect(), faces)
}

/// Mixes all the bits of the points into one number.
fn mark(points: &[[f64; 3]]) -> u64 {
    points.iter().flatten().fold(0xcbf2_9ce4_8422_2325, |h, v| {
        (h ^ v.to_bits())
            .wrapping_mul(0x0000_0100_0000_01b3)
            .rotate_left(23)
    })
}

#[test]
fn a_seed_keeps_its_points() {
    let cavity = || {
        both(
            cuboid([0.0; 3], [3.0, 3.0, 2.5]),
            cuboid([1.0; 3], [2.0; 3]),
        )
    };
    let crossed = || both(cuboid([0.0; 3], [2.0; 3]), cuboid([1.0; 3], [3.0; 3]));
    let plate = || cuboid([0.0; 3], [2.0, 1.0, 1e-4]);
    let solids = [
        l_shape(),
        turned(l_shape()),
        cavity(),
        turned(cavity()),
        crossed(),
        turned(crossed()),
        plate(),
        turned(plate()),
        hills(),
        turned(hills()),
    ];
    let marks = solids.map(|(points, faces)| {
        let mesh = Mesh::new(&points, &faces).unwrap();
        mark(&mesh.sample_interior(20_000, 42))
    });
    let expected = [
        0xab03d83b4342f3df,
        0x6a5dcc0c91a51860,
        0x57021ef993e65201,
        0x197273e111fe5c70,
        0x05a96f8252bb649c,
        0x0bdb79a169d48c84,
        0x30636c7a656dc9b1,
        0xabe6ea8639fa29cd,
        0xa234d39819f7d20d,
        0x4b34e4e0e6c0cc3f,
    ];
    assert_eq!(marks, expected);
}
