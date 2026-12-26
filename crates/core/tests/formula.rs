//! Traps for shapes given by a formula: thin sheets, surfaces that are very
//! close, tiny parts, and places where the surface has no clear direction.

use std::f64::consts::PI;

use ubiquitous_umbrella::{
    Combined, Cuboid, Formula, FormulaError, Region, Shape, Sphere, Uniform,
};

const N: usize = 200_000;

const GYROID: &str = "max(x^2+y^2+z^2-1, abs(sin(6.6*x)*cos(6.6*y)+sin(6.6*y)*cos(6.6*z)\
                      +sin(6.6*z)*cos(6.6*x))-0.1)";

fn solid(text: &str) -> Formula<3> {
    Formula::new(text, [-2.0; 3], [2.0; 3]).unwrap()
}

fn error(text: &str) -> FormulaError {
    Formula::new(text, [-2.0; 3], [2.0; 3]).unwrap_err()
}

/// Checks that a count of points is close to its share.
fn is_near(count: usize, n: usize, share: f64) -> bool {
    let (n, count) = (n as f64, count as f64);
    (count - n * share).abs() < 4.0 * (n * share * (1.0 - share)).sqrt().max(1.0)
}

fn check_share<const D: usize>(
    points: &[[f64; D]],
    share: f64,
    is_there: impl Fn(&[f64; D]) -> bool,
) {
    let count = points.iter().filter(|p| is_there(p)).count();
    assert!(
        is_near(count, points.len(), share),
        "{count} of {} points, but the share is {share}",
        points.len()
    );
}

/// Counts candidates with the seeds of a shape.
struct Tries<'a, const D: usize>(&'a dyn Region<D>);

impl<const D: usize> Shape<D> for Tries<'_, D> {
    fn interior_point(&self, random: &mut Uniform) -> [f64; D] {
        [f64::from(u8::from(self.0.interior_candidate(random).is_some())); D]
    }

    fn surface_point(&self, random: &mut Uniform) -> [f64; D] {
        [f64::from(u8::from(self.0.surface_candidate(random).is_some())); D]
    }
}

/// Estimates the sizes of the interior and of the surface, from the share of
/// the candidates that give a point.
fn sizes<const D: usize>(shape: &dyn Region<D>) -> [f64; 2] {
    let share = |tries: Vec<[f64; D]>| tries.iter().map(|t| t[0]).sum::<f64>() / tries.len() as f64;
    let tries = Tries(shape);
    [
        share(tries.sample_interior(4_000_000, 3)) * shape.interior_cover(),
        share(tries.sample_surface(4_000_000, 3)) * shape.surface_cover(),
    ]
}

fn check_sizes<const D: usize>(shape: &Formula<D>, interior: f64, surface: f64) {
    let [volume, area] = sizes(shape);
    assert!(
        (volume / interior - 1.0).abs() < 0.004,
        "{shape:?}: {volume}, not {interior}"
    );
    assert!(
        (area / surface - 1.0).abs() < 0.004,
        "{shape:?}: {area}, not {surface}"
    );
    let [low, high] = shape.interior_size_bounds();
    assert!(
        low <= interior && interior <= high,
        "{shape:?}: {low} to {high}"
    );
}

#[test]
fn a_very_thin_flat_sheet() {
    let sheet = Formula::new("abs(z) - 1e-5", [-1.0; 3], [1.0; 3]).unwrap();
    check_sizes(&sheet, 8e-5, 8.00016);
    let surface = sheet.sample_surface(N, 1);
    assert!(surface.iter().all(|p| p[2].abs() < 1e-5 + 1e-15));
    check_share(&surface, 0.5, |p| p[2] > 0.0);
    check_share(&surface, 0.25, |p| p[0] > 0.0 && p[2] > 0.0);
    let inside = sheet.sample_interior(N, 1);
    check_share(&inside, 0.25, |p| p[2] > 5e-6);
}

#[test]
fn thin_sheets_that_are_not_flat() {
    let tilted = solid("abs(x + 2*y + 3*z) - 1e-4");
    let surface = tilted.sample_surface(N, 1);
    check_share(&surface, 0.5, |[x, y, z]| x + 2.0 * y + 3.0 * z > 0.0);
    assert!(tilted.unclear_cells().is_empty());

    // The two sides are spheres with the radii a and b.
    let shell = solid("abs(x^2 + y^2 + z^2 - 1) - 1e-3");
    let [a, b] = [(1.0f64 - 1e-3).sqrt(), (1.0f64 + 1e-3).sqrt()];
    let volume = 4.0 / 3.0 * PI * (b.powi(3) - a.powi(3));
    check_sizes(&shell, volume, 4.0 * PI * (a * a + b * b));
    let surface = shell.sample_surface(N, 1);
    let is_outside = |[x, y, z]: &[f64; 3]| x * x + y * y + z * z > 1.0;
    check_share(&surface, b * b / (a * a + b * b), is_outside);
    check_share(&surface, 0.125, |p| p.iter().all(|v| *v > 0.0));

    // Here only one try in a thousand gives a point inside.
    let shell = solid("abs(x^2 + y^2 + z^2 - 1) - 1e-5");
    let inside = shell.sample_interior(20_000, 1);
    check_share(&inside, 0.5, is_outside);
    check_share(&inside, 0.25, |p| p[2] > 0.5);
}

#[test]
fn two_sheets_that_are_very_close() {
    // Two slabs with a gap of 1e-6.
    let slabs = Formula::new(
        "min(abs(z + 0.3) - 0.3, abs(z - 0.300001) - 0.3)",
        [0.0, 0.0, -1.0],
        [1.0; 3],
    )
    .unwrap();
    check_sizes(&slabs, 1.2, 8.8);
    let surface = slabs.sample_surface(N, 1);
    check_share(&surface, 1.0 / 8.8, |p| p[2].abs() < 1e-12);
    check_share(&surface, 1.0 / 8.8, |p| (p[2] - 1e-6).abs() < 1e-12);

    // The slopes of this product are 0 between the two spheres. Cells would
    // have to be smaller than their distance.
    assert!(matches!(
        error("(x^2 + y^2 + z^2 - 1)^2 - 1e-10"),
        FormulaError::UnclearSurface { .. }
    ));
}

#[test]
fn surfaces_that_almost_touch() {
    // Two balls with a gap of 2e-6, and then almost no neck between them.
    let balls = solid("min((x-0.500001)^2+y^2+z^2, (x+0.500001)^2+y^2+z^2) - 0.25");
    check_sizes(&balls, PI / 3.0, 2.0 * PI);
    assert!(balls.unclear_cells().is_empty());

    // The lemniscate, a little below and above the crossing in the middle.
    for shift in ["- 1e-8", "+ 1e-8"] {
        let text = format!("(x^2 + y^2)^2 - 2*(x^2 - y^2) {shift}");
        let shape = Formula::new(&text, [-2.0; 2], [2.0; 2]).unwrap();
        assert!(shape.unclear_cells().is_empty());
        // The area is 2. The length is the constant of the lemniscate, 2.622,
        // times 2 and times the root of 2.
        check_sizes(&shape, 2.0, 2.0 * 2.622_057_554_292 * 2f64.sqrt());
    }
}

/// A grid with 1000 steps on each axis would not see this ball.
#[test]
fn a_tiny_separate_ball() {
    let text = "min(x^2 + y^2 + z^2 - 1, (x-1.7)^2 + (y-1.7)^2 + (z-1.7)^2 - 1e-4)";
    let shape = solid(text);
    let is_tiny = |p: &[f64; 3]| p[0] > 1.5;
    check_share(&shape.sample_surface(1_000_000, 1), 1e-4 / 1.0001, is_tiny);
    let inside = shape.sample_interior(4_000_000, 1);
    assert!(inside.iter().filter(|p| is_tiny(p)).count() < 20);
    assert!(inside.iter().any(is_tiny));

    let alone = solid("(x-1.7)^2 + (y-1.7)^2 + (z-1.7)^2 - 1e-10");
    check_sizes(&alone, 4.0 / 3.0 * PI * 1e-15, 4.0 * PI * 1e-10);
}

#[test]
fn a_surface_exactly_between_two_cells() {
    // The cells are cut at x = 0. A share of the points must be on it, and not
    // twice this share. The last ones have rounding errors at x = 0.
    for text in ["x", "-x", "(x + 0.1) - 0.1", "3*x*(x^2 + 0.7)", "sin(x)"] {
        let shape = solid(text);
        check_sizes(&shape, 32.0, 64.0);
        let surface = shape.sample_surface(N, 1);
        check_share(&surface, 0.25, |p| p[0].abs() < 1e-15);
    }
    // Inside: the ball for x > 0, and all but the ball for x < 0.
    let shape = solid("x*(x^2 + y^2 + z^2 - 1)");
    check_sizes(&shape, 32.0, 64.0 + 4.0 * PI);
    let surface = shape.sample_surface(N, 1);
    check_share(&surface, 16.0 / (64.0 + 4.0 * PI), |p| p[0].abs() < 1e-15);
}

#[test]
fn boxes_that_share_a_face_have_no_wall() {
    let text = "min(max(abs(x-0.5), abs(y), abs(z)), max(abs(x+0.5), abs(y), abs(z))) - 0.5";
    let shape = solid(text);
    check_sizes(&shape, 2.0, 10.0);
    let surface = shape.sample_surface(N, 1);
    assert!(!surface
        .iter()
        .any(|p| p[0].abs() < 1e-9 && p[1].abs().max(p[2].abs()) < 0.499));
    // When no cell ends at the wall, there is an error and no wrong point.
    assert!(matches!(
        error("-abs(x - 0.3)"),
        FormulaError::UnclearSurface { .. }
    ));
}

#[test]
fn edges_need_no_unclear_cells() {
    for text in [
        "max(abs(x), abs(y), abs(z)) - 1",
        "abs(x) + abs(y) + abs(z) - 1",
        "max(x^2 + y^2 + z^2 - 1, -(x-1)^2 - y^2 - z^2 + 0.3)",
        "sqrt(max(abs(x)-0.7, 0)^2 + max(abs(y)-0.7, 0)^2 + max(abs(z)-0.7, 0)^2) - 0.3",
        GYROID,
    ] {
        assert_eq!(solid(text).unclear_cells().len(), 0, "{text}");
    }
}

#[test]
fn a_surface_that_crosses_itself() {
    // Two cones that meet at their tips. The box cuts them.
    let cones = Formula::new("x^2 + y^2 - z^2", [-1.0; 3], [1.0; 3]).unwrap();
    check_sizes(&cones, 2.0 / 3.0 * PI, 2.0 * PI * (2f64.sqrt() + 1.0));
    let cells = cones.unclear_cells();
    assert!((1..100).contains(&cells.len()), "{}", cells.len());
    for [low, high] in cells {
        assert!((0..3).all(|i| low[i] <= 0.0 && 0.0 <= high[i] && high[i] - low[i] < 1e-3));
    }
    // Two planes that cross in a line.
    let planes = solid("x*y");
    check_sizes(&planes, 32.0, 80.0);
    assert!(planes.unclear_cells().len() < 100);
}

#[test]
fn shapes_that_are_empty_or_not_clear() {
    use FormulaError::*;
    assert_eq!(error("x^2 + y^2 + z^2"), NothingInside);
    assert_eq!(
        error("(x-0.3)^2 + (y-0.3)^2 + (z-0.3)^2 + 1e-9"),
        NothingInside
    );
    assert_eq!(error("(x^2 + y^2 + z^2 - 1)^2"), NothingInside);
    assert_eq!(error("1"), NothingInside);
    assert_eq!(error("(x+2*y+3*z)^2 - 1e-24"), TooThin);
    // Everything is inside, but the formula is 0 on a whole sphere.
    assert!(matches!(error("-(x^2+y^2+z^2-1)^2"), UnclearSurface { .. }));
    // This one is 0 in almost half of the box, but there it is not negative.
    check_sizes(&solid("min(x - 0.1, 0)"), 33.6, 65.6);
}

#[test]
fn formulas_that_are_not_a_number() {
    use FormulaError::*;
    assert_eq!(error("x + sqrt(y) - 1"), NegativeRoot { position: 5 });
    assert_eq!(error("sqrt(-1) + x"), NegativeRoot { position: 1 });
    // A part that never wins must be a number too.
    assert_eq!(error("max(x, sqrt(-4 - y))"), NegativeRoot { position: 8 });
    assert_eq!(error("1/x"), DivisionByZero { position: 2 });
    assert_eq!(error("x/(1-1)"), DivisionByZero { position: 2 });
    assert_eq!(error("x/x - 2"), DivisionByZero { position: 2 });
    assert_eq!(error("sin(1e9*x)"), AngleTooLarge { position: 1 });
    // This is fine: the root never gets a number below 0. It is a plane at
    // z = 0.5 with a part of a ball on it.
    let ball = 0.75 * PI;
    check_sizes(
        &solid("z - sqrt(max(0.25, 1 - x^2 - y^2))"),
        32.0 + 2.0 / 3.0 * PI * (1.0 - 0.125) + 0.5 * (16.0 - ball),
        16.0 + 40.0 + PI + (16.0 - ball),
    );
}

#[test]
fn bad_boxes() {
    let new = |low, high| Formula::<2>::new("x", low, high).err();
    use FormulaError::*;
    for (low, high) in [
        ([1.0, 0.0], [1.0, 1.0]),
        ([2.0, 0.0], [1.0, 1.0]),
        ([f64::NAN, 0.0], [1.0, 1.0]),
        ([f64::NEG_INFINITY, 0.0], [1.0, 1.0]),
    ] {
        assert_eq!(new(low, high), Some(InvalidBox));
    }
    for (low, high) in [
        ([0.0, 1e10], [1.0, 1e10 + 1.0]),
        ([-1e100, 0.0], [1e100, 1.0]),
        ([-1e-100, 0.0], [1e-100, 1.0]),
    ] {
        assert_eq!(new(low, high), Some(BoxOutOfRange));
    }
}

/// The area of the gyroid sheet, with a method that shares nothing with the
/// package. The volume between the formula at -e and at e, with the slope as a
/// weight, is 2e times the area.
fn area_of_gyroid_sheet() -> f64 {
    const E: f64 = 0.01;
    let mut state = 1u64;
    let mut next = || {
        // SplitMix64
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        2.0 * ((z ^ (z >> 31)) as f64 / u64::MAX as f64) - 1.0
    };
    const TRIES: usize = 20_000_000;
    let (mut sheets, mut caps) = (0.0, 0.0);
    for _ in 0..TRIES {
        let p = [next(), next(), next()];
        let square: f64 = p.iter().map(|v| v * v).sum();
        let ([sx, sy, sz], [cx, cy, cz]) = (p.map(|v| (6.6 * v).sin()), p.map(|v| (6.6 * v).cos()));
        let gyroid = sx * cy + sy * cz + sz * cx;
        if square < 1.0 && (gyroid.abs() - 0.1).abs() < E {
            let slope = [cx * cy - sz * sx, cy * cz - sx * sy, cz * cx - sy * sz];
            sheets += 6.6 * slope.iter().map(|v| v * v).sum::<f64>().sqrt();
        }
        if (square - 1.0).abs() < E && gyroid.abs() < 0.1 {
            caps += 2.0 * square.sqrt();
        }
    }
    (sheets + caps) * 8.0 / TRIES as f64 / (2.0 * E)
}

#[test]
fn gyroid_sheet_in_a_ball() {
    let shape = Formula::new(GYROID, [-1.1; 3], [1.1; 3]).unwrap();
    let [volume, area] = sizes(&shape);
    let expected = area_of_gyroid_sheet();
    assert!(
        (area / expected - 1.0).abs() < 0.006,
        "{area}, not {expected}"
    );
    let [low, high] = shape.interior_size_bounds();
    assert!(low < volume && volume < high);

    let gyroid = |[x, y, z]: &[f64; 3]| {
        let [x, y, z] = [x, y, z].map(|v| 6.6 * v);
        x.sin() * y.cos() + y.sin() * z.cos() + z.sin() * x.cos()
    };
    let inside = shape.sample_interior(N, 1);
    assert!(inside.iter().all(|p| gyroid(p).abs() < 0.1 + 1e-13));
    let surface = shape.sample_surface(N, 1);
    let is_on_ball = |p: &&[f64; 3]| (p.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-12;
    let on_ball = surface.iter().filter(is_on_ball).count();
    assert!(on_ball > N / 200);
    let is_on_sheet = |p: &&[f64; 3]| (gyroid(p).abs() - 0.1).abs() < 1e-12;
    assert!(surface.iter().all(|p| is_on_ball(&p) || is_on_sheet(&p)));
    // The two sides of the sheet are the same shape, mirrored.
    check_share(&surface, 0.5, |p| gyroid(p) > 0.0);
}

/// The points inside, and a small step to each side of the surface.
#[test]
fn a_formula_knows_its_points() {
    for text in [
        GYROID,
        "max(abs(x), abs(y), z^2) - 1",
        "x + sin(3*y)*z",
        "-1",
    ] {
        let shape = solid(text);
        let inside = shape.sample_interior(20_000, 1);
        assert!(inside.iter().all(|p| shape.contains(*p)));
        let [low, high] = shape.bounds();
        let is_in = |p: &[f64; 3]| (0..3).all(|i| low[i] <= p[i] && p[i] <= high[i]);
        assert!(inside.iter().all(is_in));
        assert!(shape.sample_surface(20_000, 1).iter().all(is_in));
    }
    let shape = solid("-1");
    assert!(shape.contains([2.0; 3]) && !shape.contains([2.0, 2.0, 2.1]));
    assert!(!shape.contains([f64::NAN, 0.0, 0.0]));
    assert_eq!(shape.interior_size_bounds(), [64.0; 2]);
    assert_eq!((shape.interior_size(), shape.surface_size()), (None, None));
}

#[test]
fn points_do_not_depend_on_threads_or_on_the_request() {
    let run = |threads| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
        pool.unwrap().install(|| {
            let shape = Formula::new(GYROID, [-1.1; 3], [1.1; 3]).unwrap();
            [
                shape.sample_interior(50_000, 7),
                shape.sample_surface(50_000, 7),
            ]
        })
    };
    let long = run(1);
    assert_eq!(long, run(8));
    let shape = Formula::new(GYROID, [-1.1; 3], [1.1; 3]).unwrap();
    for n in [1, 16_384, 16_385] {
        assert_eq!(shape.sample_interior(n, 7), long[0][..n]);
        assert_eq!(shape.sample_surface(n, 7), long[1][..n]);
    }
}

#[test]
fn a_formula_can_be_a_part_of_a_combination() {
    let ball = solid("x^2 + y^2 + z^2 - 1");
    let cube = Cuboid::new([1.0; 3], [0.5; 3]).unwrap();
    // The cube takes away one eighth of the ball, and adds 3 quarters of a
    // disk.
    let rest = Combined::difference(ball.clone(), cube).unwrap();
    let interior = 4.0 / 3.0 * PI * 7.0 / 8.0;
    let surface = 4.0 * PI * 7.0 / 8.0 + 3.0 / 4.0 * PI;
    let [volume, area] = sizes(&rest);
    assert!((volume / interior - 1.0).abs() < 0.004, "{volume}");
    assert!((area / surface - 1.0).abs() < 0.004, "{area}");
    let on_cube = |p: &[f64; 3]| p.contains(&0.0);
    check_share(&rest.sample_surface(N, 1), 0.75 * PI / surface, on_cube);

    // The same ball twice is still one ball.
    let twice = Combined::union(Sphere::new(1.0, [0.0; 3]).unwrap(), ball).unwrap();
    let [volume, area] = sizes(&twice);
    assert!((volume / (4.0 / 3.0 * PI) - 1.0).abs() < 0.004, "{volume}");
    assert!((area / (4.0 * PI) - 1.0).abs() < 0.004, "{area}");

    let gyroid = Formula::new(GYROID, [-1.1; 3], [1.1; 3]).unwrap();
    let part = Combined::intersection(gyroid, cube).unwrap();
    let inside = part.sample_interior(10_000, 1);
    assert!(inside.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
}

/// These are the first points on Linux. Other systems must give the same bits.
#[test]
fn every_system_gives_the_same_points() {
    let shape = Formula::new(GYROID, [-1.1; 3], [1.1; 3]).unwrap();
    let digest = |points: Vec<[f64; 3]>| {
        points.iter().flatten().fold(0u64, |digest, v| {
            (digest.rotate_left(5) ^ v.to_bits()).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        })
    };
    let digests = [
        digest(shape.sample_interior(10_000, 1)),
        digest(shape.sample_surface(10_000, 1)),
    ];
    assert_eq!(
        digests,
        [14_662_518_280_222_727_940, 10_389_639_883_342_280_392]
    );
}
