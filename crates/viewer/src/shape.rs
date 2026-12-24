//! The shapes that the viewer can show.

use std::f64::consts::{PI, TAU};

use clap::ValueEnum;
use glam::DVec3;

/// The shapes that the GPU can make, with the sizes of the web page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ValueEnum)]
pub enum ShapeName {
    Disk,
    Rectangle,
    Triangle,
    Polygon,
    Sphere,
    Cuboid,
    Cylinder,
    Cone,
    Capsule,
    Ellipsoid,
    Torus,
    Tetrahedron,
    /// A flat triangle in 3D space
    #[value(name = "triangle3d")]
    Triangle3D,
}

// The middle of the box around each shape is at 0, because the camera turns
// around 0. So the lists of vertices are moved from their place in the lessons.
pub const TRIANGLE: [[f64; 2]; 3] = [[-2.0, -1.0], [2.0, -1.0], [-1.5, 1.0]];
pub const POLYGON: [[f64; 2]; 5] = [
    [-3.0, -1.5],
    [3.0, -1.5],
    [3.0, 1.5],
    [0.0, -0.9],
    [-3.0, 1.5],
];
pub const TETRAHEDRON: [[f64; 3]; 4] = [
    [-2.0, -1.5, -0.5],
    [2.0, -1.5, -0.5],
    [-2.0, 1.5, -0.5],
    [-2.0, -1.5, 0.5],
];
pub const TRIANGLE_3D: [[f64; 3]; 3] = [[-2.0, -1.5, -1.0], [2.0, -1.5, 0.0], [-1.0, 1.5, 1.0]];

/// Runs the code with the real shape, and with the buffers of a
/// [`Cloud`](crate::render::Cloud) for its dimension. Each shape has its own
/// type, so a normal function cannot return one of them.
macro_rules! with_shape {
    ($name:expr, $cloud:expr, |$shape:ident, $points:ident| $code:expr) => {{
        use ubiquitous_umbrella::*;
        use $crate::shape::{self, ShapeName};
        const GOOD: &str = "the sizes are right";
        const CENTER: [f64; 3] = [0.0; 3];
        macro_rules! run {
            ($made:expr, $list:ident) => {{
                let $shape = &$made.expect(GOOD);
                let $points = &mut $cloud.$list;
                $code
            }};
        }
        match $name {
            ShapeName::Disk => run!(Disk::new(1.0, [0.0; 2]), flat),
            ShapeName::Rectangle => run!(Rectangle::new([4.0, 1.0], [0.0; 2]), flat),
            ShapeName::Triangle => run!(Triangle::new(shape::TRIANGLE), flat),
            ShapeName::Polygon => run!(Polygon::new(&shape::POLYGON), flat),
            ShapeName::Sphere => run!(Sphere::new(1.0, CENTER), solid),
            ShapeName::Cuboid => run!(Cuboid::new([4.0, 2.0, 0.6], CENTER), solid),
            ShapeName::Cylinder => run!(Cylinder::new(1.0, 3.0, CENTER), solid),
            ShapeName::Cone => run!(Cone::new(1.0, 2.0, CENTER), solid),
            ShapeName::Capsule => run!(Capsule::new(1.0, 3.0, CENTER), solid),
            ShapeName::Ellipsoid => run!(Ellipsoid::new([4.0, 1.0, 1.0], CENTER), solid),
            ShapeName::Torus => run!(Torus::new(1.5, 1.0, CENTER), solid),
            ShapeName::Tetrahedron => run!(Tetrahedron::new(shape::TETRAHEDRON), solid),
            ShapeName::Triangle3D => run!(Triangle3D::new(shape::TRIANGLE_3D), solid),
        }
    }};
}
pub(crate) use with_shape;

impl ShapeName {
    /// In the order of the key S.
    pub fn all() -> &'static [Self] {
        Self::value_variants()
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Disk => "disk",
            Self::Rectangle => "rectangle",
            Self::Triangle => "triangle",
            Self::Polygon => "polygon",
            Self::Sphere => "sphere",
            Self::Cuboid => "cuboid",
            Self::Cylinder => "cylinder",
            Self::Cone => "cone",
            Self::Capsule => "capsule",
            Self::Ellipsoid => "ellipsoid",
            Self::Torus => "torus",
            Self::Tetrahedron => "tetrahedron",
            Self::Triangle3D => "triangle in 3D",
        }
    }

    /// Tells if the points have only x and y.
    pub fn is_2d(self) -> bool {
        matches!(
            self,
            Self::Disk | Self::Rectangle | Self::Triangle | Self::Polygon
        )
    }

    /// Tells if the shape has no volume. Its boundary is then an outline.
    pub fn is_flat(self) -> bool {
        self.is_2d() || self == Self::Triangle3D
    }

    /// Degrees around the z axis, then degrees above the ground. The same as
    /// on the web page.
    pub fn view(self) -> (f64, f64) {
        match self {
            // A shape in 2D is on the ground, so look from above.
            Self::Disk | Self::Rectangle | Self::Triangle | Self::Polygon => (-90.0, 90.0),
            Self::Sphere => (-60.0, 25.0),
            Self::Cuboid => (-58.0, 32.0),
            Self::Cylinder => (-60.0, 28.0),
            Self::Cone | Self::Capsule => (-60.0, 14.0),
            Self::Ellipsoid => (-70.0, 18.0),
            Self::Torus => (-60.0, 50.0),
            Self::Tetrahedron => (35.0, 35.0),
            Self::Triangle3D => (-75.0, 50.0),
        }
    }

    /// Half the size of the box around the shape. Its middle is at 0.
    pub fn half_size(self) -> DVec3 {
        let largest = |max: DVec3, p: DVec3| max.max(p.abs());
        self.outline().into_iter().fold(DVec3::ZERO, largest)
    }

    /// Points around the shape, to choose how far the eye must be.
    pub fn outline(self) -> Vec<DVec3> {
        let ring = |radius: f64, height: f64| {
            (0..32).map(move |i| {
                let (sin, cos) = (f64::from(i) * TAU / 32.0).sin_cos();
                DVec3::new(radius * cos, radius * sin, height)
            })
        };
        let ball = || {
            (-8..=8)
                .map(|i| f64::from(i) * PI / 16.0)
                .flat_map(move |up| ring(up.cos(), up.sin()))
        };
        let cuboid = |half: DVec3| {
            let side = |i: u32, bit: u32| if i & bit == 0 { -1.0 } else { 1.0 };
            let corner = |i| DVec3::new(side(i, 1), side(i, 2), side(i, 4)) * half;
            (0..8).map(corner).collect()
        };
        let on_ground =
            |list: &[[f64; 2]]| list.iter().map(|[x, y]| DVec3::new(*x, *y, 0.0)).collect();
        let points = |list: &[[f64; 3]]| list.iter().map(|p| DVec3::from(*p)).collect();
        match self {
            Self::Disk => ring(1.0, 0.0).collect(),
            Self::Rectangle => cuboid(DVec3::new(2.0, 0.5, 0.0)),
            Self::Triangle => on_ground(&TRIANGLE),
            Self::Polygon => on_ground(&POLYGON),
            Self::Sphere => ball().collect(),
            Self::Cuboid => cuboid(DVec3::new(2.0, 1.0, 0.3)),
            Self::Cylinder => [-1.5, 1.5].into_iter().flat_map(|z| ring(1.0, z)).collect(),
            Self::Cone => ring(1.0, -1.0).chain([DVec3::Z]).collect(),
            Self::Capsule => [-1.5, 1.5]
                .into_iter()
                .flat_map(|z| ball().map(move |p| p + z * DVec3::Z))
                .collect(),
            Self::Ellipsoid => ball().map(|p| p * DVec3::new(4.0, 1.0, 1.0)).collect(),
            Self::Torus => (0..16)
                .map(|i| (f64::from(i) * TAU / 16.0).sin_cos())
                .flat_map(|(up, out)| ring(1.5 + out, up))
                .collect(),
            Self::Tetrahedron => points(&TETRAHEDRON),
            Self::Triangle3D => points(&TRIANGLE_3D),
        }
    }
}
