# Ubiquitous Umbrella for MATLAB and Octave

Uniform random points inside 14 shapes in 2D and 3D, and on their boundary.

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

### Polygons with holes, and meshes

```matlab
outline = [0 0; 4 0; 4 4; 0 4];
hole = [1 1; 3 1; 3 3; 1 3];
frame = umbrella.Polygon(outline, {hole});

corners = [0 0 0; 2 0 0; 2 2 0; 0 2 0; 1 1 3];
faces = {[1 2 3 4], [1 2 5], [2 3 5], [3 4 5], [4 1 5]};
pyramid = umbrella.Mesh(corners, faces);
inside = umbrella.sample_interior(pyramid, 1000, 42);

% Without inward corners, holes or cavities, the corners are enough.
same_solid = umbrella.ConvexHull(corners);
```

**Faces count the vertices from 1**, like in `patch`, `convhull` and `triangulation`.
In Python, they count from 0.
So add 1 to the faces that come from Python code.
The errors also count from 1.

The faces can also be a matrix with one face per row.
A face with fewer vertices than columns has `NaN` at the end of its row, like in `patch`.
`NaN` in another place is an error.

The interior exists only when the mesh is closed.
Otherwise `sample_interior` gives an error, but `sample_surface` works.
The [mesh lesson](../../doc/Mesh.md) explains the rules.

A large mesh takes time to prepare, but then sampling is fast.
The package keeps the last 4 polygons and meshes ready in memory, until you close the program.
An older one still works: it is prepared again.
A shape is a normal struct, so you can copy it, save it, or send it to another process.
