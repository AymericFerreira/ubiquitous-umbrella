//! Where the eye is, and what it sees.

use glam::{DVec2, DVec3};

use crate::shape::ShapeName;

const FIELD_OF_VIEW: f64 = 20.0;
const MARGIN: f64 = 1.08;

/// An eye that turns around the shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Degrees around the z axis.
    pub around: f64,
    /// Degrees above the ground, from -90 to 90.
    pub above: f64,
    pub zoom: f64,
    /// The point that the eye looks at.
    pub target: DVec3,
}

impl Camera {
    /// A view that shows the shape well.
    pub fn usual(shape: ShapeName, slice: bool) -> Self {
        let (around, above) = match (shape.is_flat(), slice) {
            // A flat shape is on the ground, so look from above.
            (true, _) => (-90.0, 90.0),
            // The slice is across the y axis.
            (false, true) => (-90.0, 0.0),
            (false, false) => (-60.0, 25.0),
        };
        Self {
            around,
            above,
            zoom: 1.0,
            target: DVec3::ZERO,
        }
    }

    /// The directions to the right, up, and from the target to the eye.
    fn directions(&self) -> [DVec3; 3] {
        let (sin, cos) = self.around.to_radians().sin_cos();
        let (high, flat) = self.above.to_radians().sin_cos();
        let back = DVec3::new(flat * cos, flat * sin, high);
        let right = DVec3::new(-sin, cos, 0.0);
        [right, back.cross(right), back]
    }

    fn tangent() -> f64 {
        (FIELD_OF_VIEW / 2.0).to_radians().tan()
    }

    /// Distance from the eye to the target. With zoom 1, the shape fits
    /// in the usual view.
    fn distance(&self, shape: ShapeName, aspect: f64) -> f64 {
        // The usual view, so that turning does not change the distance.
        let [right, up, back] = Self::usual(shape, false).directions();
        let (tall, wide) = (Self::tangent(), Self::tangent() * aspect);
        let outline = shape.outline();
        let needed = outline.iter().map(|p| {
            let across = (p.dot(right).abs() / wide).max(p.dot(up).abs() / tall);
            p.dot(back) + MARGIN * across
        });
        needed.fold(0.0, f64::max) / self.zoom
    }

    /// The rows that the shaders use: x, y and depth of a point.
    pub fn rows(&self, shape: ShapeName, [width, height]: [u32; 2]) -> [[f32; 4]; 3] {
        let aspect = f64::from(width) / f64::from(height);
        let [right, up, back] = self.directions();
        let eye = self.target + back * self.distance(shape, aspect);
        let row = |direction: DVec3, scale: f64| {
            let d = direction * scale;
            [d.x, d.y, d.z, -d.dot(eye)].map(|v| v as f32)
        };
        let tall = Self::tangent();
        [
            row(right, 1.0 / (tall * aspect)),
            row(up, 1.0 / tall),
            row(-back, 1.0),
        ]
    }

    /// Turns by a move of the mouse, in pixels.
    pub fn turn(&mut self, by: DVec2) {
        self.around = (self.around - 0.4 * by.x).rem_euclid(360.0);
        self.above = (self.above + 0.4 * by.y).clamp(-90.0, 90.0);
    }

    /// Moves so that the shape follows the mouse. `by` is in pixels.
    pub fn slide(&mut self, by: DVec2, shape: ShapeName, [width, height]: [u32; 2]) {
        let aspect = f64::from(width) / f64::from(height);
        let pixel = 2.0 * Self::tangent() * self.distance(shape, aspect) / f64::from(height);
        let [right, up, _] = self.directions();
        self.target += (up * by.y - right * by.x) * pixel;
    }

    pub fn zoom_by(&mut self, factor: f64) {
        self.zoom = (self.zoom * factor).clamp(0.02, 50.0);
    }
}
