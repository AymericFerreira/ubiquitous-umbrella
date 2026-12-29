//! Each test turns the points back into numbers that must fill the unit cube
//! evenly. It then checks each axis alone and all axes together.
//! The `checks_reject` tests use known wrong formulas. They prove that the
//! checks can fail. Seeds are fixed, so results never change between runs.

mod capsule;
mod checks;
mod combined;
mod cone;
mod cuboid;
mod cylinder;
mod disk;
mod ellipsoid;
mod formula;
mod mesh;
mod polygon;
mod rectangle;
mod repair;
mod sphere;
mod tetrahedron;
mod thin;
mod torus;
mod triangle;
mod triangle3d;
