//! Checks of the parser and of the proofs. The tests that points are uniform
//! are in the folder `tests`.

use super::{
    bounds::{Judge, Pass},
    cells::{Cell, Cover, Effort, Forms, Picker},
    error::FormulaError,
    parse::parse,
    steps::{Op, Steps},
    surface::Surface,
    Formula,
};
use crate::{Shape, Uniform};

fn value(text: &str, p: [f64; 3]) -> f64 {
    parse(text, 3).unwrap().value(p)
}

#[test]
fn formulas_have_the_right_value() {
    let p = [2.0, 3.0, 5.0];
    for (text, expected) in [
        ("x", 2.0),
        (" 1 + 2*3 ", 7.0),
        ("(1+2)*3", 9.0),
        ("10-3-2", 5.0),
        ("24/4/3", 2.0),
        ("-x^2", -4.0),
        ("(-x)^2", 4.0),
        ("2^3^2", 512.0),
        ("x^0 + y^1 + z^3", 129.0),
        ("x^-2", 0.25),
        ("2*-y", -6.0),
        ("--x", 2.0),
        ("+x", 2.0),
        ("1e2 + .5 + 2. + 1E-1", 102.6),
        ("sqrt(x*8)", 4.0),
        ("abs(x-y) + abs(y-x)", 2.0),
        ("min(z, x, y) + max(x, z, y)", 7.0),
        ("min(x, max(y, z)/5)", 1.0),
        ("x*x - x^2", 0.0),
        ("cos(0) + sin(0)", 1.0),
        ("cos(pi)", -1.0),
    ] {
        assert_eq!(value(text, p), expected, "{text}");
    }
    let near = |text, expected: f64| assert!((value(text, p) - expected).abs() < 4e-15, "{text}");
    near("sin(x) + cos(x)", 2f64.sin() + 2f64.cos());
    near("sin(x*y) - cos(-z)", 6f64.sin() - 5f64.cos());
    near("cos(x)", 2f64.cos());
    near("x^7/100", 1.28);
}

#[test]
fn the_same_step_is_done_only_once() {
    let steps = parse("sin(6*x)*cos(6*x) + sin(x*6)*(2*3+1-1) + 0*(1-1)", 3).unwrap();
    // 6x, sine, cosine, two products, sum, and the last sum with 0.
    assert_eq!(steps.ops.len(), 7);
    assert!(steps.constants.len() <= 2);
    let steps = parse("max(x, x) + abs(x) - abs(x)", 3).unwrap();
    assert_eq!(steps.ops, [Op::Abs(0), Op::Add(0, 3), Op::Sub(4, 3)]);
}

#[test]
fn errors_tell_the_position() {
    use FormulaError::*;
    let unexpected = |position, character| UnexpectedCharacter {
        position,
        character,
    };
    let name = |position, name: &str| UnknownName {
        position,
        name: name.into(),
    };
    for (text, expected) in [
        ("", UnexpectedEnd),
        ("   ", UnexpectedEnd),
        ("x +", UnexpectedEnd),
        ("(x", UnexpectedEnd),
        ("sin(", UnexpectedEnd),
        ("sin x", unexpected(5, 'x')),
        ("x + * y", unexpected(5, '*')),
        ("2x", unexpected(2, 'x')),
        ("x y", unexpected(3, 'y')),
        ("x)", unexpected(2, ')')),
        ("x**2", unexpected(3, '*')),
        ("()", unexpected(2, ')')),
        ("x\u{b2}", unexpected(2, '\u{b2}')),
        ("\u{e9}+x+", unexpected(1, '\u{e9}')),
        ("x < 1", unexpected(3, '<')),
        ("x,y", unexpected(2, ',')),
        ("x + foo(1)", name(5, "foo")),
        ("X", name(1, "X")),
        ("exp(x)", name(1, "exp")),
        ("x + z", NoThirdAxis { position: 5 }),
        ("1e999", BadNumber { position: 1 }),
        ("x + .", BadNumber { position: 5 }),
        ("1.2.3", unexpected(4, '.')),
        ("x^0.5", BadPower { position: 3 }),
        ("x^y", BadPower { position: 3 }),
        ("x^101", BadPower { position: 3 }),
        ("x^(1/0)", BadPower { position: 3 }),
        (
            "sqrt(x, y)",
            WrongCount {
                position: 1,
                name: "sqrt",
            },
        ),
        (
            "1 + max(x)",
            WrongCount {
                position: 5,
                name: "max",
            },
        ),
    ] {
        assert_eq!(parse(text, 2), Err(expected), "{text}");
    }
}

/// These texts must not use up the memory of the thread, or run forever.
#[test]
fn long_and_deep_texts_give_an_error() {
    use FormulaError::*;
    let deep = |open: &str, close: &str, n: usize| open.repeat(n) + "x" + &close.repeat(n);
    for (text, position) in [
        (deep("(", ")", 4000), 101),
        (deep("-", "", 9000), 101),
        (deep("2^", "", 4000), 201),
        (deep("abs(", ")", 1900), 401),
    ] {
        assert_eq!(parse(&text, 3), Err(TooDeep { position }));
    }
    assert!(parse(&deep("(", ")", 99), 3).is_ok());
    assert_eq!(parse(&deep("(", ")", 6000), 3), Err(TooLong));
    assert_eq!(parse(&" ".repeat(10_001), 3), Err(TooLong));
    assert_eq!(parse(&("x+".repeat(1500) + "x"), 3), Err(TooManySteps));
    let numbers: Vec<_> = (0..1500).map(|i| format!("({i}<x)")).collect();
    assert!(parse(&numbers.join("+"), 3).is_err());
    let numbers: Vec<_> = (0..1100).map(|i| i.to_string()).collect();
    assert_eq!(
        parse(&format!("min({},x)", numbers.join("*x,")), 3),
        Err(TooManySteps)
    );
}

/// Makes a text with random operations.
fn random_text(random: &mut Uniform, levels: u32) -> String {
    let mut choice = |count: usize| (random.unit() * count as f64) as usize;
    if levels == 0 || choice(8) == 0 {
        return match choice(5) {
            0 => format!("{}", choice(40) as f64 / 8.0),
            1 => "0.3".into(),
            axis => ["x", "y", "z"][axis - 2].into(),
        };
    }
    let kind = choice(16);
    let mut part = || random_text(random, levels - 1);
    match kind {
        0..=2 => format!("({} + {})", part(), part()),
        3 | 4 => format!("({} - {})", part(), part()),
        5..=7 => format!("({} * {})", part(), part()),
        8 => format!("({})^2", part()),
        9 => format!("({})^3", part()),
        10 => format!("sin({})", part()),
        11 => format!("cos(3*{})", part()),
        12 => format!("abs({})", part()),
        13 => format!("min({}, {})", part(), part()),
        14 => format!("max({}, {})", part(), part()),
        _ => match part().len() % 3 {
            0 => format!("sqrt({}^2 + 0.1)", part()),
            1 => format!("sqrt(abs({}))", part()),
            _ => format!("({} / ({}^2 + 0.5))", part(), part()),
        },
    }
}

fn random_cell(random: &mut Uniform) -> Cell<3> {
    let size = 4.0 * 0.25f64.powi((random.unit() * 8.0) as i32);
    let mut cell = [[0.0; 3]; 2];
    for axis in 0..3 {
        // Many cells have a corner at a round number.
        let place = random.range(-2.0, 2.0);
        let low = if random.unit() < 0.5 {
            place.round()
        } else {
            place
        };
        cell[0][axis] = low;
        cell[1][axis] = low + size * [1.0, 0.5, 0.0][(random.unit() * 2.2) as usize];
    }
    cell
}

/// Corners, points on the sides and points inside.
fn points_of(cell: &Cell<3>, random: &mut Uniform) -> [f64; 3] {
    std::array::from_fn(|axis| match (random.unit() * 6.0) as usize {
        0 => cell[0][axis],
        1 => cell[1][axis],
        _ => super::cells::place(cell[0][axis], cell[1][axis], random),
    })
}

#[test]
fn values_and_slopes_are_never_outside_of_their_bounds() {
    let mut random = Uniform::new(1, 0);
    let mut judge = Judge::<3>::default();
    let (mut proofs, mut tight, mut cells) = (0, 0, 0);
    for _ in 0..3000 {
        let text = random_text(&mut random, 4);
        let steps = parse(&text, 3).unwrap();
        for _ in 0..10 {
            let cell = random_cell(&mut random);
            let Ok(bounds) = judge.run(&steps, &cell) else {
                continue;
            };
            let plain = Pass::<3>::default().run(&steps, &cell).ok().unwrap();
            cells += 1;
            proofs += usize::from(bounds.value.low >= 0.0 || bounds.value.high < 0.0);
            let points: Vec<_> = (0..60).map(|_| points_of(&cell, &mut random)).collect();
            let values: Vec<_> = points.iter().map(|p| steps.value(*p)).collect();
            for (p, value) in points.iter().zip(&values) {
                assert!(
                    bounds.value.holds(*value) && plain.value.holds(*value),
                    "{text} at {p:?} in {cell:?}: {value} is not in {bounds:?}"
                );
                for (slope, bound) in steps.slopes(*p).iter().zip(bounds.slopes) {
                    // The slopes at a point follow the steps backward, so they
                    // are rounded in another way.
                    let margin = 1e-11 * (1.0 + bound.most());
                    assert!(
                        slope.is_nan()
                            || (bound.low - margin <= *slope && *slope <= bound.high + margin),
                        "{text} at {p:?} in {cell:?}: slope {slope} is not in {bound:?}"
                    );
                }
            }
            let low = values.iter().fold(f64::INFINITY, |a, b| a.min(*b));
            let high = values.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b));
            let width = bounds.value.high - bounds.value.low;
            tight += usize::from(width <= 3.0 * (high - low) + 1e-12);
        }
    }
    // Very wide bounds would pass too, but they would be useless.
    assert!(cells > 25_000, "{cells}");
    assert!(proofs > cells / 2, "{proofs} of {cells}");
    assert!(tight > cells / 2, "{tight} of {cells}");
}

/// The slopes are compared with small differences of the value.
#[test]
fn slopes_are_right() {
    let mut random = Uniform::new(2, 0);
    let mut good = 0;
    for _ in 0..3000 {
        let steps = parse(&random_text(&mut random, 4), 3).unwrap();
        let p = [0; 3].map(|_| random.range(-2.0, 2.0));
        for (axis, slope) in steps.slopes(p).into_iter().enumerate() {
            let at = |step: f64| {
                let mut p = p;
                p[axis] += step;
                steps.value(p)
            };
            let expected = (at(1e-5) - at(-1e-5)) / 2e-5;
            good += usize::from((slope - expected).abs() <= 1e-4 * (1.0 + slope.abs()));
        }
    }
    // Some points are next to an edge, or have huge slopes.
    assert!(good > 8800, "{good} of 9000");
}

/// A cell can use a short form of the formula. It must have exactly the same
/// values there. Without that, a surface between two cells could be lost.
#[test]
fn short_forms_give_the_same_values() {
    let mut random = Uniform::new(3, 0);
    let mut judge = Judge::<3>::default();
    let mut shorter = 0;
    for _ in 0..3000 {
        let text = random_text(&mut random, 5);
        let mut forms = Forms::new(parse(&text, 3).unwrap());
        for _ in 0..5 {
            let cell = random_cell(&mut random);
            if judge.pass.run(&forms.all[0], &cell).is_err() {
                continue;
            }
            let form = forms.shorten(0, &judge.pass) as usize;
            shorter += usize::from(form > 0);
            for _ in 0..20 {
                let p = points_of(&cell, &mut random);
                let values = [0, form].map(|form| forms.all[form].value(p));
                assert!(values[0] == values[1], "{text} at {p:?}: {values:?}");
            }
        }
    }
    assert!(shorter > 2000, "{shorter}");
}

const GYROID: &str = "max(x^2+y^2+z^2-1, abs(sin(6.6*x)*cos(6.6*y)+sin(6.6*y)*cos(6.6*z)\
                      +sin(6.6*z)*cos(6.6*x))-0.1)";

const FORMULAS: [&str; 9] = [
    GYROID,
    "x^2 + y^2 + z^2 - 1",
    "max(abs(x), abs(y), abs(z)) - 1",
    "max(sqrt(x^2 + y^2) + z - 1, -z)",
    "(sqrt(x^2 + y^2) - 1)^2 + z^2 - 0.25",
    "abs(x) + abs(y) + abs(z) - 1",
    "sqrt(max(abs(x)-0.7, 0)^2 + max(abs(y)-0.7, 0)^2 + max(abs(z)-0.7, 0)^2) - 0.3",
    "1.5 - 1/((x-0.7)^2 + y^2 + z^2) - 1/((x+0.7)^2 + y^2 + z^2)",
    "x*y*z - 0.1*sin(5*x)",
];

fn search(text: &str) -> (Cell<3>, Forms, Judge<3>, Steps) {
    let steps = parse(text, 3).unwrap();
    let whole = [[-1.3, -1.4, -1.5], [1.4, 1.3, 1.6]];
    let forms = Forms::new(steps.clone());
    (whole, forms, Judge::default(), steps)
}

#[test]
fn covers_hold_all_the_points_inside() {
    let effort = Effort {
        tested: 0.3,
        cells: 5000,
        work: usize::MAX,
    };
    let mut random = Uniform::new(4, 0);
    for text in FORMULAS {
        let (whole, mut forms, mut judge, steps) = search(text);
        let cover = Cover::new(&whole, &mut forms, &mut judge, effort)
            .unwrap()
            .unwrap();
        let cells: Vec<_> = cover.cells().collect();
        let mut inside = 0;
        for _ in 0..1000 {
            let p: [f64; 3] = std::array::from_fn(|i| random.range(whole[0][i], whole[1][i]));
            let is_in = |(cell, _): &&(Cell<3>, bool)| {
                (0..3).all(|i| cell[0][i] < p[i] && p[i] < cell[1][i])
            };
            let own: Vec<_> = cells.iter().filter(is_in).collect();
            assert!(own.len() < 2, "{text}: cells must not overlap");
            let is_inside = steps.value(p) < 0.0;
            inside += usize::from(is_inside);
            if is_inside {
                assert_eq!(own.len(), 1, "{text}: {p:?} is in no cell");
            } else {
                assert!(own.iter().all(|(_, is_proven)| !is_proven), "{text}: {p:?}");
            }
        }
        // The bounds of the volume agree with these points.
        let box_size: f64 = (0..3).map(|i| whole[1][i] - whole[0][i]).product();
        let volume = box_size * inside as f64 / 1000.0;
        let [low, high] = cover.size_bounds;
        assert!(
            low * 0.8 - 0.3 < volume && volume < high * 1.2 + 0.3,
            "{text}"
        );
        assert!(low < cover.size && cover.size <= high);
    }
}

/// The chance to keep a point is a ratio, and it must never be above 1. Else
/// steep parts of the surface would get too few points.
#[test]
fn no_surface_is_steeper_than_its_bound() {
    let mut random = Uniform::new(5, 0);
    for text in FORMULAS {
        let (whole, mut forms, mut judge, _) = search(text);
        let surface = Surface::new(&whole, 0.0, &mut forms, &mut judge);
        assert!(!surface.patches.is_empty());
        let mut largest = 0.0f64;
        for i in 0..200_000 {
            let patch = &surface.patches[i % surface.patches.len()];
            if let Some(chance) = patch.chance(&forms.all, &mut random) {
                largest = largest.max(chance);
            }
        }
        assert!(largest <= 1.0 && largest > 0.9, "{text}: {largest}");
    }
}

#[test]
fn each_point_uses_one_number_of_the_stream() {
    let shape = Formula::new(FORMULAS[8], [-1.0; 3], [1.0; 3]).unwrap();
    let mut random = Uniform::new(1, 5);
    let mut straight = Uniform::new(1, 5);
    for _ in 0..100 {
        shape.interior_point(&mut random);
        shape.surface_point(&mut random);
        straight.unit();
        straight.unit();
    }
    assert_eq!(random.unit(), straight.unit());
}

/// The table must give the same part as a search in all the limits.
#[test]
fn a_part_is_picked_by_its_size() {
    let mut random = Uniform::new(6, 0);
    let mut same = Uniform::new(6, 0);
    for count in [1, 2, 3, 100, 1000] {
        let sizes: Vec<f64> = (0..count).map(|i| f64::from(i * i % 7) + 0.01).collect();
        let picker = Picker::new(sizes.clone());
        let mut limits = sizes;
        crate::flat::to_limits(&mut limits);
        for _ in 0..10_000 {
            assert_eq!(
                picker.pick(&mut random),
                crate::flat::pick(&limits, &mut same)
            );
        }
    }
}
