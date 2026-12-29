//! The exact areas and volumes here are worked out by hand. They never come
//! from the code under test.

use std::f64::consts::{FRAC_PI_4, PI, TAU};

use ubiquitous_umbrella::{
    Combined, Cuboid, Cylinder, Disk, Ellipsoid, Mesh, Polygon, Region, Shape, Sphere, Uniform,
};

use crate::checks::{interiors, is_uniform, turn, N};

type Box3 = ([f64; 3], [f64; 3]);

fn cuboid((low, high): Box3) -> Cuboid {
    Cuboid::new(
        [0, 1, 2].map(|i| high[i] - low[i]),
        [0, 1, 2].map(|i| (low[i] + high[i]) / 2.0),
    )
    .unwrap()
}

/// Puts boxes that do not overlap, or flat rectangles, one after the other.
/// Each one is as long as its share of the total size.
fn unroll(p: &[f64; 3], boxes: &[Box3]) -> [f64; 3] {
    let mut before = 0.0;
    let mut places = Vec::new();
    for (low, high) in boxes {
        let axes: Vec<_> = (0..3).filter(|i| low[*i] < high[*i]).collect();
        let size: f64 = axes.iter().map(|i| high[*i] - low[*i]).product();
        if (0..3).all(|i| low[i] - 1e-12 <= p[i] && p[i] <= high[i] + 1e-12) {
            let place: Vec<_> = axes
                .iter()
                .map(|i| (p[*i] - low[*i]) / (high[*i] - low[*i]))
                .collect();
            let last = place.get(2).copied();
            places.push([before + size * place[0], place[1], last.unwrap_or(0.0)]);
        }
        before += size;
    }
    let [place, y, z] = *places
        .first()
        .unwrap_or_else(|| panic!("{p:?} is at a wrong place"));
    [place / before, y, z]
}

/// The 6 faces of a box.
fn faces((low, high): Box3) -> Vec<Box3> {
    (0..3)
        .flat_map(|axis| {
            let (mut top_of_low, mut bottom_of_high) = (high, low);
            top_of_low[axis] = low[axis];
            bottom_of_high[axis] = high[axis];
            [(low, top_of_low), (bottom_of_high, high)]
        })
        .collect()
}

fn check_boxes(shape: &impl Region<3>, boxes: &[Box3], rectangles: &[Box3]) {
    for inside in interiors(shape, N) {
        let units: Vec<_> = inside.iter().map(|p| unroll(p, boxes)).collect();
        assert!(is_uniform(&units), "{shape:?}: interior");
    }
    let surface = shape.sample_surface(N, 1);
    let units: Vec<_> = surface
        .iter()
        .map(|p| unroll(p, rectangles))
        .map(|[x, y, _]| [x, y])
        .collect();
    assert!(is_uniform(&units), "{shape:?}: surface");
}

#[test]
fn two_cubes_that_share_a_face_are_one_block() {
    let first = ([0.0; 3], [1.0; 3]);
    let second = ([1.0, 0.0, 0.0], [2.0, 1.0, 1.0]);
    let block = ([0.0; 3], [2.0, 1.0, 1.0]);
    let shape = Combined::union(cuboid(first), cuboid(second)).unwrap();
    check_boxes(&shape, &[block], &faces(block));
}

/// Two boxes that overlap, with 4 common sides. There, both give points.
#[test]
fn common_sides_get_their_points_once() {
    let first = ([0.0; 3], [2.0, 1.0, 1.0]);
    let second = ([1.0, 0.0, 0.0], [4.0, 1.0, 1.0]);
    let block = ([0.0; 3], [4.0, 1.0, 1.0]);
    let shape = Combined::union(cuboid(first), cuboid(second)).unwrap();
    check_boxes(&shape, &[block], &faces(block));
    // What is left of a side after a difference.
    let rest = ([0.0; 3], [1.0, 1.0, 1.0]);
    let shape = Combined::difference(cuboid(first), cuboid(second)).unwrap();
    check_boxes(&shape, &[rest], &faces(rest));
    let common = ([1.0, 0.0, 0.0], [2.0, 1.0, 1.0]);
    let shape = Combined::intersection(cuboid(first), cuboid(second)).unwrap();
    check_boxes(&shape, &[common], &faces(common));
}

const STEP_BOXES: [Box3; 2] = [([0.0; 3], [1.0; 3]), ([1.0, 0.5, 0.0], [2.0, 1.5, 1.0])];

/// The surface of the two boxes above, without their common wall.
fn step_surface() -> Vec<Box3> {
    let [first, second] = STEP_BOXES;
    let is_wall = |(low, high): &Box3| low[0] == 1.0 && high[0] == 1.0;
    let mut rectangles: Vec<_> = [faces(first), faces(second)].concat();
    rectangles.retain(|rectangle| !is_wall(rectangle));
    rectangles.push(([1.0, 0.0, 0.0], [1.0, 0.5, 1.0]));
    rectangles.push(([1.0, 1.0, 0.0], [1.0, 1.5, 1.0]));
    rectangles
}

#[test]
fn two_cubes_that_share_a_part_of_a_face_have_no_wall_there() {
    let [first, second] = STEP_BOXES;
    let shape = Combined::union(cuboid(first), cuboid(second)).unwrap();
    check_boxes(&shape, &STEP_BOXES, &step_surface());
}

/// The faces of a cuboid. Bit 0 of a number is x, bit 1 is y, bit 2 is z.
const SIDES: [[usize; 4]; 6] = [
    [0, 2, 3, 1],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 4, 6, 2],
    [1, 3, 7, 5],
];

fn corners((low, high): Box3) -> Vec<[f64; 3]> {
    (0..8)
        .map(|i| [0, 1, 2].map(|k| if i >> k & 1 == 0 { low[k] } else { high[k] }))
        .collect()
}

/// The surface of this mesh has the wall between the two boxes. But the wall
/// has the inside on both sides, so a combination does not keep it.
#[test]
fn a_wall_inside_a_mesh_is_not_a_surface() {
    let points = STEP_BOXES.map(corners).concat();
    let faces = [SIDES, SIDES.map(|side| side.map(|i| i + 8))].concat();
    let mesh = Mesh::new(&points, &faces).unwrap();
    let is_wall = |p: &[f64; 3]| p[0] == 1.0 && 0.5 < p[1] && p[1] < 1.0;
    assert!(mesh.sample_surface(1000, 1).iter().any(is_wall));
    let all = cuboid(([-1.0; 3], [3.0; 3]));
    let shape = Combined::intersection(mesh, all).unwrap();
    check_boxes(&shape, &STEP_BOXES, &step_surface());
}

#[test]
fn a_part_that_only_touches_removes_nothing() {
    let first = ([0.0; 3], [1.0; 3]);
    for second in [
        ([1.0, 0.0, 0.0], [2.0, 1.0, 1.0]),
        ([1.0, 0.5, 0.0], [2.0, 1.5, 1.0]),
        ([0.2, 0.2, -1.0], [0.4, 0.4, 0.0]),
        // Only an edge, and only a corner.
        ([1.0, 1.0, 0.0], [2.0, 2.0, 1.0]),
        ([1.0; 3], [2.0; 3]),
    ] {
        let shape = Combined::difference(cuboid(first), cuboid(second)).unwrap();
        check_boxes(&shape, &[first], &faces(first));
    }
}

/// Two balls on the x axis that cut each other.
struct Balls {
    radii: [f64; 2],
    centers: [f64; 2],
}

const BALLS: Balls = Balls {
    radii: [1.0, 0.7],
    centers: [0.3, 1.2],
};

impl Balls {
    fn shapes(&self) -> [Sphere; 2] {
        [0, 1].map(|i| Sphere::new(self.radii[i], [self.centers[i], 0.0, 0.0]).unwrap())
    }

    /// The balls cut each other in this plane across x.
    fn cut(&self) -> f64 {
        let [r, s] = self.radii;
        let distance = self.centers[1] - self.centers[0];
        self.centers[0] + (distance * distance + r * r - s * s) / (2.0 * distance)
    }

    /// The squared radius of a slice of ball i. It is negative outside.
    fn slice(&self, i: usize, x: f64) -> f64 {
        let from_center = x - self.centers[i];
        self.radii[i] * self.radii[i] - from_center * from_center
    }

    /// The volume of ball i on the left of x, divided by π. It is a cap.
    fn volume(&self, i: usize, x: f64) -> f64 {
        let r = self.radii[i];
        let height = (x - self.centers[i] + r).clamp(0.0, 2.0 * r);
        height * height * (r - height / 3.0)
    }

    /// The area of ball i on the left of x, divided by 2π. Archimedes.
    fn area(&self, i: usize, x: f64) -> f64 {
        let r = self.radii[i];
        r * (x - self.centers[i] + r).clamp(0.0, 2.0 * r)
    }

    fn is_on(&self, i: usize, p: &[f64; 3]) -> bool {
        (self.slice(i, p[0]) - p[1] * p[1] - p[2] * p[2]).abs() < 1e-12
    }
}

/// Checks a combination of the two balls. `outer` tells which ball limits the
/// shape on the left and on the right of the cut. On the left, `inner` is a
/// ball that is taken away.
fn check_balls(shape: &impl Shape<3>, outer: [Option<usize>; 2], inner: Option<usize>) {
    let balls = &BALLS;
    let cut = balls.cut();
    let part = |size: &dyn Fn(usize, f64) -> f64, i: Option<usize>, from: f64, to: f64| {
        i.map_or(0.0, |i| size(i, to) - size(i, from))
    };
    let volume = |i, from, to| part(&|i, x| balls.volume(i, x), i, from, to);
    let area = |i, from, to| part(&|i, x| balls.area(i, x), i, from, to);

    let left = volume(outer[0], -9.0, cut) - volume(inner, -9.0, cut);
    let total = left + volume(outer[1], cut, 9.0);
    let units: Vec<_> = shape
        .sample_interior(N, 1)
        .iter()
        .map(|&[x, y, z]| {
            let (before, ball, hole) = if x < cut {
                let before = volume(outer[0], -9.0, x) - volume(inner, -9.0, x);
                let hole = inner.map_or(0.0, |i| balls.slice(i, x).max(0.0));
                (before, outer[0], hole)
            } else {
                (left + volume(outer[1], cut, x), outer[1], 0.0)
            };
            let limit = balls.slice(ball.expect("the point is inside"), x);
            let across = (y * y + z * z - hole) / (limit - hole);
            assert!((-1e-9..1.0 + 1e-9).contains(&across));
            [before / total, across, turn(y, z)]
        })
        .collect();
    assert!(is_uniform(&units), "interior");

    let left = area(outer[0], -9.0, cut);
    let hole = area(inner, -9.0, cut);
    let total = left + hole + area(outer[1], cut, 9.0);
    let units: Vec<_> = shape
        .sample_surface(N, 1)
        .iter()
        .map(|p| {
            let x = p[0];
            let is_on = |i: Option<usize>| i.is_some_and(|i| balls.is_on(i, p));
            let before = if x < cut && is_on(outer[0]) {
                area(outer[0], -9.0, x)
            } else if x < cut && is_on(inner) {
                left + area(inner, -9.0, x)
            } else {
                assert!(x >= cut && is_on(outer[1]), "{p:?} is not on the surface");
                left + hole + area(outer[1], cut, x)
            };
            [before / total, turn(p[1], p[2])]
        })
        .collect();
    assert!(is_uniform(&units), "surface");
}

#[test]
fn two_overlapping_spheres() {
    let [a, b] = BALLS.shapes();
    for (first, second) in [(a, b), (b, a)] {
        let union = Combined::union(first, second).unwrap();
        check_balls(&union, [Some(0), Some(1)], None);
        let common = Combined::intersection(first, second).unwrap();
        check_balls(&common, [Some(1), Some(0)], None);
    }
    let rest = Combined::difference(a, b).unwrap();
    check_balls(&rest, [Some(0), None], Some(1));
}

#[test]
fn the_same_shape_twice_is_the_same_shape() {
    let [ball, _] = BALLS.shapes();
    let units = |points: Vec<[f64; 3]>| -> Vec<_> {
        let (r, center) = (BALLS.radii[0], BALLS.centers[0]);
        let unit = |[x, y, z]: [f64; 3]| {
            let from_center = ((x - center).powi(2) + y * y + z * z).sqrt();
            let level = ((x - center) / from_center + 1.0) / 2.0;
            [level, turn(y, z), (from_center / r).powi(3)]
        };
        points.into_iter().map(unit).collect()
    };
    let twice = Combined::union(ball, ball).unwrap();
    let common = Combined::intersection(ball, ball).unwrap();
    let many = Combined::union(
        twice.clone(),
        Combined::union(ball, common.clone()).unwrap(),
    );
    for shape in [twice, common, many.unwrap()] {
        assert!(is_uniform(&units(shape.sample_interior(N, 1))));
        let surface = units(shape.sample_surface(N, 1));
        assert!(surface.iter().all(|[_, _, r]| (r - 1.0).abs() < 1e-12));
        assert!(is_uniform(
            &surface.iter().map(|[a, b, _]| [*a, *b]).collect::<Vec<_>>()
        ));
    }
}

/// The radius of the hole in a square with sides from -1 to 1.
const HOLE: f64 = 0.5;
/// The area of a quarter of this square with its hole.
const QUARTER: f64 = 1.0 - PI * HOLE * HOLE / 4.0;

/// Goes around the square with the hole. Returns the share of the area before
/// the direction of the point, and the share of the area on the way out.
fn around_hole(x: f64, y: f64) -> [f64; 2] {
    // Turn the point to the right side, where the outline is at x = 1.
    let (quarter, x, y) = if x.abs() >= y.abs() {
        if x > 0.0 {
            (0.0, x, y)
        } else {
            (2.0, -x, -y)
        }
    } else if y > 0.0 {
        (1.0, y, -x)
    } else {
        (3.0, -y, x)
    };
    let slope = y / x;
    // The triangle up to this direction, minus its part of the disk.
    let area = (slope + 1.0) / 2.0 - HOLE * HOLE * (slope.atan() + FRAC_PI_4) / 2.0;
    let limit = 1.0 + slope * slope;
    let out = (x * x + y * y - HOLE * HOLE) / (limit - HOLE * HOLE);
    assert!((-1e-9..1.0 + 1e-9).contains(&out), "{x}, {y} is outside");
    [(quarter + area / QUARTER) / 4.0, out]
}

/// Puts the parts of a surface one after the other.
struct Strip {
    before: f64,
    place: Option<[f64; 2]>,
}

impl Strip {
    fn new() -> Self {
        Self {
            before: 0.0,
            place: None,
        }
    }

    /// Adds a part with this area. The point has a place if it is in it.
    fn add(&mut self, area: f64, place: Option<[f64; 2]>) {
        if let (Some([along, across]), None) = (place, self.place) {
            self.place = Some([self.before + area * along, across]);
        }
        self.before += area;
    }

    fn end(self, p: &impl std::fmt::Debug) -> [f64; 2] {
        let place = self.place;
        let [along, across] = place.unwrap_or_else(|| panic!("{p:?} is not on the surface"));
        [along / self.before, across]
    }
}

fn is_at(v: f64, limit: f64) -> bool {
    (v - limit).abs() < 1e-12
}

/// Goes around the outline of the square from -1 to 1.
fn around_square(x: f64, y: f64) -> Option<f64> {
    let sides = [
        (is_at(y, -1.0), x),
        (is_at(x, 1.0), y),
        (is_at(y, 1.0), -x),
        (is_at(x, -1.0), -y),
    ];
    let side = sides.iter().position(|(is_on, _)| *is_on)?;
    Some((side as f64 + (sides[side].1 + 1.0) / 2.0) / 4.0)
}

const LOW: f64 = -0.4;
const HIGH: f64 = 0.8;

/// A block with a hole. The points are turned back by `angle` first.
fn check_drilled(shape: &impl Region<3>, angle: f64) {
    let (sin, cos) = angle.sin_cos();
    let back = |[x, y, z]: [f64; 3]| [x * cos + y * sin, y * cos - x * sin, z];
    let units: Vec<_> = shape
        .sample_interior(N, 1)
        .into_iter()
        .map(back)
        .map(|[x, y, z]| {
            let [along, out] = around_hole(x, y);
            [along, out, (z - LOW) / (HIGH - LOW)]
        })
        .collect();
    assert!(is_uniform(&units), "{shape:?}: interior");
    let units: Vec<_> = shape
        .sample_surface(N, 1)
        .into_iter()
        .map(back)
        .map(|p| {
            let [x, y, z] = p;
            let level = (z - LOW) / (HIGH - LOW);
            let mut strip = Strip::new();
            for end in [LOW, HIGH] {
                strip.add(4.0 * QUARTER, is_at(z, end).then(|| around_hole(x, y)));
            }
            let on_side = around_square(x, y).map(|along| [along, level]);
            strip.add(8.0 * (HIGH - LOW), on_side);
            let on_hole = is_at(x.hypot(y), HOLE).then(|| [turn(x, y), level]);
            strip.add(TAU * HOLE * (HIGH - LOW), on_hole);
            strip.end(&p)
        })
        .collect();
    assert!(is_uniform(&units), "{shape:?}: surface");
}

const BLOCK: Box3 = ([-1.0, -1.0, LOW], [1.0, 1.0, HIGH]);

fn drill(low: f64, high: f64) -> Cylinder {
    Cylinder::new(HOLE, high - low, [0.0, 0.0, (low + high) / 2.0]).unwrap()
}

#[test]
fn a_block_with_a_hole() {
    // The ends of the second drill are exactly on the faces of the block.
    for drill in [drill(-2.0, 1.5), drill(LOW, HIGH)] {
        let shape = Combined::difference(cuboid(BLOCK), drill).unwrap();
        check_drilled(&shape, 0.0);
    }
}

#[test]
fn a_mesh_with_a_hole() {
    let turned = |angle: f64| -> Vec<_> {
        let (sin, cos) = angle.sin_cos();
        let turn = |[x, y, z]: [f64; 3]| [x * cos - y * sin, x * sin + y * cos, z];
        corners(BLOCK).into_iter().map(turn).collect()
    };
    for angle in [0.0, 0.3] {
        let mesh = Mesh::new(&turned(angle), &SIDES).unwrap();
        let hull = Mesh::convex_hull(&turned(angle)).unwrap();
        for block in [mesh, hull] {
            let shape = Combined::difference(block, drill(-2.0, HIGH)).unwrap();
            check_drilled(&shape, angle);
        }
    }
}

/// A block with a hole and a thinner pin in the hole, cut at a new bottom.
#[test]
fn a_nested_tree() {
    const PIN: f64 = 0.3;
    const CUT: f64 = 0.1;
    let pin = Cylinder::new(PIN, HIGH - LOW, [0.0, 0.0, (LOW + HIGH) / 2.0]).unwrap();
    let block = Combined::difference(cuboid(BLOCK), drill(-2.0, 1.5)).unwrap();
    let with_pin = Combined::union(block, pin).unwrap();
    let above = cuboid(([-1.5, -1.5, CUT], [1.5, 1.5, 2.0]));
    let shape = Combined::intersection(above, with_pin).unwrap();

    let height = HIGH - CUT;
    let end = 4.0 * QUARTER + PI * PIN * PIN;
    // Puts the pin after the block, seen from the top.
    let from_top = |x: f64, y: f64| {
        if x.hypot(y) <= PIN + 1e-9 {
            let share = (4.0 * QUARTER + PI * PIN * PIN * turn(x, y)) / end;
            [share, (x * x + y * y) / (PIN * PIN)]
        } else {
            let [along, out] = around_hole(x, y);
            [along * 4.0 * QUARTER / end, out]
        }
    };
    let units: Vec<_> = shape
        .sample_interior(N, 1)
        .iter()
        .map(|&[x, y, z]| {
            let [along, out] = from_top(x, y);
            [along, out, (z - CUT) / height]
        })
        .collect();
    assert!(is_uniform(&units));
    let units: Vec<_> = shape
        .sample_surface(N, 1)
        .iter()
        .map(|p| {
            let [x, y, z] = *p;
            let level = (z - CUT) / height;
            let mut strip = Strip::new();
            for level in [CUT, HIGH] {
                strip.add(end, is_at(z, level).then(|| from_top(x, y)));
            }
            strip.add(8.0 * height, around_square(x, y).map(|a| [a, level]));
            for r in [HOLE, PIN] {
                let on_side = is_at(x.hypot(y), r).then(|| [turn(x, y), level]);
                strip.add(TAU * r * height, on_side);
            }
            strip.end(p)
        })
        .collect();
    assert!(is_uniform(&units));
}

#[test]
fn a_polygon_without_a_disk() {
    let square = Polygon::new(&[[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]).unwrap();
    let shape = Combined::difference(square, Disk::new(HOLE, [0.0; 2]).unwrap()).unwrap();
    let units: Vec<_> = shape
        .sample_interior(N, 1)
        .iter()
        .map(|[x, y]| around_hole(*x, *y))
        .collect();
    assert!(is_uniform(&units));
    let units: Vec<_> = shape
        .sample_surface(N, 1)
        .iter()
        .map(|p| {
            let [x, y] = *p;
            let mut strip = Strip::new();
            strip.add(8.0, around_square(x, y).map(|along| [along, 0.0]));
            let on_hole = is_at(x.hypot(y), HOLE).then(|| [turn(x, y), 0.0]);
            strip.add(TAU * HOLE, on_hole);
            [strip.end(p)[0]]
        })
        .collect();
    assert!(is_uniform(&units));
}

/// A figure like an 8: two disks with a radius of 1, at -0.6 and 0.6.
#[test]
fn two_overlapping_disks() {
    const AWAY: f64 = 0.6;
    let [a, b] = [-AWAY, AWAY].map(|x| Disk::new(1.0, [x, 0.0]).unwrap());
    let shape = Combined::union(a, b).unwrap();
    // The area of a disk on the left of x, from the center.
    let area = |x: f64| x.asin() + x * (1.0 - x * x).max(0.0).sqrt() + PI / 2.0;
    let half = area(AWAY);
    let units: Vec<_> = shape
        .sample_interior(N, 1)
        .iter()
        .map(|[x, y]| {
            // Both halves are the same, seen from the outside.
            let from_center = (AWAY - x.abs()).clamp(-1.0, 1.0);
            let height = (1.0 - from_center * from_center).sqrt();
            let share = area(from_center) / half;
            let along = if *x < 0.0 { share } else { 2.0 - share };
            [along / 2.0, (y / height + 1.0) / 2.0]
        })
        .collect();
    assert!(is_uniform(&units));
    // Each arc starts and ends where the two circles cross.
    let half_arc = PI - AWAY.acos();
    let units: Vec<_> = shape
        .sample_surface(N, 1)
        .iter()
        .map(|[x, y]| {
            let out = x.abs() - AWAY;
            assert!(is_at(out.hypot(*y), 1.0));
            let share = (y.atan2(out) / half_arc + 1.0) / 2.0;
            [if *x < 0.0 { share } else { 1.0 + share } / 2.0]
        })
        .collect();
    assert!(is_uniform(&units));
}

/// Many points of an ellipsoid need a second try. In a combination, all their
/// numbers must still be new.
#[test]
fn an_ellipsoid_in_a_combination() {
    // Two equal radii, so that the slices along x are circles.
    let (long, thin) = (2.0f64, 0.5f64);
    let radii = [long, thin, thin];
    let [a, b] = [-3.0, 3.0].map(|x| Ellipsoid::new(radii, [x, 0.0, 0.0]).unwrap());
    let shape = Combined::union(a, b).unwrap();
    let mut points = shape.sample_surface(N, 1);
    // The area up to x: the integral of 2π thin √(1 - (e x / long)²).
    let e = (1.0 - thin * thin / (long * long)).sqrt() / long;
    let area = |x: f64| x * (1.0 - e * x * e * x).sqrt() + (e * x).asin() / e;
    let units: Vec<_> = points
        .iter()
        .map(|[x, y, z]| {
            let from_center = x.abs() - 3.0;
            let share = (area(from_center) / area(long) + 1.0) / 2.0;
            let side = if *x < 0.0 { 0.0 } else { 1.0 };
            [(side + share) / 2.0, turn(*y, *z)]
        })
        .collect();
    assert!(is_uniform(&units));
    points.sort_by(|p, q| p[0].total_cmp(&q[0]));
    assert!(points.windows(2).all(|pair| pair[0] != pair[1]));
}

/// Gives a few points from another shape.
struct Mixed(Combined<3>, Sphere);

impl Shape<3> for Mixed {
    fn interior_point(&self, random: &mut Uniform) -> [f64; 3] {
        if random.unit() < 0.95 {
            self.0.interior_point(random)
        } else {
            self.1.interior_point(random)
        }
    }

    fn surface_point(&self, random: &mut Uniform) -> [f64; 3] {
        self.0.surface_point(random)
    }
}

#[test]
#[should_panic(expected = "interior")]
fn checks_reject_a_few_points_too_many_in_one_ball() {
    let [a, b] = BALLS.shapes();
    let union = Combined::union(a, b).unwrap();
    check_balls(&Mixed(union, b), [Some(0), Some(1)], None);
}
