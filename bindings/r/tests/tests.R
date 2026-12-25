library(ubiquitousumbrella)

# A shape, then the lowest and the highest corner of the space it fills.
center <- c(3, -7, 11)
outline <- rbind(c(3, -7), c(8, -6.5), c(6, -5.5), c(7.5, -2), c(5, -4), c(2, -3))
shapes <- list(
  list(Disk(2.5, center[1:2]), c(0.5, -9.5), c(5.5, -4.5)),
  list(Rectangle(c(5, 0.8), center[1:2]), c(0.5, -7.4), c(5.5, -6.6)),
  list(Triangle(c(3, -7), c(8, -6), c(4, -4.5)), c(3, -7), c(8, -4.5)),
  list(Polygon(outline), c(2, -7), c(8, -2)),
  list(Sphere(2.5, center), c(0.5, -9.5, 8.5), c(5.5, -4.5, 13.5)),
  list(Cuboid(c(5, 0.8, 2), center), c(0.5, -7.4, 10), c(5.5, -6.6, 12)),
  list(Cylinder(2.5, 1.5, center), c(0.5, -9.5, 10.25), c(5.5, -4.5, 11.75)),
  list(Cone(0.8, 0.6, center), c(2.2, -7.8, 10.7), c(3.8, -6.2, 11.3)),
  list(Capsule(1, 1.5, center), c(2, -8, 9.25), c(4, -6, 12.75)),
  list(Ellipsoid(c(2.5, 0.4, 1), center), c(0.5, -7.4, 10), c(5.5, -6.6, 12)),
  list(Torus(2, 0.5, center), c(0.5, -9.5, 10.5), c(5.5, -4.5, 11.5)),
  list(Tetrahedron(center, c(5, -5.5, 11), c(5, -7, 12), c(3, -5.5, 12)), center, c(5, -5.5, 12)),
  list(Triangle3D(center, c(5, -6.5, 12), c(3.5, -5.5, 10.5)), c(3, -7, 10.5), c(5, -5.5, 12))
)
for (case in shapes) {
  for (sample in list(sample_interior, sample_surface)) {
    points <- sample(case[[1]], 50000, seed = 1)
    stopifnot(
      is.double(points),
      identical(dim(points), c(50000L, length(case[[2]]))),
      abs(apply(points, 2, min) - case[[2]]) < 0.05,
      abs(apply(points, 2, max) - case[[3]]) < 0.05,
      identical(points, sample(case[[1]], 50000, seed = 1)),
      !identical(points, sample(case[[1]], 50000, seed = 2)),
      identical(dim(sample(case[[1]], 0)), c(0L, length(case[[2]]))),
      identical(dim(sample(case[[1]], 1L)), c(1L, length(case[[2]])))
    )
  }
}

# Inside and on the surface are not mixed up.
distance <- function(points) sqrt(rowSums(points^2))
stopifnot(
  abs(distance(sample_surface(Sphere(), 1000)) - 1) < 1e-12,
  mean(distance(sample_interior(Sphere(), 1000)) < 0.99) > 0.9
)

# The default values are the same as in Python.
same <- function(a, b) identical(sample_surface(a, 10, 1), sample_surface(b, 10, 1))
stopifnot(
  same(Disk(), Disk(1, c(0, 0))),
  same(Rectangle(), Rectangle(c(1, 1), c(0, 0))),
  same(Sphere(), Sphere(1, c(0, 0, 0))),
  same(Cuboid(), Cuboid(c(1, 1, 1), c(0, 0, 0))),
  same(Cylinder(), Cylinder(1, 1, c(0, 0, 0))),
  same(Cone(), Cone(1, 1, c(0, 0, 0))),
  same(Capsule(), Capsule(1, 1, c(0, 0, 0))),
  same(Ellipsoid(), Ellipsoid(c(1, 1, 1), c(0, 0, 0))),
  same(Torus(), Torus(1, 0.5, c(0, 0, 0))),
  same(Polygon(outline), Polygon(data.frame(x = outline[, 1], y = outline[, 2])))
)

# Without a seed, the points come from the generator of R.
set.seed(1)
first <- sample_interior(Disk(), 10)
second <- sample_interior(Disk(), 10)
set.seed(1)
stopifnot(identical(first, sample_interior(Disk(), 10)), !identical(first, second))
# With a seed, the generator of R does not change.
before <- .Random.seed
sample_interior(Disk(), 10, seed = 3)
Disk()
stopifnot(identical(before, .Random.seed))

fails <- function(code, message) {
  error <- tryCatch({
    code
    "no error"
  }, error = conditionMessage)
  if (!grepl(message, error, fixed = TRUE)) stop("expected '", message, "', got '", error, "'")
}
for (n in list(-1, 1.5, NA, NA_real_, NA_integer_, NaN, Inf, "1", TRUE, NULL, c(1, 2), numeric())) {
  fails(sample_interior(Disk(), n), "n must be one whole number, 0 or more")
  if (!is.null(n)) fails(sample_surface(Disk(), 1, n), "seed must be one whole number, 0 or more")
}
fails(sample_interior(Disk(), 2^31), "n must not be larger than 2147483647")
fails(sample_interior(Disk(), 1, 2^53), "seed must not be larger than 9007199254740991")
stopifnot(!identical(
  sample_interior(Disk(), 1, 2^53 - 1),
  sample_interior(Disk(), 1, 2^53 - 2)
))
fails(sample_interior("disk", 1), "shape must be a shape")
fails(sample_interior(structure(list(name = "blob", values = 1), class = "umbrella_shape"), 1), "unknown shape: blob")
fails(sample_interior(structure(list(name = "disk", values = "a"), class = "umbrella_shape"), 1), "must be numbers")
fails(sample_interior(structure(list(), class = "umbrella_shape"), 1), "unknown shape")

fails(Disk(0), "radius must be a finite number greater than 0")
fails(Disk(NA_real_), "radius must be a finite number greater than 0")
fails(Disk("1"), "radius must be one number")
fails(Disk(c(1, 2), 0), "radius must be one number")
fails(Sphere(center = c(0, 0)), "center must be 3 numbers")
fails(Sphere(center = c(0, 0, NaN)), "center must contain only finite numbers")
fails(Rectangle(c(1, -1)), "size must contain")
fails(Cylinder(height = 0), "height must be")
fails(Ellipsoid(c(1, 0, 1)), "radii must contain")
fails(Torus(1, 2), "minor radius")
fails(Triangle(c(0, 0), c(1, 1), c(2, 2)), "one line")
fails(Triangle(c(0, 0), c(1, 1), 2), "c must be 2 numbers")
fails(Tetrahedron(c(0, 0, 0), c(1, 0, 0), c(0, 1, 0), c(1, 1, 0)), "one plane")
fails(Polygon(c(0, 0, 1, 0, 0, 1)), "matrix of numbers with 2 columns")
fails(Polygon(matrix(0, 3, 3)), "matrix of numbers with 2 columns")
fails(Polygon(matrix(0, 0, 2)), "at least 3")
fails(Polygon(rbind(c(0, 0), c(1, 1), c(1, 0), c(0, 1))), "cross")

# The threads still work in a forked process. Windows has no fork.
if (.Platform$OS.type == "unix") {
  expected <- sum(sample_interior(Sphere(), 100000, seed = 5))
  sums <- parallel::mclapply(1:2, function(i) sum(sample_interior(Sphere(), 100000, seed = 5)), mc.cores = 2)
  stopifnot(identical(sums, list(expected, expected)))
}
