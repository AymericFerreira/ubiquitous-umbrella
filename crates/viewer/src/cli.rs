//! The options of the command line.

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::{
    camera::Camera,
    render::{Draw, Mode, Scene, MOST_POINTS},
    shape::ShapeName,
};

const KEYS: &str = "\
Mouse:
  drag                 turn a solid, or move a flat shape
  right drag           move (also Shift and drag)
  wheel                zoom

Keys:
  1, 2, 3              stored, live, build-up
  S, Shift+S           next shape, last shape
  B                    inside, or on the boundary
  X                    thin slice through a solid
  + and -              more or fewer points
  Space                pause
  arrows               turn, or move a flat shape
  0                    usual view
  N                    new seed
  L                    colors for the count, or for its logarithm
  D                    next way to draw
  H                    show or hide the keys
  Q, Escape            close

Examples:
  umbrella-viewer --mode live --points 100m
  umbrella-viewer --mode build-up --shape cuboid --part surface
  umbrella-viewer --shape sphere --slice --png sphere.png";

/// Shows random points while the GPU makes them.
#[derive(Debug, Clone, Parser)]
#[command(name = "umbrella-viewer", version, after_help = KEYS)]
pub struct Options {
    /// What each frame does with the points
    #[arg(long, value_enum, default_value_t = Mode::Live)]
    pub mode: Mode,

    /// The shape
    #[arg(long, value_enum, default_value_t = ShapeName::Sphere)]
    pub shape: ShapeName,

    /// Where the points are
    #[arg(long, value_enum, default_value_t = Part::Interior)]
    pub part: Part,

    /// Points in memory, or new points per frame. For example 500k, 10m, 1.5b
    #[arg(long, default_value = "10m", value_parser = parse_points)]
    pub points: u64,

    /// How the points get on the picture
    #[arg(long, value_enum, default_value_t = Draw::Auto)]
    pub draw: Draw,

    /// Shows only a thin slice of a solid
    #[arg(long)]
    pub slice: bool,

    /// Colors for the logarithm of the count
    #[arg(long)]
    pub log: bool,

    /// Another seed gives other points
    #[arg(long, default_value_t = 1)]
    pub seed: u64,

    /// Width of a point in pixels. The usual value depends on --points
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=16))]
    pub point_size: Option<u32>,

    /// Degrees around the shape
    #[arg(long, allow_negative_numbers = true)]
    pub around: Option<f64>,

    /// Degrees above the ground, from -90 to 90
    #[arg(long, allow_negative_numbers = true)]
    pub above: Option<f64>,

    /// More than 1 is closer
    #[arg(long, default_value_t = 1.0)]
    pub zoom: f64,

    /// Size of the window or of the picture
    #[arg(long, default_value = "1600x1000", value_parser = parse_size)]
    pub size: [u32; 2],

    /// Starts with the points standing still
    #[arg(long)]
    pub paused: bool,

    /// Does not wait for the screen. For tests of the speed
    #[arg(long)]
    pub no_vsync: bool,

    /// Writes a picture to this file, and opens no window
    #[arg(long, value_name = "FILE")]
    pub png: Option<PathBuf>,

    /// Frames to draw before the picture is written
    #[arg(long, default_value_t = 1, requires = "png", value_parser = clap::value_parser!(u32).range(1..))]
    pub frames: u32,

    /// Leaves the text out of the picture
    #[arg(long)]
    pub no_text: bool,

    /// Closes the window after this many seconds, and prints the speed
    #[arg(long)]
    pub seconds: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Part {
    /// Points inside
    Interior,
    /// Points on the surface, or on the outline of a flat shape
    Surface,
}

impl Options {
    pub fn scene(&self) -> Scene {
        let usual = Camera::usual(self.shape, self.slice);
        let mut camera = Camera {
            around: self.around.unwrap_or(usual.around),
            above: self.above.unwrap_or(usual.above).clamp(-90.0, 90.0),
            ..usual
        };
        camera.zoom_by(self.zoom);
        Scene {
            shape: self.shape,
            surface: self.part == Part::Surface,
            mode: self.mode,
            draw: self.draw,
            points: self.points,
            seed: self.seed,
            slice: self.slice,
            camera,
            point_size: self.point_size,
            log: self.log,
        }
    }
}

/// Reads a number like 500k, 10m or 1.5b.
fn parse_points(text: &str) -> Result<u64, String> {
    let small = text.to_ascii_lowercase().replace('_', "");
    let (digits, unit) = match small.char_indices().last() {
        Some((i, 'k')) => (&small[..i], 1e3),
        Some((i, 'm')) => (&small[..i], 1e6),
        Some((i, 'b')) => (&small[..i], 1e9),
        _ => (small.as_str(), 1.0),
    };
    let points = digits.parse::<f64>().map_err(|e| e.to_string())? * unit;
    if (1.0..=MOST_POINTS as f64).contains(&points) {
        Ok(points.round() as u64)
    } else {
        Err("it must be from 1 to 4 billion (4b)".into())
    }
}

/// Reads a size like 1600x1000.
fn parse_size(text: &str) -> Result<[u32; 2], String> {
    let (width, height) = text.split_once('x').ok_or("write it like 1600x1000")?;
    let side = |t: &str| match t.parse() {
        Ok(side @ 16..=8192) => Ok(side),
        _ => Err("each side must be from 16 to 8192 pixels".to_string()),
    };
    Ok([side(width)?, side(height)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_can_have_a_unit() {
        assert_eq!(parse_points("1234"), Ok(1234));
        assert_eq!(parse_points("500k"), Ok(500_000));
        assert_eq!(parse_points("1.5B"), Ok(1_500_000_000));
        for bad in ["", "m", "0", "-5", "5b", "nan", "many"] {
            assert!(parse_points(bad).is_err(), "{bad}");
        }
        assert_eq!(parse_size("1600x1000"), Ok([1600, 1000]));
        for bad in ["1600", "0x10", "1600x", "99999x100"] {
            assert!(parse_size(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn options_are_consistent() {
        use clap::CommandFactory;
        Options::command().debug_assert();
    }
}
