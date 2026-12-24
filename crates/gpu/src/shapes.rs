//! What the shader must know about each shape.

use ubiquitous_umbrella::{Cuboid, Cylinder, Disk, Rectangle, Shape, Sphere, Triangle};

/// A shape that the GPU knows. The GPU version of each shape is written by
/// hand, so other crates cannot add one.
pub trait GpuShape<const D: usize>: Shape<D> + Describe {}

impl GpuShape<2> for Disk {}
impl GpuShape<2> for Rectangle {}
impl GpuShape<2> for Triangle {}
impl GpuShape<3> for Sphere {}
impl GpuShape<3> for Cuboid {}
impl GpuShape<3> for Cylinder {}

/// One function of the shader that makes points.
pub struct Kernel {
    pub name: &'static str,
    pub dim: u32,
    /// Random numbers per point. It must be the same as on the CPU.
    pub draws: u32,
}

impl Kernel {
    /// The WGSL code that makes the points.
    pub fn source(&self) -> String {
        let Self { name, dim, draws } = self;
        let block = ubiquitous_umbrella::BLOCK;
        let body = include_str!("points.wgsl");
        format!(
            "const DIM = {dim}u;
            const DRAWS = {draws}u;
            const BLOCK = {block}u;
            fn point(i: u32) -> vec3f {{ return {name}(i * DRAWS); }}
            {body}"
        )
    }
}

const fn kernel(name: &'static str, dim: u32, draws: u32) -> Kernel {
    Kernel { name, dim, draws }
}

/// Each shape has two kernels in a row: interior, then surface.
pub const KERNELS: [Kernel; 12] = [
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
];

/// The values of a shape, still in f64. Unused values stay 0.
#[derive(Default)]
pub struct Values {
    /// Limits between 0 and 1 that pick a side.
    pub limits: [f64; 2],
    /// The center, or the vertices.
    pub places: [[f64; 3]; 3],
    /// Lengths along the axes, or edges.
    pub sizes: [[f64; 3]; 3],
}

/// This trait is public, but its module is not, so it stays inside the crate.
pub trait Describe {
    /// Index of the interior kernel in [`KERNELS`].
    const FIRST_KERNEL: usize;

    fn values(&self) -> Values;
}

fn flat([x, y]: [f64; 2]) -> [f64; 3] {
    [x, y, 0.0]
}

fn centered(center: [f64; 3], size: [f64; 3], limits: [f64; 2]) -> Values {
    Values {
        limits,
        places: [center, [0.0; 3], [0.0; 3]],
        sizes: [size, [0.0; 3], [0.0; 3]],
    }
}

impl Describe for Disk {
    const FIRST_KERNEL: usize = 0;

    fn values(&self) -> Values {
        centered(flat(self.center()), [self.radius(); 3], [0.0; 2])
    }
}

impl Describe for Rectangle {
    const FIRST_KERNEL: usize = 2;

    fn values(&self) -> Values {
        centered(
            flat(self.center()),
            flat(self.size()),
            [self.along_x(), 0.0],
        )
    }
}

impl Describe for Triangle {
    const FIRST_KERNEL: usize = 4;

    fn values(&self) -> Values {
        let v = self.vertices();
        let edge = |i: usize| {
            let (from, to) = (v[i], v[(i + 1) % 3]);
            [to[0] - from[0], to[1] - from[1], 0.0]
        };
        Values {
            limits: self.edge_limits(),
            places: v.map(flat),
            sizes: [edge(0), edge(1), edge(2)],
        }
    }
}

impl Describe for Sphere {
    const FIRST_KERNEL: usize = 6;

    fn values(&self) -> Values {
        centered(self.center(), [self.radius(); 3], [0.0; 2])
    }
}

impl Describe for Cuboid {
    const FIRST_KERNEL: usize = 8;

    fn values(&self) -> Values {
        centered(self.center(), self.size(), self.face_limits())
    }
}

impl Describe for Cylinder {
    const FIRST_KERNEL: usize = 10;

    fn values(&self) -> Values {
        let size = [self.radius(), self.radius(), self.height()];
        centered(self.center(), size, [self.side(), 0.0])
    }
}
