//! What the shader must know about each shape.

use bytemuck::{Pod, Zeroable};
use ubiquitous_umbrella::{
    Capsule, Cone, Cuboid, Cylinder, Disk, Ellipsoid, Polygon, Rectangle, Shape, Sphere,
    Tetrahedron, Torus, Triangle, Triangle3D,
};

use crate::{params::whole, Error};

/// A shape that the GPU knows. The GPU version of each shape is written by
/// hand, so other crates cannot add one.
pub trait GpuShape<const D: usize>: Shape<D> + Describe {}

impl GpuShape<2> for Disk {}
impl GpuShape<2> for Rectangle {}
impl GpuShape<2> for Triangle {}
impl GpuShape<3> for Sphere {}
impl GpuShape<3> for Cuboid {}
impl GpuShape<3> for Cylinder {}
impl GpuShape<3> for Triangle3D {}
impl GpuShape<3> for Tetrahedron {}
impl GpuShape<3> for Cone {}
impl GpuShape<3> for Capsule {}
impl GpuShape<3> for Torus {}
impl GpuShape<2> for Polygon {}
impl GpuShape<3> for Ellipsoid {}

/// One function of the shader that makes points.
pub struct Kernel {
    pub name: &'static str,
    pub dim: u32,
    /// Random numbers per point. It must be the same as on the CPU.
    pub draws: u32,
    /// Code that only this kernel needs.
    extra: &'static str,
}

impl Kernel {
    /// The WGSL code that makes the points.
    pub fn source(&self) -> String {
        let Self {
            name,
            dim,
            draws,
            extra,
        } = self;
        let block = ubiquitous_umbrella::BLOCK;
        let body = include_str!("points.wgsl");
        format!(
            "const DIM = {dim}u;
            const DRAWS = {draws}u;
            const BLOCK = {block}u;
            fn point(i: u32) -> vec3f {{ return {name}(i * DRAWS); }}
            {body}
            {extra}"
        )
    }
}

const NOTHING_TO_PREPARE: &str = "fn prepare(stream: vec2u, first: u32) {}";

const fn kernel(name: &'static str, dim: u32, draws: u32) -> Kernel {
    Kernel {
        name,
        dim,
        draws,
        extra: NOTHING_TO_PREPARE,
    }
}

const fn polygon(name: &'static str, draws: u32) -> Kernel {
    Kernel {
        extra: include_str!("polygon.wgsl"),
        ..kernel(name, 2, draws)
    }
}

/// Each shape has two kernels in a row: interior, then surface.
pub const KERNELS: [Kernel; 26] = [
    kernel("disk_interior", 2, 2),
    kernel("disk_surface", 2, 1),
    kernel("rectangle_interior", 2, 2),
    kernel("rectangle_surface", 2, 3),
    kernel("triangle_interior", 2, 2),
    kernel("triangle_surface", 2, 2),
    kernel("sphere_interior", 3, 3),
    kernel("sphere_surface", 3, 2),
    kernel("cuboid_interior", 3, 3),
    kernel("cuboid_surface", 3, 4),
    kernel("cylinder_interior", 3, 3),
    kernel("cylinder_surface", 3, 4),
    kernel("triangle_interior", 3, 2),
    kernel("triangle_surface", 3, 2),
    kernel("tetrahedron_interior", 3, 3),
    kernel("tetrahedron_surface", 3, 3),
    kernel("cone_interior", 3, 3),
    kernel("cone_surface", 3, 3),
    kernel("capsule_interior", 3, 4),
    kernel("capsule_surface", 3, 3),
    kernel("torus_interior", 3, 4),
    kernel("torus_surface", 3, 3),
    polygon("polygon_interior", 3),
    polygon("polygon_surface", 2),
    kernel("ellipsoid_interior", 3, 3),
    Kernel {
        extra: include_str!("ellipsoid.wgsl"),
        ..kernel("ellipsoid_surface", 3, 4)
    },
];

/// The values of a shape, still in f64. Unused values stay 0.
#[derive(Default)]
pub struct Values {
    /// Limits between 0 and 1 that pick a side.
    pub limits: [f64; 3],
    /// The center, or the vertices.
    pub places: [[f64; 3]; 3],
    /// Lengths along the axes, or edges.
    pub sizes: [[f64; 3]; 5],
}

/// A triangle or an edge of a polygon. Same layout as `Part` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Part {
    limit: [u32; 2],
    high: [f32; 2],
    low: [f32; 2],
    first: [f32; 2],
    second: [f32; 2],
}

/// This trait is public, but its module is not, so it stays inside the crate.
pub trait Describe {
    /// Index of the interior kernel in [`KERNELS`].
    const FIRST_KERNEL: usize;

    /// The values that the interior or the surface needs.
    fn values(&self, surface: bool) -> Values;

    /// A list for shapes with any number of parts. Empty for the others.
    fn parts(&self, _surface: bool) -> Result<Vec<Part>, Error> {
        Ok(Vec::new())
    }
}

fn flat([x, y]: [f64; 2]) -> [f64; 3] {
    [x, y, 0.0]
}

fn centered(center: [f64; 3], size: [f64; 3], [a, b]: [f64; 2]) -> Values {
    Values {
        limits: [a, b, 0.0],
        places: [center, [0.0; 3], [0.0; 3]],
        sizes: [size, [0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]],
    }
}

/// The way from one vertex to another.
fn edge(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| to[i] - from[i])
}

fn triangle(vertices: [[f64; 3]; 3], [a, b]: [f64; 2]) -> Values {
    let [p, q, r] = vertices;
    Values {
        limits: [a, b, 0.0],
        places: vertices,
        sizes: [edge(p, q), edge(q, r), edge(r, p), [0.0; 3], [0.0; 3]],
    }
}

impl Describe for Disk {
    const FIRST_KERNEL: usize = 0;

    fn values(&self, _surface: bool) -> Values {
        centered(flat(self.center()), [self.radius(); 3], [0.0; 2])
    }
}

impl Describe for Rectangle {
    const FIRST_KERNEL: usize = 2;

    fn values(&self, _surface: bool) -> Values {
        centered(
            flat(self.center()),
            flat(self.size()),
            [self.along_x(), 0.0],
        )
    }
}

impl Describe for Triangle {
    const FIRST_KERNEL: usize = 4;

    fn values(&self, _surface: bool) -> Values {
        triangle(self.vertices().map(flat), self.edge_limits())
    }
}

impl Describe for Sphere {
    const FIRST_KERNEL: usize = 6;

    fn values(&self, _surface: bool) -> Values {
        centered(self.center(), [self.radius(); 3], [0.0; 2])
    }
}

impl Describe for Cuboid {
    const FIRST_KERNEL: usize = 8;

    fn values(&self, _surface: bool) -> Values {
        centered(self.center(), self.size(), self.face_limits())
    }
}

impl Describe for Cylinder {
    const FIRST_KERNEL: usize = 10;

    fn values(&self, _surface: bool) -> Values {
        let size = [self.radius(), self.radius(), self.height()];
        centered(self.center(), size, [self.side(), 0.0])
    }
}

impl Describe for Triangle3D {
    const FIRST_KERNEL: usize = 12;

    fn values(&self, _surface: bool) -> Values {
        let [a, b, _] = self.edge_limits();
        triangle(self.vertices(), [a, b])
    }
}

impl Describe for Tetrahedron {
    const FIRST_KERNEL: usize = 14;

    fn values(&self, _surface: bool) -> Values {
        let [a, b, c, d] = self.vertices();
        let [first, second, third, _] = self.face_limits();
        Values {
            limits: [first, second, third],
            places: [a, b, [0.0; 3]],
            sizes: [edge(a, b), edge(a, c), edge(a, d), edge(b, c), edge(b, d)],
        }
    }
}

impl Describe for Cone {
    const FIRST_KERNEL: usize = 16;

    fn values(&self, _surface: bool) -> Values {
        let size = [self.radius(), self.radius(), self.height()];
        centered(self.center(), size, [self.side(), 0.0])
    }
}

impl Describe for Capsule {
    const FIRST_KERNEL: usize = 18;

    fn values(&self, surface: bool) -> Values {
        let size = [self.radius(), self.radius(), self.height()];
        let limit = if surface {
            self.cylinder_surface()
        } else {
            self.cylinder_volume()
        };
        centered(self.center(), size, [limit, 0.0])
    }
}

impl Describe for Torus {
    const FIRST_KERNEL: usize = 20;

    fn values(&self, _surface: bool) -> Values {
        let (major, minor) = (self.major_radius(), self.minor_radius());
        centered(self.center(), [major, minor, minor / major], [0.0; 2])
    }
}

/// The most vertices of a polygon on the GPU. The list of its parts then takes
/// 40 MB, which fits on every GPU that wgpu supports.
pub const MAX_VERTICES: usize = 1 << 20;

impl Describe for Polygon {
    const FIRST_KERNEL: usize = 22;

    /// Only to check that the shape fits in f32. The shader uses the parts.
    fn values(&self, _surface: bool) -> Values {
        let farthest = |axis: usize| {
            let values = self.vertices().iter().map(|v| v[axis].abs());
            values.fold(0.0, f64::max)
        };
        let reach = [farthest(0), farthest(1), 0.0];
        centered(reach, reach, [0.0; 2])
    }

    fn parts(&self, surface: bool) -> Result<Vec<Part>, Error> {
        // The outline, then the holes. The limits of the edges follow the
        // same order.
        let rings =
            || std::iter::once(self.vertices()).chain(self.holes().iter().map(Vec::as_slice));
        let vertices: usize = rings().map(<[_]>::len).sum();
        if vertices > MAX_VERTICES {
            return Err(Error::TooManyVertices {
                asked: vertices,
                max: MAX_VERTICES,
            });
        }
        let part = |limit: f64, from: [f64; 2], others: [[f64; 2]; 2]| {
            let limit = whole(limit);
            let [first, second] = others.map(|to| [0, 1].map(|i| (to[i] - from[i]) as f32));
            Part {
                limit: [limit as u32, (limit >> 32) as u32],
                high: from.map(|v| v as f32),
                low: from.map(|v| (v - f64::from(v as f32)) as f32),
                first,
                second,
            }
        };
        Ok(if surface {
            let edges = rings().flat_map(|ring| ring.iter().zip(ring.iter().cycle().skip(1)));
            edges
                .zip(self.edge_limits())
                .map(|((from, to), limit)| part(*limit, *from, [*to, *from]))
                .collect()
        } else {
            let triangles = self.triangles().iter().zip(self.triangle_limits());
            triangles
                .map(|([a, b, c], limit)| part(*limit, *a, [*b, *c]))
                .collect()
        })
    }
}

impl Describe for Ellipsoid {
    const FIRST_KERNEL: usize = 24;

    fn values(&self, _surface: bool) -> Values {
        let none = [0.0; 3];
        Values {
            limits: self.law_limits(),
            places: [self.center(), none, none],
            sizes: [
                self.radii(),
                self.ratios(),
                [self.mean_square(), 0.0, 0.0],
                none,
                none,
            ],
        }
    }
}
