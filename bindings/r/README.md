# Ubiquitous Umbrella for R

Uniform random points inside 14 shapes in 2D and 3D, and on their boundary.

### Install

The package is not on CRAN yet, so you build it from source.
You need R, a C compiler, and [Rust](https://rustup.rs/) 1.88 or newer.
On Windows, the C compiler is in [Rtools](https://cran.r-project.org/bin/windows/Rtools/), and Rust also needs `rustup target add x86_64-pc-windows-gnu`.
Rtools45 does not work with Rust 1.101 or newer, so use Rust 1.100.1 there.
The installation tells you how.

```bash
git clone https://github.com/AymericFerreira/ubiquitous-umbrella
cd ubiquitous-umbrella
R CMD INSTALL bindings/r
```

### Use it

```r
library(ubiquitousumbrella)

sphere <- Sphere(radius = 2, center = c(0, 0, 1))
inside <- sample_interior(sphere, 1000, seed = 42)
on_surface <- sample_surface(sphere, 1000, seed = 42)
dim(inside)  # 1000 3
```

Each result is a matrix with one point per row.
The shapes have the same names and arguments as in Python.
`?shapes` shows them all.

Without a seed, you get new points each time.
Then `set.seed()` fixes them, like for `runif()`.

### Polygons with holes, and meshes

```r
outline <- rbind(c(0, 0), c(4, 0), c(4, 4), c(0, 4))
hole <- rbind(c(1, 1), c(3, 1), c(3, 3), c(1, 3))
frame <- Polygon(outline, holes = list(hole))

corners <- rbind(c(0, 0, 0), c(2, 0, 0), c(2, 2, 0), c(0, 2, 0), c(1, 1, 3))
faces <- list(1:4, c(1, 2, 5), c(2, 3, 5), c(3, 4, 5), c(4, 1, 5))
pyramid <- Mesh(corners, faces)
inside <- sample_interior(pyramid, 1000, seed = 42)

# Without inward corners, holes or cavities, the corners are enough.
same_solid <- ConvexHull(corners)
```

**Faces count the vertices from 1**, like everything in R.
In Python, they count from 0.
So add 1 to the faces that come from Python code.
The errors also count from 1.

When all the faces have 3 vertices, you can give a matrix with one face per row.

The interior exists only when the mesh is closed.
Otherwise `sample_interior()` gives an error, but `sample_surface()` works.
The [mesh lesson](../../doc/Mesh.md) explains the rules.

A large mesh takes time to create, but then sampling is fast.
So create it once, and use it many times.
You can save it with `saveRDS()`: it is prepared again at its first use.

### Make a source package

`R CMD build` cannot see the Rust files outside this folder.
So `bootstrap.R` copies them first.

```bash
cd bindings/r
Rscript bootstrap.R
R CMD build .
R CMD check --no-manual ubiquitousumbrella_*.tar.gz
```
