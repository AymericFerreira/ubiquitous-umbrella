//! Meshes with overlaps and thin meshes, as regions and as parts.

use ubiquitous_umbrella::{Combined, Cuboid, Mesh, MeshOptions, Region, Shape};

type Faces = Vec<[usize; 4]>;

/// Cuboids with faces that point outward, all in one mesh.
fn cuboids(corners: &[[[f64; 3]; 2]]) -> (Vec<[f64; 3]>, Faces) {
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    for corner in corners {
        let first = vertices.len();
        vertices.extend((0..8).map(|i| [0, 1, 2].map(|axis| corner[i >> axis & 1][axis])));
        let sides = [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 4, 6, 2],
            [1, 3, 7, 5],
        ];
        faces.extend(sides.map(|side| side.map(|i| first + i)));
    }
    (vertices, faces)
}

/// Two cubes with a common part of 1/8 of a cube.
fn two_cubes(options: &MeshOptions) -> Mesh {
    let (vertices, faces) = cuboids(&[[[0.0; 3], [1.0; 3]], [[0.5; 3], [1.5; 3]]]);
    Mesh::with_options(&vertices, &faces, options).unwrap()
}

/// Tells if a count is as expected for a share of `n`.
fn check_share(count: usize, n: usize, share: f64) {
    let n = n as f64;
    let away = (count as f64 - n * share) / (n * share * (1.0 - share)).sqrt();
    assert!(
        away.abs() < 4.5,
        "{away} deviations, for a share of {share}"
    );
}

fn is_common(p: &[f64; 3]) -> bool {
    p.iter().all(|v| 0.5 < *v && *v < 1.0)
}

#[test]
fn the_common_part_follows_the_rule_of_the_mesh() {
    let filled = two_cubes(&MeshOptions::new().fill_overlaps());
    let odd = two_cubes(&MeshOptions::new());
    assert!(filled.contains([0.75; 3]));
    assert!(!odd.contains([0.75; 3]));
    for mesh in [&filled, &odd] {
        assert!(mesh.contains([0.25; 3]) && mesh.contains([1.25; 3]));
        assert!(!mesh.contains([1.25, 0.25, 0.25]));
        let inside = mesh.sample_interior(20_000, 1);
        assert!(inside.iter().all(|p| mesh.contains(*p)));
    }
    // Some faces are partly hidden, so only the points know the surface.
    assert_eq!(filled.surface_size(), None);
    assert_eq!(odd.surface_size(), Some(12.0));
}

#[test]
fn a_mesh_with_overlaps_can_be_a_part() {
    let mesh = two_cubes(&MeshOptions::new().fill_overlaps());
    // Cut away all that is above the middle of the lower cube. What stays is
    // this half cube: the upper cube starts there.
    let above = Cuboid::new([4.0, 4.0, 1.25], [0.0, 0.0, 1.375]).unwrap();
    let shape = Combined::difference(mesh, above).unwrap();
    let n = 400_000;
    // Below 0.75, the solid has 0.75 of the lower cube, and 1/4 of the upper
    // one without their common part.
    let inside = shape.sample_interior(n, 2);
    let volume = 0.75 + 0.25 - 0.0625;
    let common = inside.iter().filter(|p| is_common(p)).count();
    check_share(common, n, 0.0625 / volume);

    // The bottom of each cube, the cut, and the walls. The hidden parts of
    // the walls and of the upper bottom are not there.
    let surface = shape.sample_surface(n, 3);
    let bottom = 1.0;
    let upper_bottom = 1.0 - 0.25;
    let cut = 2.0 - 0.25;
    let walls = 4.0 * 0.75 + 4.0 * 0.25 - 4.0 * 0.5 * 0.25;
    let area = bottom + upper_bottom + cut + walls;
    let at = |z: f64| surface.iter().filter(|p| (p[2] - z).abs() < 1e-9).count();
    check_share(at(0.0), n, bottom / area);
    check_share(at(0.5), n, upper_bottom / area);
    check_share(at(0.75), n, cut / area);
}

#[test]
fn a_thin_box_can_be_a_part() {
    let wall = 1e-6;
    let (vertices, faces) = cuboids(&[[[0.0; 3], [1.0; 3]], [[wall; 3], [1.0 - wall; 3]]]);
    let shell = Mesh::new(&vertices, &faces).unwrap();
    let inner = 1.0 - 2.0 * wall;
    let volume = 1.0 - inner * inner * inner;
    let [low, high] = shell.interior_size_bounds();
    assert!(low <= volume * (1.0 + 1e-9) && volume <= high * (1.0 + 1e-9));
    let inside = shell.sample_interior(20_000, 1);
    assert!(inside.iter().all(|p| shell.contains(*p)));
    assert!(!shell.contains([0.5; 3]));

    let half = Cuboid::new([2.0; 3], [1.25, 0.5, 0.5]).unwrap();
    let cut = Combined::intersection(shell, half).unwrap();
    let n = 200_000;
    let points = cut.sample_interior(n, 4);
    // From x = 0.25: one full side of 1, and 0.75 of the 4 others.
    let side = points.iter().filter(|p| p[0] > 1.0 - wall).count();
    check_share(side, n, 1.0 / (1.0 + 4.0 * 0.75));
}

/// No box fits this shell, so it is cut into exact pieces.
#[test]
fn a_thin_mesh_knows_its_volume() {
    let scale = 1.0 - 1e-6;
    let outer = [
        [0.0, 0.0, 0.0],
        [1.0, 0.1, 0.0],
        [0.2, 1.0, 0.1],
        [0.1, 0.3, 1.0],
    ];
    let center = [0, 1, 2].map(|i| outer.iter().map(|p| p[i]).sum::<f64>() / 4.0);
    let inner = outer.map(|p| [0, 1, 2].map(|i| center[i] + scale * (p[i] - center[i])));
    let faces = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
    let all: Vec<_> = faces
        .into_iter()
        .chain(faces.map(|f| f.map(|i| i + 4)))
        .collect();
    let shell = Mesh::new(&[outer, inner].concat(), &all).unwrap();

    let full = Mesh::convex_hull(&outer).unwrap().interior_size().unwrap();
    let volume = full * (1.0 - scale * scale * scale);
    let size = shell.interior_size().unwrap();
    assert!((size / volume - 1.0).abs() < 1e-8, "{size}, not {volume}");
    assert!(!shell.contains(center));

    // The cube around it changes nothing, but the shell is now a part.
    let around = Cuboid::new([4.0; 3], [0.0; 3]).unwrap();
    let part = Combined::intersection(shell.clone(), around).unwrap();
    let n = 100_000;
    let points = part.sample_interior(n, 5);
    assert!(points.iter().all(|p| shell.contains(*p)));
    // The 4 walls have the same volume, because all scale in the same way.
    let hull = |i: usize| {
        let corners = [0, 1, 2, 3].map(|j| if i == j { center } else { outer[j] });
        Mesh::convex_hull(&corners).unwrap()
    };
    for i in 0..4 {
        let wall = hull(i);
        check_share(
            points.iter().filter(|p| wall.contains(**p)).count(),
            n,
            0.25,
        );
    }
}
