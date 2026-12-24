//! The shapes that the viewer can show.

use std::f64::consts::{PI, TAU};

use clap::ValueEnum;
use glam::DVec3;

/// The shapes that the GPU can make. They have the sizes of the web page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ValueEnum)]
pub enum ShapeName {
    Disk,
    Rectangle,
    Triangle,
    Sphere,
    Cuboid,
    Cylinder,
}

/// Runs the code with the real shape, and with the buffers of a
/// [`Cloud`](crate::render::Cloud) for its dimension. Each shape has its own
/// type, so a normal function cannot return one of them.
macro_rules! with_shape {
    ($name:expr, $cloud:expr, |$shape:ident, $points:ident| $code:expr) => {{
        use ubiquitous_umbrella::*;
        use $crate::shape::ShapeName;
        const GOOD: &str = "the sizes are right";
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
            ShapeName::Triangle => {
                run!(
                    Triangle::new([[-2.0, -1.0], [2.0, -1.0], [-1.5, 1.0]]),
                    flat
                )
            }
            ShapeName::Sphere => run!(Sphere::new(1.0, [0.0; 3]), solid),
            ShapeName::Cuboid => run!(Cuboid::new([4.0, 2.0, 0.6], [0.0; 3]), solid),
            ShapeName::Cylinder => run!(Cylinder::new(1.0, 3.0, [0.0; 3]), solid),
        }
    }};
}
pub(crate) use with_shape;

impl ShapeName {
    pub const ALL: [Self; 6] = [
        Self::Disk,
        Self::Rectangle,
        Self::Triangle,
        Self::Sphere,
        Self::Cuboid,
        Self::Cylinder,
    ];

    pub fn text(self) -> &'static str {
        match self {
            Self::Disk => "disk",
            Self::Rectangle => "rectangle",
            Self::Triangle => "triangle",
            Self::Sphere => "sphere",
            Self::Cuboid => "cuboid",
            Self::Cylinder => "cylinder",
        }
    }

    pub fn is_flat(self) -> bool {
        matches!(self, Self::Disk | Self::Rectangle | Self::Triangle)
    }

    /// Half the size of the box around the shape. Its middle is at 0.
    pub fn half_size(self) -> DVec3 {
        match self {
            Self::Disk => DVec3::new(1.0, 1.0, 0.0),
            Self::Rectangle => DVec3::new(2.0, 0.5, 0.0),
            Self::Triangle => DVec3::new(2.0, 1.0, 0.0),
            Self::Sphere => DVec3::ONE,
            Self::Cuboid => DVec3::new(2.0, 1.0, 0.3),
            Self::Cylinder => DVec3::new(1.0, 1.0, 1.5),
        }
    }

    /// Points around the shape, to choose how far the eye must be.
    pub fn outline(self) -> Vec<DVec3> {
        let ring = |radius: f64, height: f64| {
            (0..32).map(move |i| {
                let (sin, cos) = (f64::from(i) * TAU / 32.0).sin_cos();
                DVec3::new(radius * cos, radius * sin, height)
            })
        };
        match self {
            Self::Sphere => (-8..=8)
                .map(|i| f64::from(i) * PI / 16.0)
                .flat_map(|up| ring(up.cos(), up.sin()))
                .collect(),
            Self::Cylinder => [-1.5, 1.5].into_iter().flat_map(|z| ring(1.0, z)).collect(),
            _ => {
                let half = self.half_size();
                let side = |i: u32, bit: u32| if i & bit == 0 { -1.0 } else { 1.0 };
                (0..8)
                    .map(|i| DVec3::new(side(i, 1), side(i, 2), side(i, 4)) * half)
                    .collect()
            }
        }
    }
}
