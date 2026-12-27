//! A solid with exact faces.

use std::{fmt, sync::Arc};

use rayon::prelude::*;

use super::{
    surface::{Kind, Surface},
    trim::Trim,
    StepError,
};
use crate::{
    combined::{is_rare, try_until_found},
    flat::{dot, minus},
    formula::Picker,
    math::length,
    region::{box_around, is_in_box, unit},
    Region, Shape, Uniform,
};

type Point = [f64; 3];

/// A face is cut into patches until the ones with a border are this share of
/// the face, or until there are too many of them.
const CUT_SHARE: f64 = 0.03;
const MOST_PATCHES: usize = 400;

/// The space is cut into cells in the same way.
const CUT_VOLUME: f64 = 0.08;
const MOST_CELLS: usize = 150_000;
const FIRST_CELLS: f64 = 8.0;

/// The most directions to try for one point.
const DIRECTIONS: usize = 24;

/// The lines that must go in and out of a shell in turn, out of
/// [`TEST_LINES`].
const GOOD_LINES: usize = 243;
const TEST_LINES: usize = 256;
/// How many patches to look at, to find the start of one line.
const PLACES: usize = 50;

/// A part of a surface, inside some borders.
#[derive(Debug)]
pub(super) struct Face {
    pub surface: Surface,
    pub trim: Trim,
    /// Tells if the normal of the surface points out of the material.
    pub points_out: bool,
}

/// A rectangle in the coordinates of a face.
#[derive(Debug)]
struct Patch {
    face: u32,
    place: [[f64; 2]; 2],
    /// The largest density in the rectangle.
    density: f64,
    /// The pieces of the border to test. `None` when all of it is inside.
    pieces: Option<Box<[u32]>>,
}

/// A box in space.
#[derive(Debug)]
struct Cell {
    low: Point,
    /// The faces that can go through it. Without any, all of it is inside.
    faces: Box<[u32]>,
    center_is_inside: bool,
}

/// Where a line crosses a face.
#[derive(Clone, Copy)]
struct Crossing {
    far: f64,
    goes_out: bool,
}

struct Parts {
    faces: Vec<Face>,
    /// A box around each face.
    boxes: Vec<[Point; 2]>,
    patches: Vec<Patch>,
    patch_picker: Picker,
    surface_cover: f64,
    cells: Vec<Cell>,
    /// All the cells have the same size, as a power of two of the first ones.
    levels: Vec<u32>,
    first_size: Point,
    cell_picker: Picker,
    volume_bounds: [f64; 2],
    bounds: [Point; 2],
}

/// A solid from a STEP file, with its exact faces.
///
/// Get it from [`StepFile`](crate::StepFile). The points on a curved face are
/// on the exact surface of the file, and not on triangles.
#[derive(Clone)]
pub struct CadSolid {
    name: Arc<str>,
    parts: Arc<Parts>,
}

impl CadSolid {
    /// Creates a solid from its shells. Each shell is closed. The first one is
    /// the outer one, and the others are around cavities.
    pub(super) fn new(name: &str, shells: Vec<Vec<Face>>) -> Result<Self, StepError> {
        let mut faces: Vec<Face> = Vec::new();
        for (i, shell) in shells.into_iter().enumerate() {
            faces.extend(turned_out(shell, i == 0)?);
        }
        let (patches, boxes) = cut_faces(&faces);
        let sizes: Vec<f64> = patches.iter().map(Patch::size).collect();
        let surface_cover = sizes.iter().sum();
        if !f64::is_normal(surface_cover) {
            return Err(StepError::Unusable);
        }
        let mut parts = Parts {
            bounds: box_around(boxes.as_flattened()),
            faces,
            boxes,
            patch_picker: Picker::new(sizes),
            patches,
            surface_cover,
            cells: Vec::new(),
            levels: Vec::new(),
            first_size: [0.0; 3],
            cell_picker: Picker::new(vec![1.0]),
            volume_bounds: [0.0; 2],
        };
        parts.fill()?;
        let is_empty = is_rare(|random| parts.interior_candidate(random).is_some())
            || is_rare(|random| parts.surface_candidate(random).is_some());
        if is_empty {
            return Err(StepError::Unusable);
        }
        Ok(Self {
            name: name.into(),
            parts: Arc::new(parts),
        })
    }

    /// The name in the file. It can be empty.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The number of faces.
    pub fn face_count(&self) -> usize {
        self.parts.faces.len()
    }
}

impl Patch {
    fn size(&self) -> f64 {
        let [[a, b], [c, d]] = self.place;
        (b - a) * (d - c) * self.density
    }
}

/// Cuts all the faces into patches. It also returns a box around each face.
fn cut_faces(faces: &[Face]) -> (Vec<Patch>, Vec<[Point; 2]>) {
    let cut: Vec<_> = (0..faces.len())
        .into_par_iter()
        .map(|i| {
            let patches = cut_face(i as u32, &faces[i]);
            let boxes = patches.iter().map(|p| box_of(&faces[i].surface, p.place));
            let corners: Vec<Point> = boxes.flatten().collect();
            (patches, box_around(&corners))
        })
        .collect();
    let (patches, boxes): (Vec<_>, Vec<_>) = cut.into_iter().unzip();
    (patches.into_iter().flatten().collect(), boxes)
}

fn cut_face(index: u32, face: &Face) -> Vec<Patch> {
    let (surface, trim) = (&face.surface, &face.trim);
    let make = |known: Option<&[u32]>, place: [[f64; 2]; 2]| {
        let (pieces, is_cut) = trim.pieces_for(known, place);
        let middle = place.map(|[a, b]| a + (b - a) / 2.0);
        if !is_cut && !trim.contains_with(&pieces, middle) {
            return None;
        }
        Some(Patch {
            face: index,
            place,
            density: surface.largest_density(place[1]),
            pieces: is_cut.then(|| pieces.into()),
        })
    };
    let [s, t] = trim.range;
    let mut done = Vec::new();
    let mut waiting: Vec<Patch> = split(s, if surface.s_turns() { 8 } else { 1 })
        .flat_map(|s| split(t, if surface.t_turns() { 8 } else { 1 }).map(move |t| [s, t]))
        .filter_map(|place| make(None, place))
        .collect();
    loop {
        let (cut, full): (Vec<_>, Vec<_>) = waiting.into_iter().partition(|p| p.pieces.is_some());
        done.extend(full);
        let cut_size: f64 = cut.iter().map(Patch::size).sum();
        let full_size: f64 = done.iter().map(Patch::size).sum();
        let is_enough = cut_size <= CUT_SHARE * full_size;
        if cut.is_empty() || is_enough || done.len() + 4 * cut.len() > MOST_PATCHES {
            done.extend(cut);
            return done;
        }
        waiting = Vec::new();
        for patch in cut {
            let [s, t] = patch.place;
            for s in split(s, 2) {
                for t in split(t, 2) {
                    waiting.extend(make(patch.pieces.as_deref(), [s, t]));
                }
            }
        }
    }
}

/// Cuts a range into equal parts.
fn split([low, high]: [f64; 2], count: usize) -> impl Iterator<Item = [f64; 2]> + Clone {
    let at = move |i: usize| {
        if i == count {
            high
        } else {
            low + (high - low) * (i as f64 / count as f64)
        }
    };
    (0..count).map(move |i| [at(i), at(i + 1)])
}

/// Returns a box around a patch.
fn box_of(surface: &Surface, place: [[f64; 2]; 2]) -> [Point; 2] {
    let [s, t] = place;
    let corners = [[s[0], t[0]], [s[1], t[0]], [s[0], t[1]], [s[1], t[1]]];
    let corners = corners.map(|place| surface.frame.to_global(surface.at(place)));
    let [low, high] = box_around(&corners);
    let margin = surface.bulge(place);
    // A cylinder and a cone are straight along their axis.
    let margin = match surface.kind {
        Kind::Cylinder { .. } | Kind::Cone { .. } => surface.frame.across().map(|v| v * margin),
        _ => [margin; 3],
    };
    [minus(low, margin), [0, 1, 2].map(|i| high[i] + margin[i])]
}

/// A direction that looks random. The same number gives the same one.
fn direction(index: usize) -> Point {
    let mut random = Uniform::new(0x5AFE, index as u64);
    loop {
        let d = [(); 3].map(|()| random.range(-1.0, 1.0));
        let size = length(d);
        if 0.1 < size && size < 1.0 {
            return unit(d);
        }
    }
}

/// Finds where a line crosses some faces, in order.
fn crossings<'a>(
    faces: impl Iterator<Item = &'a Face>,
    p: Point,
    d: Point,
    range: [f64; 2],
) -> Vec<Crossing> {
    let mut found = Vec::new();
    for face in faces {
        let frame = &face.surface.frame;
        let (q, e) = (frame.to_local(p), frame.turn_to_local(d));
        for far in face.surface.crossings(q, e, range).as_slice() {
            let at = [0, 1, 2].map(|i| q[i] + far * e[i]);
            if face.trim.contains(face.surface.coordinates(at)) {
                let along = dot(e, face.surface.normal(at));
                found.push(Crossing {
                    far: *far,
                    goes_out: (along > 0.0) == face.points_out,
                });
            }
        }
    }
    found.sort_by(|a, b| a.far.total_cmp(&b.far));
    found
}

/// Tells if a line goes in and out in turn.
fn is_in_turn(crossings: &[Crossing]) -> bool {
    crossings
        .windows(2)
        .all(|pair| pair[0].goes_out != pair[1].goes_out)
}

/// Checks that a shell is closed, and turns its faces so that they point out
/// of the material. Files do not all write the direction in the same way.
fn turned_out(mut shell: Vec<Face>, is_outer: bool) -> Result<Vec<Face>, StepError> {
    if shell.is_empty() {
        return Err(StepError::NotClosed);
    }
    let (patches, boxes) = cut_faces(&shell);
    if patches.is_empty() {
        return Err(StepError::Unusable);
    }
    let [low, high] = box_around(boxes.as_flattened());
    let reach = 2.0 * length(minus(high, low));
    let lines: Vec<Option<bool>> = (0..TEST_LINES)
        .into_par_iter()
        .map(|i| {
            // Lines through places on the faces: all of them cross the shell.
            let p = (0..PLACES).find_map(|k| {
                let patch = &patches[(i * patches.len() / TEST_LINES + k) % patches.len()];
                let face = &shell[patch.face as usize];
                let share = 0.3 + 0.07 * (k % 7) as f64;
                let place = patch.place.map(|[a, b]| a + (b - a) * share);
                let is_inside = patch.pieces.is_none() || face.trim.contains(place);
                is_inside.then(|| face.surface.frame.to_global(face.surface.at(place)))
            })?;
            let found = crossings(shell.iter(), p, direction(i), [-reach, reach]);
            let ends = [found.first()?, found.last()?];
            let is_good = is_in_turn(&found) && ends[0].goes_out != ends[1].goes_out;
            is_good.then_some(ends[1].goes_out)
        })
        .collect();
    let out = lines.iter().filter(|line| **line == Some(true)).count();
    let into = lines.iter().filter(|line| **line == Some(false)).count();
    // A line can pass between two faces, near a border.
    if out.max(into) < GOOD_LINES {
        return Err(StepError::NotClosed);
    }
    if (out > into) != is_outer {
        for face in &mut shell {
            face.points_out = !face.points_out;
        }
    }
    Ok(shell)
}

impl Parts {
    /// Follows lines from a point. The first crossing tells if the point is
    /// inside: from the inside, a line goes out first.
    ///
    /// Two faces of a file never meet exactly, so a line can pass between
    /// them. Then it does not go in and out in turn, and the next line is
    /// tried.
    fn contains(&self, p: Point) -> bool {
        if !is_in_box(self.bounds, p) {
            return false;
        }
        let reach = 2.0 * length(minus(self.bounds[1], self.bounds[0]));
        let mut misses = 0;
        let mut votes = 0i32;
        for i in 0..DIRECTIONS {
            let d = direction_of(i);
            let faces = self.faces.iter().zip(&self.boxes);
            let near = faces.filter(|(_, limits)| meets(**limits, p, d));
            let found = crossings(near.map(|(face, _)| face), p, d, [0.0, reach]);
            let Some(first) = found.first() else {
                // A gap can hide the only crossing, so ask a second line.
                misses += 1;
                if misses == 2 {
                    return false;
                }
                continue;
            };
            let ends_outside = found.last().is_some_and(|last| last.goes_out);
            if ends_outside && is_in_turn(&found) {
                return first.goes_out;
            }
            votes += if first.goes_out { 1 } else { -1 };
        }
        votes > 0
    }

    /// Cuts the space into cells.
    fn fill(&mut self) -> Result<(), StepError> {
        let [low, high] = self.bounds;
        let size = minus(high, low);
        let longest = size.iter().fold(0.0f64, |max, v| max.max(*v));
        let counts = size.map(|v| (FIRST_CELLS * v / longest).ceil().max(1.0));
        self.first_size = [0, 1, 2].map(|i| size[i] / counts[i]);
        let all: Vec<u32> = (0..self.faces.len() as u32).collect();
        let [nx, ny, nz] = counts.map(|v| v as usize);
        let mut waiting: Vec<(Point, Vec<u32>)> = Vec::new();
        for x in 0..nx {
            for y in 0..ny {
                for z in 0..nz {
                    let place = [x, y, z];
                    let corner = [0, 1, 2].map(|i| low[i] + place[i] as f64 * self.first_size[i]);
                    waiting.push((corner, all.clone()));
                }
            }
        }
        let mut full_volume = 0.0;
        for level in 0.. {
            let size = self.cell_size(level);
            let volume = size[0] * size[1] * size[2];
            let found: Vec<Option<Cell>> = waiting
                .into_par_iter()
                .map(|(low, faces)| self.cell(low, size, &faces))
                .collect();
            let (cut, full): (Vec<Cell>, Vec<Cell>) = found
                .into_iter()
                .flatten()
                .partition(|cell| !cell.faces.is_empty());
            full_volume += volume * full.len() as f64;
            self.levels.extend(full.iter().map(|_| level));
            self.cells.extend(full);
            let cut_volume = volume * cut.len() as f64;
            let is_enough = cut_volume <= CUT_VOLUME * full_volume;
            if is_enough || self.cells.len() + 8 * cut.len() > MOST_CELLS {
                self.levels.extend(cut.iter().map(|_| level));
                self.cells.extend(cut);
                self.volume_bounds = [full_volume, full_volume + cut_volume];
                break;
            }
            let half = size.map(|v| v / 2.0);
            waiting = Vec::with_capacity(8 * cut.len());
            for cell in cut {
                for corner in 0..8 {
                    let low = [0, 1, 2]
                        .map(|i| cell.low[i] + if corner >> i & 1 == 1 { half[i] } else { 0.0 });
                    waiting.push((low, cell.faces.to_vec()));
                }
            }
        }
        if !self.volume_bounds[1].is_normal() {
            return Err(StepError::Unusable);
        }
        let volumes = self.levels.iter().map(|level| {
            let [x, y, z] = self.cell_size(*level);
            x * y * z
        });
        self.cell_picker = Picker::new(volumes.collect());
        Ok(())
    }

    fn cell_size(&self, level: u32) -> Point {
        let parts = (1u64 << level) as f64;
        self.first_size.map(|v| v / parts)
    }

    /// Creates a cell, or nothing when all of it is outside.
    fn cell(&self, low: Point, size: Point, faces: &[u32]) -> Option<Cell> {
        let half = size.map(|v| v / 2.0);
        let center = [0, 1, 2].map(|i| low[i] + half[i]);
        let reach = length(half) * (1.0 + 1e-9);
        let touches = |i: &u32| {
            let [from, to] = self.boxes[*i as usize];
            (0..3).all(|k| from[k] <= low[k] + size[k] && low[k] <= to[k])
                && self.faces[*i as usize].surface.distance(center) <= reach
        };
        let faces: Box<[u32]> = faces.iter().copied().filter(touches).collect();
        let center_is_inside = self.contains(center);
        (center_is_inside || !faces.is_empty()).then_some(Cell {
            low,
            faces,
            center_is_inside,
        })
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<Point> {
        let index = self.cell_picker.pick(random);
        let cell = &self.cells[index];
        let size = self.cell_size(self.levels[index]);
        let share: Point = random.units();
        let p = [0, 1, 2].map(|i| cell.low[i] + share[i] * size[i]);
        if cell.faces.is_empty() {
            return Some(p);
        }
        // Go to the center of the cell. Only the faces of the cell can be on
        // the way.
        let center = [0, 1, 2].map(|i| cell.low[i] + size[i] / 2.0);
        let way = minus(center, p);
        let far = length(way);
        let is_inside = if far == 0.0 {
            cell.center_is_inside
        } else {
            let faces = cell.faces.iter().map(|i| &self.faces[*i as usize]);
            let found = crossings(faces, p, way.map(|v| v / far), [0.0, far]);
            match (found.first(), found.last()) {
                (Some(first), Some(last)) => {
                    if is_in_turn(&found) && last.goes_out != cell.center_is_inside {
                        first.goes_out
                    } else {
                        self.contains(p)
                    }
                }
                _ => cell.center_is_inside,
            }
        };
        is_inside.then_some(p)
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<(Point, Point)> {
        let patch = &self.patches[self.patch_picker.pick(random)];
        let face = &self.faces[patch.face as usize];
        let [a, b, keep] = random.units();
        let [s, t] = patch.place;
        let place = [s[0] + a * (s[1] - s[0]), t[0] + b * (t[1] - t[0])];
        // Some places of the patch are smaller than others.
        if keep * patch.density >= face.surface.density(place[1]) {
            return None;
        }
        if let Some(pieces) = &patch.pieces {
            if !face.trim.contains_with(pieces, place) {
                return None;
            }
        }
        let p = face.surface.at(place);
        let normal = face.surface.normal(p);
        let frame = &face.surface.frame;
        Some((frame.to_global(p), frame.turn_to_global(normal)))
    }
}

/// The directions of [`Parts::contains`], made once.
fn direction_of(index: usize) -> Point {
    static ALL: std::sync::OnceLock<Vec<Point>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| (0..DIRECTIONS).map(direction).collect())[index]
}

/// Tells if a line from `p` along `d` can meet a box.
fn meets([low, high]: [Point; 2], p: Point, d: Point) -> bool {
    let (mut from, mut to) = (0.0f64, f64::INFINITY);
    for i in 0..3 {
        // No part of these directions is 0.
        let [a, b] = [(low[i] - p[i]) / d[i], (high[i] - p[i]) / d[i]];
        from = from.max(a.min(b));
        to = to.min(a.max(b));
    }
    from <= to * (1.0 + 1e-12)
}

impl Shape<3> for CadSolid {
    fn interior_point(&self, random: &mut Uniform) -> Point {
        try_until_found(random, |random| self.interior_candidate(random))
    }

    fn surface_point(&self, random: &mut Uniform) -> Point {
        try_until_found(random, |random| self.surface_candidate(random)).0
    }
}

impl Region<3> for CadSolid {
    fn contains(&self, p: Point) -> bool {
        self.parts.contains(p)
    }

    /// It can be a little larger than the smallest box.
    fn bounds(&self) -> [Point; 2] {
        self.parts.bounds
    }

    /// It is never known.
    fn interior_size(&self) -> Option<f64> {
        None
    }

    /// The first number counts the cells that are inside, and the second one
    /// counts all the cells that a face can go through too.
    fn interior_size_bounds(&self) -> [f64; 2] {
        self.parts.volume_bounds
    }

    /// It is never known.
    fn surface_size(&self) -> Option<f64> {
        None
    }

    fn interior_candidate(&self, random: &mut Uniform) -> Option<Point> {
        self.parts.interior_candidate(random)
    }

    fn interior_cover(&self) -> f64 {
        self.parts.volume_bounds[1]
    }

    fn surface_candidate(&self, random: &mut Uniform) -> Option<(Point, Point)> {
        self.parts.surface_candidate(random)
    }

    fn surface_cover(&self) -> f64 {
        self.parts.surface_cover
    }
}

/// The faces are left out: there can be thousands of them.
impl fmt::Debug for CadSolid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CadSolid")
            .field("name", &self.name)
            .field("faces", &self.face_count())
            .field("bounds", &self.parts.bounds)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
impl CadSolid {
    /// For each face: the kind of its surface, its size from random points,
    /// the size of its patches, and its size from its borders.
    pub(super) fn face_sizes(&self) -> Vec<(String, f64, f64, f64)> {
        use crate::flat::pick;
        let parts = &self.parts;
        (0..parts.faces.len())
            .into_par_iter()
            .map(|i| {
                let face = &parts.faces[i];
                let mine: Vec<&Patch> = parts
                    .patches
                    .iter()
                    .filter(|p| p.face as usize == i)
                    .collect();
                let mut limits: Vec<f64> = mine.iter().map(|p| p.size()).collect();
                let cover: f64 = limits.iter().sum();
                crate::flat::to_limits(&mut limits);
                let mut random = Uniform::new(1, i as u64);
                let n = 100_000;
                let hits = (0..n)
                    .filter(|_| {
                        let patch = mine[pick(&limits, &mut random)];
                        let [a, b, keep] = random.units();
                        let [s, t] = patch.place;
                        let place = [s[0] + a * (s[1] - s[0]), t[0] + b * (t[1] - t[0])];
                        keep * patch.density < face.surface.density(place[1])
                            && patch
                                .pieces
                                .as_ref()
                                .is_none_or(|pieces| face.trim.contains_with(pieces, place))
                    })
                    .count();
                let measured = cover * hits as f64 / f64::from(n);
                (
                    format!("{:?}", face.surface.kind),
                    measured,
                    cover,
                    face.trim.size(),
                )
            })
            .collect()
    }
}
