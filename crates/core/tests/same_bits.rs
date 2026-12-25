//! The same seed must give the same bits on every system.
//!
//! The hashes below were made once. So this test fails when a system, a
//! processor or a change in the code gives other points, even in the last
//! digit. Changing a hash changes the points of every user: do it only on
//! purpose, and say it in the release notes.
//!
//! The shapes use whole numbers, fractions and basic operations only, so they
//! are the same everywhere too.

use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Rectangle, Shape, Sphere,
    Tetrahedron, Torus, Triangle, Triangle3D, BLOCK,
};

const SEEDS: [u64; 3] = [0, 7, u64::MAX];

/// The longest request: two full blocks and a part of a third one.
const LONGEST: usize = 2 * BLOCK + 77;

/// Around the places where the code that fills the points can change.
const LENGTHS: [usize; 16] = [
    0,
    1,
    2,
    3,
    5,
    8,
    31,
    64,
    65,
    127,
    128,
    300,
    BLOCK - 1,
    BLOCK,
    BLOCK + 1,
    2 * BLOCK + 1,
];

/// The FNV-1a hash, with 64 bits at a time.
fn hash<'a>(values: impl IntoIterator<Item = &'a f64>) -> u64 {
    values.into_iter().fold(0xcbf2_9ce4_8422_2325, |hash, v| {
        (hash ^ v.to_bits()).wrapping_mul(0x100_0000_01b3)
    })
}

fn bits<const D: usize>(points: &[[f64; D]]) -> Vec<[u64; D]> {
    points.iter().map(|p| p.map(f64::to_bits)).collect()
}

/// Hashes the points of all the seeds. It also checks that a shorter request
/// and a request by columns give the same bits.
fn hash_points<const D: usize>(
    rows: impl Fn(&mut [[f64; D]], u64),
    columns: impl Fn(&mut [f64], u64),
) -> u64 {
    let mut all = Vec::new();
    for seed in SEEDS {
        let mut long = vec![[0.0; D]; LONGEST];
        rows(&mut long, seed);
        for n in LENGTHS {
            let mut short = vec![[0.0; D]; n];
            rows(&mut short, seed);
            assert!(bits(&short) == bits(&long[..n]), "{n}");
        }
        for n in LENGTHS.into_iter().chain([LONGEST]) {
            let mut table = vec![0.0; D * n];
            columns(&mut table, seed);
            for (axis, column) in table.chunks(n.max(1)).enumerate() {
                let expected = long[..n].iter().map(|p| p[axis].to_bits());
                let column = column.iter().map(|v| v.to_bits());
                assert!(column.eq(expected), "{n} by columns");
            }
        }
        all.extend(long);
    }
    hash(all.iter().flatten())
}

/// The hashes of one shape: its limits, the points inside, and the points on
/// the surface.
///
/// The limits pick a part of the shape. A wrong last digit in a limit almost
/// never changes a point, so the points alone would not show it.
type Hashes = (&'static str, [u64; 3]);

fn hashes<const D: usize>(name: &'static str, shape: &impl Shape<D>, limits: &[f64]) -> Hashes {
    let inside = hash_points(
        |out, seed| shape.fill_interior(out, seed),
        |out, seed| shape.fill_interior_columns(out, seed),
    );
    let surface = hash_points(
        |out, seed| shape.fill_surface(out, seed),
        |out, seed| shape.fill_surface_columns(out, seed),
    );
    (name, [hash(limits), inside, surface])
}

/// A mesh does not give its limits, but they are in its debug text.
fn mesh_limits(mesh: &Mesh) -> Vec<f64> {
    let text = format!("{mesh:?}");
    let (_, rest) = text.split_once("triangle_limits: [").unwrap();
    let (list, _) = rest.split_once(']').unwrap();
    list.split(", ").map(|v| v.parse().unwrap()).collect()
}

/// Numbers from 0 to 1 that look random.
fn numbers() -> impl FnMut() -> f64 {
    let mut state = 1u32;
    move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state >> 8) / f64::from(1 << 24)
    }
}

/// A comb with teeth of many lengths, and two holes in its back.
fn comb() -> Polygon {
    let mut number = numbers();
    let mut vertices = vec![[31.0, -2.7], [-0.3, -3.1]];
    for tooth in 0..30 {
        let left = f64::from(tooth);
        vertices.push([left, 0.2 * number()]);
        vertices.push([left + 0.4 + 0.2 * number(), 1.0 + 7.0 * number()]);
    }
    let holes = [
        vec![[1.1, -2.2], [9.3, -1.9], [4.7, -0.4]],
        vec![[12.1, -2.0], [20.3, -2.1], [19.9, -0.3], [15.0, -1.7]],
    ];
    Polygon::with_holes(&vertices, &holes).unwrap()
}

/// Turns and stretches a point, so that nothing is along the axes.
fn tilt([x, y, z]: [f64; 3]) -> [f64; 3] {
    [
        0.9 * x - 0.3 * y + 0.1 * z + 0.7,
        0.2 * x + 0.8 * y - 0.4 * z - 1.3,
        0.1 * x + 0.5 * y + 0.7 * z + 0.4,
    ]
}

/// A solid with the form of an L, with a cavity in it.
fn hollow_l() -> Mesh {
    let outline = [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    let mut vertices: Vec<_> = [0.0, 1.0]
        .iter()
        .flat_map(|z| outline.map(|[x, y]| tilt([x, y, *z])))
        .collect();
    let mut faces = vec![vec![0, 1, 2, 3, 4, 5], vec![6, 7, 8, 9, 10, 11]];
    faces.extend((0..6).map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6]));
    let cavity = [
        [0.3, 0.3, 0.3],
        [2.7, 0.4, 0.3],
        [0.4, 0.8, 0.4],
        [0.5, 0.5, 0.8],
    ];
    vertices.extend(cavity.map(tilt));
    faces.extend([[12, 13, 14], [12, 13, 15], [13, 14, 15], [14, 12, 15]].map(|f| f.to_vec()));
    Mesh::new(&vertices, &faces).unwrap()
}

fn hull() -> Mesh {
    let mut number = numbers();
    let points: Vec<_> = (0..80)
        .map(|_| [3.0 * number(), 2.0 * number() - 1.0, number() / 3.0])
        .collect();
    Mesh::convex_hull(&points).unwrap()
}

fn all_hashes() -> Vec<Hashes> {
    let center = [0.1, -20.3, 3.7];
    let disk = Disk::new(1.7, [0.1, -20.3]).unwrap();
    let rectangle = Rectangle::new([1.7, 0.3], [0.1, -20.3]).unwrap();
    let triangle = Triangle::new([[0.1, 0.2], [3.3, 0.7], [1.9, 5.1]]).unwrap();
    let thin_triangle = Triangle::new([[0.1, 0.2], [3e8, 0.7], [1.9, 1e-3]]).unwrap();
    let comb = comb();
    let sphere = Sphere::new(1.7, center).unwrap();
    let cuboid = Cuboid::new([1.7, 0.3, 11.0], center).unwrap();
    let cylinder = Cylinder::new(1.7, 0.9, center).unwrap();
    let cone = Cone::new(1.7, 0.9, center).unwrap();
    let thin_cone = Cone::new(1.7e-3, 0.9e5, center).unwrap();
    let capsule = Capsule::new(1.7, 0.9, center).unwrap();
    let ellipsoid = Ellipsoid::new([3.1, 1.3, 0.1], center).unwrap();
    let torus = Torus::new(1.7, 0.9, center).unwrap();
    let corners = [
        [0.1, 0.2, 0.3],
        [3.3, 0.7, -0.4],
        [1.9, 5.1, 0.6],
        [0.7, 1.1, 7.7],
    ];
    let [a, b, c, _] = corners;
    let tetrahedron = Tetrahedron::new(corners).unwrap();
    let huge_tetrahedron = Tetrahedron::new(corners.map(|p| p.map(|v| v * 2e307))).unwrap();
    let triangle_3d = Triangle3D::new([a, b, c]).unwrap();
    let tiny_triangle_3d = Triangle3D::new([a, b, c].map(|p| p.map(|v| v * 1e-300))).unwrap();
    let hollow_l = hollow_l();
    let hull = hull();
    let ellipsoid_limits = [
        &ellipsoid.ratios()[..],
        &ellipsoid.law_limits(),
        &[ellipsoid.mean_square()],
    ];
    vec![
        hashes("disk", &disk, &[]),
        hashes("rectangle", &rectangle, &[rectangle.along_x()]),
        hashes("triangle", &triangle, &triangle.edge_limits()),
        hashes(
            "thin triangle",
            &thin_triangle,
            &thin_triangle.edge_limits(),
        ),
        hashes(
            "polygon",
            &comb,
            &[comb.edge_limits(), comb.triangle_limits()].concat(),
        ),
        hashes("sphere", &sphere, &[]),
        hashes("cuboid", &cuboid, &cuboid.face_limits()),
        hashes("cylinder", &cylinder, &[cylinder.side()]),
        hashes("cone", &cone, &[cone.side()]),
        hashes("thin cone", &thin_cone, &[thin_cone.side()]),
        hashes(
            "capsule",
            &capsule,
            &[capsule.cylinder_volume(), capsule.cylinder_surface()],
        ),
        hashes("ellipsoid", &ellipsoid, &ellipsoid_limits.concat()),
        hashes("torus", &torus, &[]),
        hashes("tetrahedron", &tetrahedron, &tetrahedron.face_limits()),
        hashes(
            "huge tetrahedron",
            &huge_tetrahedron,
            &huge_tetrahedron.face_limits(),
        ),
        hashes("triangle in 3D", &triangle_3d, &triangle_3d.edge_limits()),
        hashes(
            "tiny triangle in 3D",
            &tiny_triangle_3d,
            &tiny_triangle_3d.edge_limits(),
        ),
        hashes("mesh", &hollow_l, &mesh_limits(&hollow_l)),
        hashes("convex hull", &hull, &mesh_limits(&hull)),
    ]
}

#[rustfmt::skip]
const EXPECTED: [Hashes; 19] = [
    ("disk", [0xcbf29ce484222325, 0x9bb6d811f89cd041, 0x67709273a63f9de0]),
    ("rectangle", [0xd8b5e18c11fe5562, 0x1e9ed0bcc647852f, 0x4099c8a50780f5df]),
    ("triangle", [0x40d7fe5f0f9f202b, 0x644f3ec42e2bc175, 0x339456d863585749]),
    ("thin triangle", [0x99b812027b6d2f18, 0x6b349647089d0ddf, 0xc11eeea1dd473155]),
    ("polygon", [0x202c0806da857217, 0x3b1d7b2bbd32fe17, 0x385488c90783fcd9]),
    ("sphere", [0xcbf29ce484222325, 0x45a8d89ae723c22b, 0x35c5823555be2781]),
    ("cuboid", [0xaa60736dadaa8551, 0x6038d1efa60e55e4, 0x5ee8bb9cae39d096]),
    ("cylinder", [0xdfabf94d3eee0009, 0xa04c5eec772cd3c4, 0xc71d7f6bcf90a524]),
    ("cone", [0x26fe84df0c1f8f6c, 0xc0ea7ad46c1c26d3, 0xd4e5de2a4390737e]),
    ("thin cone", [0xc7bcdba2ab781c1c, 0x6c06107456fa4bdc, 0x21260a8ca1f7914f]),
    ("capsule", [0x6097a0934c74ce35, 0x49b45e4ab4bfdae7, 0x0b05e56cf0b529f3]),
    ("ellipsoid", [0x899175557ac4ac1c, 0x70872c37e2c4feac, 0x82a256694db6bd71]),
    ("torus", [0xcbf29ce484222325, 0x6915405a7b4bcf5b, 0x7257fa95ec748a3b]),
    ("tetrahedron", [0x021aa311bc428c8e, 0x69a3b76ab600e5e3, 0x501b5ad443b2af6c]),
    ("huge tetrahedron", [0xd8d8ee170d62275f, 0x5971acf8e9eb0811, 0x98ff273a9ce6c1b4]),
    ("triangle in 3D", [0xcded64dfd0eb11b2, 0xd4806398612abdf8, 0xa9d9438510bb0d75]),
    ("tiny triangle in 3D", [0xd0d08ddf833dedb3, 0xbb88c6a67aebbfb3, 0xdfa85e9f69e5d005]),
    ("mesh", [0xa9c2a662ac83bf11, 0x782ff9d26b0229ef, 0x8144b021e0512fbf]),
    ("convex hull", [0x6608f69f955003af, 0xe530a8f4abcaec5f, 0x230e399fa48e39d6]),
];

#[test]
fn every_system_gives_the_same_bits() {
    let found = all_hashes();
    let lines: Vec<_> = found
        .iter()
        .map(|(name, h)| {
            format!(
                "    ({name:?}, [{:#018x}, {:#018x}, {:#018x}]),",
                h[0], h[1], h[2]
            )
        })
        .collect();
    assert!(found == EXPECTED, "other bits:\n{}", lines.join("\n"));
}
