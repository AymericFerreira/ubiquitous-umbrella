Disk <- function(radius = 1, center = c(0, 0)) {
  new_shape("disk", numbers(radius, 1), numbers(center, 2))
}

Rectangle <- function(size = c(1, 1), center = c(0, 0)) {
  new_shape("rectangle", numbers(size, 2), numbers(center, 2))
}

Triangle <- function(a, b, c) {
  new_shape("triangle", numbers(a, 2), numbers(b, 2), numbers(c, 2))
}

Polygon <- function(vertices) {
  if (is.data.frame(vertices)) vertices <- as.matrix(vertices)
  if (!is.matrix(vertices) || !is.numeric(vertices) || ncol(vertices) != 2) {
    stop("vertices must be a matrix of numbers with 2 columns", call. = FALSE)
  }
  # The library reads one vertex after the other.
  new_shape("polygon", as.double(t(vertices)))
}

Sphere <- function(radius = 1, center = c(0, 0, 0)) {
  new_shape("sphere", numbers(radius, 1), numbers(center, 3))
}

Cuboid <- function(size = c(1, 1, 1), center = c(0, 0, 0)) {
  new_shape("cuboid", numbers(size, 3), numbers(center, 3))
}

Cylinder <- function(radius = 1, height = 1, center = c(0, 0, 0)) {
  new_shape("cylinder", numbers(radius, 1), numbers(height, 1), numbers(center, 3))
}

Cone <- function(radius = 1, height = 1, center = c(0, 0, 0)) {
  new_shape("cone", numbers(radius, 1), numbers(height, 1), numbers(center, 3))
}

Capsule <- function(radius = 1, height = 1, center = c(0, 0, 0)) {
  new_shape("capsule", numbers(radius, 1), numbers(height, 1), numbers(center, 3))
}

Ellipsoid <- function(radii = c(1, 1, 1), center = c(0, 0, 0)) {
  new_shape("ellipsoid", numbers(radii, 3), numbers(center, 3))
}

Torus <- function(major_radius = 1, minor_radius = 0.5, center = c(0, 0, 0)) {
  new_shape("torus", numbers(major_radius, 1), numbers(minor_radius, 1), numbers(center, 3))
}

Tetrahedron <- function(a, b, c, d) {
  new_shape("tetrahedron", numbers(a, 3), numbers(b, 3), numbers(c, 3), numbers(d, 3))
}

Triangle3D <- function(a, b, c) {
  new_shape("triangle3d", numbers(a, 3), numbers(b, 3), numbers(c, 3))
}

new_shape <- function(name, ...) {
  shape <- structure(list(name = name, values = c(...)), class = "umbrella_shape")
  # Making 0 points checks the shape, so a wrong shape stops here.
  sample_points(shape, FALSE, 0, 0)
  shape
}

numbers <- function(x, count) {
  if (!is.numeric(x) || length(x) != count) {
    expected <- if (count == 1) "one number" else paste(count, "numbers")
    stop(deparse(substitute(x)), " must be ", expected, call. = FALSE)
  }
  as.double(x)
}
