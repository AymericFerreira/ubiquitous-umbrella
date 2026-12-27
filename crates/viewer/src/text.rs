//! The words over the picture.

use crate::{
    render::{short, Draw, Mode, Scene},
    timer::Times,
};

pub const KEYS: [&str; 10] = [
    "drag: turn   right drag: move   wheel: zoom",
    "1 2 3: stored, live, build-up",
    "S: next shape   B: inside or boundary",
    "X: thin slice   0: usual view",
    "+ -: more or fewer points",
    "Space: pause   N: new seed",
    "L: count or logarithm",
    "D: next way to draw",
    "H: hide the keys",
    "Q: close",
];

/// The facts about a frame.
pub struct Facts {
    pub total: u64,
    /// Frames per second. `None` when there is no movement to measure.
    pub speed: Option<f64>,
    pub times: Option<Times>,
    pub paused: bool,
}

pub fn describe(scene: &Scene, facts: &Facts) -> Vec<String> {
    let mode = match scene.mode {
        Mode::Stored => "stored",
        Mode::Live => "live",
        Mode::BuildUp => "build-up",
    };
    let part = match (scene.surface, scene.shape.is_flat()) {
        (false, _) => "interior",
        (true, true) => "outline",
        (true, false) => "surface",
    };
    let slice = if scene.slice && scene.can_slice() {
        ", slice"
    } else {
        ""
    };
    let points = short(scene.points);
    let count = match scene.mode {
        Mode::Stored => format!("{points} points in memory"),
        Mode::Live => format!("{points} new points per frame"),
        Mode::BuildUp => format!("{points} per frame, {} in total", short(facts.total)),
    };
    let speed = match (facts.paused, facts.speed) {
        (true, _) => "paused, ".into(),
        (false, Some(speed)) => format!("{speed:.0} frames per second, "),
        (false, None) => String::new(),
    };
    let gpu = facts.times.map_or("GPU time unknown".into(), |t| {
        let making = if scene.draw() != Draw::Direct {
            format!(", {:.1} of it to make points", t.making)
        } else {
            String::new()
        };
        format!("GPU {:.1} ms{making}", t.total())
    });
    let color = if scene.log {
        "white: most points per pixel, log scale"
    } else {
        "white: 2x the mean points per pixel"
    };
    vec![
        format!("{} {part}{slice}, {mode}", scene.shape.text()),
        count,
        format!("{speed}{gpu}"),
        color.into(),
    ]
}
