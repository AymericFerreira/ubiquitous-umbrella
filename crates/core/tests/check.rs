//! Tests the checker with samplers that are known to be right or wrong.

use std::f64::consts::{PI, TAU};

use ubiquitous_umbrella::{
    check_points, Capsule, CheckError, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Part,
    Polygon, Rectangle, Report, Shape, Sphere, Tetrahedron, Torus, Triangle, Triangle3D, Verdict,
};
use Part::{Interior, Surface};

/// SplitMix64: a generator that the library does not use.
struct Random(u64);

impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn one_of(&mut self, count: usize) -> usize {
        (self.unit() * count as f64) as usize
    }
}

fn check<const D: usize>(
    shape: &impl Shape<D>,
    part: Part,
    n: usize,
    mut point: impl FnMut(&mut Random) -> [f64; D],
) -> Report<D> {
    let mut random = Random(7);
    let points: Vec<_> = (0..n).map(|_| point(&mut random)).collect();
    check_points(shape, part, &points).unwrap()
}

fn around(ring: f64, angle: f64, z: f64) -> [f64; 3] {
    [ring * angle.cos(), ring * angle.sin(), z]
}

/// A place on the unit sphere.
fn direction(random: &mut Random) -> [f64; 3] {
    let z = 2.0 * random.unit() - 1.0;
    around((1.0 - z * z).sqrt(), TAU * random.unit(), z)
}

/// The points of the library must pass, also after rounding to 32 bits.
fn accepts<const D: usize>(shape: &impl Shape<D>, name: &str) {
    for part in [Interior, Surface] {
        for n in [100, 3_000, 40_000] {
            for seed in 0..4 {
                let points = match part {
                    Interior => shape.sample_interior(n, seed),
                    Surface => shape.sample_surface(n, seed),
                };
                let rounded: Vec<_> = points
                    .iter()
                    .map(|p| p.map(|v| f64::from(v as f32)))
                    .collect();
                for points in [points, rounded] {
                    let report = check_points(shape, part, &points).unwrap();
                    assert_eq!(
                        report.verdict,
                        Verdict::Uniform,
                        "{name} {part:?} {n} {seed} {report:?}"
                    );
                    assert!(
                        report.misplaced < report.smallest_seen,
                        "{name} {part:?} {n} {report:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn accepts_right_points_of_flat_shapes() {
    accepts(&Disk::new(2.5, [3.0, -7.0]).unwrap(), "disk");
    accepts(
        &Rectangle::new([5.0, 0.1], [3.0, -7.0]).unwrap(),
        "rectangle",
    );
    accepts(
        &Triangle::new([[3.0, -7.0], [8.0, -6.0], [4.0, -4.5]]).unwrap(),
        "triangle",
    );
    let arrow = [
        [3.0, -7.0],
        [8.0, -6.5],
        [6.0, -5.5],
        [7.5, -2.0],
        [5.0, -4.0],
        [2.0, -3.0],
    ];
    accepts(&Polygon::new(&arrow).unwrap(), "polygon");
    // In the plane y = 0, rounding must not matter.
    let flat = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    accepts(&Triangle3D::new(flat).unwrap(), "triangle in 3D");
}

#[test]
fn accepts_right_points_of_round_shapes() {
    let center = [3.0, -7.0, 11.0];
    accepts(&Sphere::new(2.5, center).unwrap(), "sphere");
    accepts(&Cylinder::new(1.0, 3.0, center).unwrap(), "cylinder");
    accepts(&Cone::new(2.5, 1.5, center).unwrap(), "cone");
    accepts(&Capsule::new(1.0, 1.5, center).unwrap(), "capsule");
    accepts(
        &Ellipsoid::new([4.0, 2.0, 0.1], center).unwrap(),
        "ellipsoid",
    );
    accepts(&Torus::new(1.5, 1.0, center).unwrap(), "torus");
}

#[test]
fn accepts_right_points_of_solids_with_flat_faces() {
    accepts(
        &Cuboid::new([5.0, 0.8, 2.0], [3.0, -7.0, 11.0]).unwrap(),
        "cuboid",
    );
    let corners = [
        [3.0, -7.0, 11.0],
        [5.0, -5.5, 11.0],
        [5.0, -7.0, 12.0],
        [3.0, -5.5, 12.0],
    ];
    accepts(&Tetrahedron::new(corners).unwrap(), "tetrahedron");
    accepts(&Mesh::convex_hull(&corners).unwrap(), "mesh");
}

#[test]
fn accepts_other_right_methods() {
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    assert_eq!(
        check(&sphere, Surface, 50_000, direction).verdict,
        Verdict::Uniform
    );
    let rejection = |random: &mut Random| loop {
        let p = [0; 3].map(|_| 2.0 * random.unit() - 1.0);
        if p.iter().map(|v| v * v).sum::<f64>() < 1.0 {
            return p;
        }
    };
    assert_eq!(
        check(&sphere, Interior, 50_000, rejection).verdict,
        Verdict::Uniform
    );
}

/// The wrong methods of the lessons.
#[test]
fn rejects_the_wrong_methods_of_the_lessons() {
    const N: usize = 20_000;
    let wrong = |name: &str, verdict: Verdict| assert_eq!(verdict, Verdict::NotUniform, "{name}");

    let disk = Disk::new(1.0, [0.0; 2]).unwrap();
    wrong(
        "disk, uniform distance",
        check(&disk, Interior, N, |random| {
            let [x, y, _] = around(random.unit(), TAU * random.unit(), 0.0);
            [x, y]
        })
        .verdict,
    );
    wrong(
        "circle, uniform x",
        check(&disk, Surface, N, |random| {
            let x = 2.0 * random.unit() - 1.0;
            [x, (1.0 - x * x).sqrt() * [-1.0, 1.0][random.one_of(2)]]
        })
        .verdict,
    );

    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    wrong(
        "ball, uniform distance",
        check(&sphere, Interior, N, |random| {
            let r = random.unit();
            direction(random).map(|v| r * v)
        })
        .verdict,
    );
    wrong(
        "ball, square root",
        check(&sphere, Interior, N, |random| {
            let r = random.unit().sqrt();
            direction(random).map(|v| r * v)
        })
        .verdict,
    );
    wrong(
        "sphere, uniform angle from the pole",
        check(&sphere, Surface, N, |random| {
            let polar = PI * random.unit();
            around(polar.sin(), TAU * random.unit(), polar.cos())
        })
        .verdict,
    );
    wrong(
        "sphere, from a cube",
        check(&sphere, Surface, N, |random| {
            let p = [0; 3].map(|_| 2.0 * random.unit() - 1.0);
            let length = p.iter().map(|v| v * v).sum::<f64>().sqrt();
            p.map(|v| v / length)
        })
        .verdict,
    );

    let (radius, height) = (2.5, 1.5);
    let cone = Cone::new(radius, height, [0.0; 3]).unwrap();
    wrong(
        "cone, uniform height inside",
        check(&cone, Interior, N, |random| {
            let t = random.unit();
            let r = radius * t * random.unit().sqrt();
            around(r, TAU * random.unit(), height * (0.5 - t))
        })
        .verdict,
    );
    wrong(
        "cone, uniform height on the side",
        check(&cone, Surface, N, |random| {
            let slant = f64::hypot(radius, height);
            let on_side = random.unit() < slant / (slant + radius);
            let t = random.unit();
            let (share, t) = if on_side { (t, t) } else { (t.sqrt(), 1.0) };
            around(radius * share, TAU * random.unit(), height * (0.5 - t))
        })
        .verdict,
    );
    wrong(
        "cone, no slant",
        check(&cone, Surface, N, |random| {
            let on_side = random.unit() < height / (height + radius);
            let share = random.unit().sqrt();
            let t = if on_side { share } else { 1.0 };
            around(radius * share, TAU * random.unit(), height * (0.5 - t))
        })
        .verdict,
    );

    let (radius, height) = (1.0, 3.0);
    let cylinder = Cylinder::new(radius, height, [0.0; 3]).unwrap();
    let level = |random: &mut Random| height * (random.unit() - 0.5);
    wrong(
        "cylinder, uniform distance",
        check(&cylinder, Interior, N, |random| {
            around(radius * random.unit(), TAU * random.unit(), level(random))
        })
        .verdict,
    );
    wrong(
        "cylinder, no ends",
        check(&cylinder, Surface, N, |random| {
            around(radius, TAU * random.unit(), level(random))
        })
        .verdict,
    );
    wrong(
        "cylinder, same chance",
        check(&cylinder, Surface, N, |random| {
            let part = random.one_of(3) as f64;
            if part == 0.0 {
                around(radius, TAU * random.unit(), level(random))
            } else {
                let r = radius * random.unit().sqrt();
                around(r, TAU * random.unit(), (part - 1.5) * height)
            }
        })
        .verdict,
    );

    let radii = [4.0, 2.0, 1.0];
    let ellipsoid = Ellipsoid::new(radii, [0.0; 3]).unwrap();
    wrong(
        "ellipsoid, stretched sphere",
        check(&ellipsoid, Surface, N, |random| {
            let p = direction(random);
            [0, 1, 2].map(|i| radii[i] * p[i])
        })
        .verdict,
    );

    // A thin tube has a weak error, of about 6% of the points.
    let (major, minor) = (1.0, 0.2);
    let torus = Torus::new(major, minor, [0.0; 3]).unwrap();
    for part in [Interior, Surface] {
        wrong(
            "torus, uniform angle",
            check(&torus, part, N, |random| {
                let r = if part == Surface {
                    minor
                } else {
                    minor * random.unit().sqrt()
                };
                let tube = TAU * random.unit();
                around(major + r * tube.cos(), TAU * random.unit(), r * tube.sin())
            })
            .verdict,
        );
    }

    let triangle = Triangle::new([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]).unwrap();
    wrong(
        "triangle, weights divided by their sum",
        check(&triangle, Interior, N, |random| {
            let w = [0; 3].map(|_| random.unit());
            let sum: f64 = w.iter().sum();
            [w[1] / sum, w[2] / sum]
        })
        .verdict,
    );

    let cuboid = Cuboid::new([1.0, 1.0, 2.0], [0.0; 3]).unwrap();
    wrong(
        "box, same chance for each face",
        check(&cuboid, Surface, N, |random| {
            let axis = random.one_of(3);
            let sizes = [1.0, 1.0, 2.0];
            std::array::from_fn(|i| {
                let u = random.unit() - 0.5;
                sizes[i] * if i == axis { 0.5f64.copysign(u) } else { u }
            })
        })
        .verdict,
    );
}

/// Far from zero, or with very different sizes.
#[test]
fn accepts_right_points_in_hard_places() {
    let accepts = |report: Report<2>, name: &str| {
        assert_eq!(report.verdict, Verdict::Uniform, "{name} {report:?}");
    };
    let spike = [
        [-0.5, -0.5],
        [0.5, -0.5],
        [0.5, -1e-5],
        [100.0, 0.0],
        [0.5, 1e-5],
        [0.5, 0.5],
        [-0.5, 0.5],
    ];
    let spike = Polygon::new(&spike).unwrap();
    for n in [100, 1000] {
        for seed in 0..100 {
            for far in [3e3, 1e5, 5e6] {
                let disk = Disk::new(1.0, [far, far / 10.0]).unwrap();
                let points = disk.sample_interior(n, seed);
                accepts(check_points(&disk, Interior, &points).unwrap(), "disk");
            }
            let disk = Disk::new(1.0, [3000.0; 2]).unwrap();
            let points = disk.sample_interior(n, seed);
            let points: Vec<_> = points
                .iter()
                .map(|p| p.map(|v| f64::from(v as f32)))
                .collect();
            accepts(check_points(&disk, Interior, &points).unwrap(), "32 bits");
            let points = spike.sample_interior(n, seed);
            accepts(check_points(&spike, Interior, &points).unwrap(), "spike");
        }
    }
}

#[test]
fn rejects_wrong_points_in_hard_places() {
    let (radius, x, y) = (10.0, 5e5, 5e6);
    let disk = Disk::new(radius, [x, y]).unwrap();
    let report = check(&disk, Interior, 20_000, |random| {
        let [dx, dy, _] = around(radius * random.unit(), TAU * random.unit(), 0.0);
        [x + dx, y + dy]
    });
    assert_eq!(report.verdict, Verdict::NotUniform, "{report:?}");
    assert!((report.misplaced - 0.25).abs() < 0.04, "{report:?}");

    let wire = Cylinder::new(0.01, 1000.0, [0.0; 3]).unwrap();
    let report = check(&wire, Interior, 20_000, |random| {
        let level = 1000.0 * (random.unit() - 0.5);
        around(0.01 * random.unit(), TAU * random.unit(), level)
    });
    assert_eq!(report.verdict, Verdict::NotUniform, "{report:?}");

    let sheet = Cuboid::new([1.0, 1.0, 1e-5], [0.0; 3]).unwrap();
    let report = check(&sheet, Interior, 20_000, |random| {
        [random.unit() - 0.5, random.unit() - 0.5, 0.0]
    });
    assert_eq!(report.verdict, Verdict::NotUniform, "{report:?}");
}

#[test]
fn accepts_points_from_a_text_file() {
    let sphere = Sphere::new(1.0, [0.0, 0.0, 30.0]).unwrap();
    for digits in [3, 5] {
        for seed in 0..20 {
            let mut points = sphere.sample_surface(20_000, seed);
            for v in points.iter_mut().flatten() {
                *v = format!("{v:.digits$}").parse().unwrap();
            }
            let report = check_points(&sphere, Surface, &points).unwrap();
            assert_eq!(report.verdict, Verdict::Uniform, "{digits} {report:?}");
        }
    }
}

#[test]
fn measures_the_error() {
    // Half of the points are in a disk with a quarter of the area.
    let disk = Disk::new(2.0, [5.0, 1.0]).unwrap();
    let report = check(&disk, Interior, 200_000, |random| {
        let [x, y, _] = around(2.0 * random.unit(), TAU * random.unit(), 0.0);
        [5.0 + x, 1.0 + y]
    });
    // The density is R / 2r. It is above 1 up to R / 2. The points there are
    // 1/2 of all, for 1/4 of the area.
    assert!((report.misplaced - 0.25).abs() < 0.03, "{report:?}");
    let [x, y] = report.crowded.place;
    assert!(
        (x - 5.0).hypot(y - 1.0) < 0.5 && report.crowded.times > 1.8,
        "{report:?}"
    );
    let [x, y] = report.empty.place;
    assert!(
        (x - 5.0).hypot(y - 1.0) > 1.2 && report.empty.times < 0.7,
        "{report:?}"
    );
}

#[test]
fn sees_a_spiral_and_repeated_points() {
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    let n = 20_000;
    let mut i = 0.0;
    let spiral = check(&sphere, Surface, n, |_| {
        i += 1.0;
        let z = 1.0 - (2.0 * i - 1.0) / n as f64;
        around((1.0 - z * z).sqrt(), PI * (3.0 - 5.0f64.sqrt()) * i, z)
    });
    assert_eq!(spiral.verdict, Verdict::TooEven, "{spiral:?}");

    let few: Vec<_> = sphere.sample_surface(200, 1);
    let repeated: Vec<_> = few.iter().copied().cycle().take(n).collect();
    let report = check_points(&sphere, Surface, &repeated).unwrap();
    assert_eq!(report.verdict, Verdict::Repeated, "{report:?}");

    // Each point twice: the shape is still well covered.
    let twice: Vec<_> = sphere.sample_surface(500, 1).repeat(2);
    let report = check_points(&sphere, Surface, &twice).unwrap();
    assert_eq!(report.verdict, Verdict::Repeated, "{report:?}");
}

#[test]
fn rejects_a_wrong_size_or_place() {
    let sphere = Sphere::new(1.0, [0.0; 3]).unwrap();
    for (radius, x) in [(1.01, 0.0), (0.99, 0.0), (1.0, 0.03)] {
        let other = Sphere::new(radius, [x, 0.0, 0.0]).unwrap();
        for part in [Interior, Surface] {
            let points = match part {
                Interior => other.sample_interior(100_000, 1),
                Surface => other.sample_surface(100_000, 1),
            };
            let report = check_points(&sphere, part, &points).unwrap();
            assert_eq!(
                report.verdict,
                Verdict::NotUniform,
                "{radius} {x} {report:?}"
            );
        }
    }
}

#[test]
fn refuses_points_that_cannot_be_checked() {
    let disk = Disk::new(1.0, [0.0; 2]).unwrap();
    let mut points = disk.sample_interior(100, 1);
    assert_eq!(
        check_points(&disk, Interior, &points[1..]),
        Err(CheckError::TooFewPoints)
    );
    points[7][1] = f64::NAN;
    assert_eq!(
        check_points(&disk, Interior, &points),
        Err(CheckError::NotFinite(7))
    );
    // With 32 bits, there are only a few possible places in this disk.
    let far = Disk::new(1.0, [1e7; 2]).unwrap();
    let points: Vec<_> = far
        .sample_interior(1000, 1)
        .iter()
        .map(|p| p.map(|v| f64::from(v as f32)))
        .collect();
    assert_eq!(
        check_points(&far, Interior, &points),
        Err(CheckError::TooFewDigits)
    );
}
