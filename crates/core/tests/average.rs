//! The exact averages here are worked out by hand, or are known formulas. They
//! never come from the code under test.

use std::{
    f64::consts::{E, PI},
    sync::atomic::{AtomicUsize, Ordering},
};

use rayon::prelude::*;
use ubiquitous_umbrella::{
    average, average_many, Average, AverageError, Combined, Cuboid, Cylinder, Disk, Goal, Mesh,
    Part, Polygon, Rectangle, Shape, ShapeError, Sphere, Torus, Triangle, Triangle3D,
};

const GOAL: Goal = Goal {
    relative: 1e-3,
    absolute: 0.0,
    smallest_detail: 1.0,
    most_evaluations: 1 << 20,
    seed: 0,
};

/// Checks some seeds. The error bar can be wrong in 1 % of the cases, so one
/// wrong bar is fine, but not two. It must never be wrong by a lot.
fn check<const D: usize>(
    shape: &impl Shape<D>,
    part: Part,
    exact: f64,
    most_evaluations: usize,
    function: impl Fn([f64; D]) -> f64 + Sync,
) {
    let mut wrong = 0;
    for seed in 0..8 {
        let goal = Goal { seed, ..GOAL };
        let answer = average(shape, part, &goal, &function).unwrap();
        assert!(answer.reached, "{answer:?}");
        assert!(answer.error <= 1e-3 * answer.value.abs(), "{answer:?}");
        assert!(answer.evaluations <= most_evaluations, "{answer:?}");
        let error = (answer.value - exact).abs();
        assert!(error <= 3.0 * answer.error, "{answer:?}, exact: {exact}");
        wrong += usize::from(error > answer.error);
    }
    assert!(wrong <= 1, "{wrong} of 8 error bars are wrong");
}

#[test]
fn smooth_functions_need_few_points() {
    let disk = Disk::new(2.0, [1.0, -1.0]).unwrap();
    // The mean of |p - center|² is r²/2, and 1 + 1 for the center.
    check(&disk, Part::Interior, 4.0, 256, |[x, y]| x * x + y * y);
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    // The mean of exp(z) is 3/e in the ball, and sinh(1) on the sphere.
    check(&ball, Part::Interior, 3.0 / E, 256, |[_, _, z]| z.exp());
    check(&ball, Part::Surface, 1.0f64.sinh(), 256, |[_, _, z]| {
        z.exp()
    });
    // Outside a sphere, the potential is the one of its center.
    let potential = |[x, y, z]: [f64; 3]| 1.0 / (x * x + y * y + (z - 2.0) * (z - 2.0)).sqrt();
    check(&ball, Part::Interior, 0.5, 1024, potential);
    check(&ball, Part::Surface, 0.5, 1024, potential);
    // Pappus: the mean distance to the axis on a torus is R + r²/2R.
    let torus = Torus::new(1.0, 0.5, [0.0; 3]).unwrap();
    check(&torus, Part::Surface, 1.125, 4096, |[x, y, _]| x.hypot(y));
}

#[test]
fn any_shape_works() {
    // A block with a hole: the mean of z² does not see the hole.
    let block = Cuboid::new([2.0, 2.0, 1.0], [0.0; 3]).unwrap();
    let drill = Cylinder::new(0.5, 3.0, [0.0; 3]).unwrap();
    let drilled = Combined::difference(block, drill).unwrap();
    check(&drilled, Part::Interior, 1.0 / 12.0, 1024, |[_, _, z]| {
        z * z
    });

    let l_shape = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    let polygon = Polygon::new(&l_shape).unwrap();
    // Three squares of side 1, at 0, 0 and 1. The mean of eˣ on [0, 1] is e - 1.
    let exact = (E - 1.0) * (2.0 + E) / 3.0;
    check(&polygon, Part::Interior, exact, 1024, |[x, _]| x.exp());

    let vertices: Vec<_> = [0.0, 1.0]
        .iter()
        .flat_map(|z| l_shape.map(|[x, y]| [x, y, *z]))
        .collect();
    let mut faces = vec![vec![0, 1, 2, 3, 4, 5], vec![6, 7, 8, 9, 10, 11]];
    faces.extend((0..6).map(|i| vec![i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6]));
    let mesh = Mesh::new(&vertices, &faces).unwrap();
    check(&mesh, Part::Interior, exact, 1024, |[x, _, _]| x.exp());

    // A flat triangle in space: x + y + z is 1 everywhere on it.
    let triangle = Triangle3D::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap();
    check(&triangle, Part::Interior, 1.0, 256, |p| p.iter().sum());
}

#[test]
fn a_jump_needs_more_points() {
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    // The cap above z = 0.3 has the volume π h² (3 - h) / 3, with h = 0.7.
    let exact = PI * 0.49 * 2.3 / 3.0 / (4.0 / 3.0 * PI);
    check(&ball, Part::Interior, exact, 1 << 19, |[_, _, z]| {
        f64::from(z > 0.3)
    });
}

/// Two shapes with corners, where all the points can miss the same corner. The
/// points then agree with each other, and only the other parts of the bar know.
#[test]
fn the_error_bar_holds_in_corners() {
    let wrong_bars = |relative: f64, run: &(dyn Fn(&Goal) -> (Average, f64) + Sync)| -> usize {
        let is_wrong = |seed| {
            let (answer, exact) = run(&Goal {
                seed,
                relative,
                ..GOAL
            });
            (answer.value - exact).abs() > answer.error
        };
        (0..150u64)
            .into_par_iter()
            .filter(|seed| is_wrong(*seed))
            .count()
    };
    // A flat box, with two small ends where eˣ is not the same at all.
    let [a, b, c] = [2.0, 0.7, 0.2];
    let plank = Cuboid::new([a, b, c], [0.0; 3]).unwrap();
    let exact = ((a * b + a * c) * 1f64.sinh() + b * c * 1f64.cosh()) / (a * b + a * c + b * c);
    let wrong = wrong_bars(1e-4, &|goal| {
        let answer = average(&plank, Part::Surface, goal, |[x, _, _]| x.exp());
        (answer.unwrap(), exact)
    });
    assert!(wrong <= 2, "{wrong} of 150 error bars are wrong");

    // A thin sheet. Often there is no point at all on one of its thin sides.
    let thin = 0.03;
    let sheet = Rectangle::new([thin, 1.0], [0.0; 2]).unwrap();
    let across = |[x, _]: [f64; 2]| (2.0 * (x / thin + 0.5)).exp();
    let e2 = 2f64.exp();
    let exact = (thin * (e2 - 1.0) + 1.0 + e2) / (2.0 * thin + 2.0);
    let wrong = wrong_bars(1e-2, &|goal| {
        let answer = average(&sheet, Part::Surface, goal, across);
        (answer.unwrap(), exact)
    });
    assert!(wrong <= 2, "{wrong} of 150 error bars are wrong");

    // A function with a kink. The width of the triangle at x is 1 - x.
    let triangle = Triangle::new([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]).unwrap();
    let exact = 0.1 + 0.8f64.powi(3) / 3.0;
    let wrong = wrong_bars(1e-2, &|goal| {
        let kink = |[x, _]: [f64; 2]| 0.1 + (x - 0.2).max(0.0);
        (
            average(&triangle, Part::Interior, goal, kink).unwrap(),
            exact,
        )
    });
    assert!(wrong <= 2, "{wrong} of 150 error bars are wrong");
}

/// A ball inside the shape, with a volume of 1/1000 of it.
#[test]
fn a_small_detail_is_found_when_its_size_is_given() {
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    let peak = |[x, y, z]: [f64; 3]| {
        let square = (x - 0.3) * (x - 0.3) + y * y + z * z;
        1.0 + 1000.0 * f64::from(square < 0.01)
    };
    let mut missed = 0;
    for seed in 0..10 {
        let goal = Goal {
            seed,
            relative: 0.02,
            ..GOAL
        };
        missed += usize::from(average(&ball, Part::Interior, &goal, peak).unwrap().value < 1.5);
        let goal = Goal {
            smallest_detail: 1e-3,
            ..goal
        };
        let answer = average(&ball, Part::Interior, &goal, peak).unwrap();
        assert!(answer.smallest_detail <= 1e-3);
        assert!(
            (answer.value - 2.0).abs() <= 1.5 * answer.error,
            "{answer:?}"
        );
    }
    // Too few evaluations for the detail: the answer says so.
    let goal = Goal {
        smallest_detail: 1e-3,
        most_evaluations: 1000,
        ..GOAL
    };
    let answer = average(&ball, Part::Interior, &goal, |_| 1.0).unwrap();
    assert!(!answer.reached && answer.smallest_detail > 1e-3);
    // Without its size, it is often missed.
    assert!(missed > 2, "{missed}");
}

#[test]
fn a_seed_gives_the_same_answer_with_any_number_of_threads() {
    let torus = Torus::new(1.0, 0.3, [0.0; 3]).unwrap();
    let run = |threads, seed| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        let goal = Goal {
            seed,
            relative: 1e-4,
            ..GOAL
        };
        pool.build().unwrap().install(|| {
            average(&torus, Part::Interior, &goal, |[x, y, z]| (x + y * z).exp()).unwrap()
        })
    };
    assert_eq!(run(1, 1), run(4, 1));
    assert_ne!(run(1, 1).value, run(1, 2).value);
}

#[test]
fn the_search_stops_at_the_limit() {
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    let count = AtomicUsize::new(0);
    let jump = |[x, _, _]: [f64; 3]| {
        count.fetch_add(1, Ordering::Relaxed);
        f64::from(x > 0.1)
    };
    let goal = Goal {
        relative: 1e-9,
        most_evaluations: 5000,
        ..GOAL
    };
    let answer = average(&ball, Part::Interior, &goal, jump).unwrap();
    assert!(!answer.reached);
    assert_eq!(answer.evaluations, 4096);
    assert_eq!(count.into_inner(), 4096);
    // The error bar is still right.
    let exact = PI * 0.81 * 2.1 / 3.0 / (4.0 / 3.0 * PI);
    assert!((answer.value - exact).abs() <= answer.error);
}

/// The mean is 0, so no share of it is large enough.
#[test]
fn an_absolute_error_works_for_an_answer_of_zero() {
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    let goal = Goal {
        absolute: 1e-3,
        ..GOAL
    };
    let answer = average(&ball, Part::Interior, &goal, |[x, _, _]| x.sin()).unwrap();
    assert!(answer.reached && answer.error <= 1e-3 && answer.value.abs() <= answer.error);
}

#[test]
fn wrong_input_gives_an_error() {
    let ball = Sphere::new(1.0, [0.0; 3]).unwrap();
    let with = |goal| average(&ball, Part::Interior, &goal, |[x, _, _]| x);
    for goal in [
        Goal {
            relative: 0.0,
            ..GOAL
        },
        Goal {
            relative: -1.0,
            ..GOAL
        },
        Goal {
            relative: f64::NAN,
            ..GOAL
        },
        Goal {
            absolute: f64::INFINITY,
            ..GOAL
        },
        Goal {
            smallest_detail: 0.0,
            ..GOAL
        },
        Goal {
            smallest_detail: 2.0,
            ..GOAL
        },
        Goal {
            most_evaluations: 255,
            ..GOAL
        },
    ] {
        assert!(
            matches!(with(goal), Err(AverageError::InvalidGoal(_))),
            "{goal:?}"
        );
    }
    let not_finite = average(&ball, Part::Interior, &GOAL, |[x, _, _]| x.ln());
    assert_eq!(not_finite, Err(AverageError::NotFinite));
    let short: Result<Average, _> = average_many(&ball, Part::Interior, &GOAL, |_| {
        Ok::<_, AverageError>(vec![1.0])
    });
    let expected = AverageError::WrongCount {
        points: 256,
        values: 1,
    };
    assert_eq!(short, Err(expected));

    let face = Mesh::new(&[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], &[[0, 1, 2]]).unwrap();
    let inside = average(&face, Part::Interior, &GOAL, |[x, _, _]| x);
    assert!(matches!(
        inside,
        Err(AverageError::NoInterior(ShapeError::OpenMesh(_)))
    ));
    let on_surface = average(&face, Part::Surface, &GOAL, |[x, _, _]| x).unwrap();
    assert!((on_surface.value - 1.0 / 3.0).abs() <= on_surface.error);
}
