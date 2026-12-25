# Ubiquitous Umbrella for MATLAB and Octave

Uniform random points inside 13 shapes in 2D and 3D, and on their boundary.

The code is written for both programs.
It was tested with Octave 11 on Linux only.
It was not tested with MATLAB, or on Mac and Windows.

### Build

You need [Rust](https://rustup.rs/) 1.88 or newer, and a C compiler that `mex` can use.
Octave on Windows also needs `rustup target add x86_64-pc-windows-gnu`.

```bash
git clone https://github.com/AymericFerreira/ubiquitous-umbrella
```

Then, in MATLAB or Octave:

```matlab
cd ubiquitous-umbrella/bindings/matlab
build
test_umbrella
```

After a new build, start MATLAB or Octave again.
The old version stays in memory until then.

### Use it

```matlab
addpath('ubiquitous-umbrella/bindings/matlab')  % the folder of this file

sphere = umbrella.Sphere(2, [0 0 1]);
inside = umbrella.sample_interior(sphere, 1000, 42);  % 42 is the seed
on_surface = umbrella.sample_surface(sphere, 1000, 42);
size(inside)  % 1000 3
```

Each result is a matrix with one point per row.
The shapes have the same names and arguments as in Python, in the same order.
`help umbrella.Sphere` explains a shape.

Without a seed, the seed comes from `rand`, so you get new points each time.
MATLAB resets `rand` when it starts, so a new session gives the same points again.
To avoid this, call `rng('shuffle')` first.
