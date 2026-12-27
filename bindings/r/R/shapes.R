Disk <- function(radius = 1, center = c(0, 0)) {
  new_shape("disk", numbers(radius, 1), numbers(center, 2))
}

Rectangle <- function(size = c(1, 1), center = c(0, 0)) {
  new_shape("rectangle", numbers(size, 2), numbers(center, 2))
}

Triangle <- function(a, b, c) {
  new_shape("triangle", numbers(a, 2), numbers(b, 2), numbers(c, 2))
}

Polygon <- function(vertices, holes = NULL) {
  if (!is.null(holes) && (!is.list(holes) || is.data.frame(holes))) {
    stop("holes must be a list, with one matrix for each hole", call. = FALSE)
  }
  outline <- coordinates(vertices, 2, "vertices")
  holes <- lapply(holes, coordinates, 2, "each hole")
  rings <- c(list(outline), unname(holes))
  prepared_shape("polygon", unlist(rings), sizes = lengths(rings) / 2)
}

Mesh <- function(vertices, faces) {
  vertices <- coordinates(vertices, 3, "vertices")
  faces <- face_list(faces)
  prepared_shape("mesh", vertices, faces$sizes, faces$numbers)
}

ConvexHull <- function(points) {
  prepared_shape("convex_hull", coordinates(points, 3, "points"))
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

# These shapes can be slow to prepare, so the library keeps them ready.
prepared_shape <- function(name, vertices, sizes = double(), faces = double()) {
  input <- list(name, vertices, as.double(sizes), as.double(faces))
  structure(list(name = name, prepared = .Call(C_prepare_shape, input)), class = "umbrella_shape")
}

# The library reads one vertex after the other.
coordinates <- function(x, count, name) {
  if (is.data.frame(x)) x <- as.matrix(x)
  if (!is.matrix(x) || !is.numeric(x) || ncol(x) != count) {
    stop(name, " must be a matrix of numbers with ", count, " columns", call. = FALSE)
  }
  as.double(t(x))
}

# Returns the number of vertices of each face, and all the vertex numbers.
face_list <- function(faces) {
  if (is.data.frame(faces)) faces <- as.matrix(faces)
  if (is.matrix(faces) && is.numeric(faces)) {
    # NA at the end of a row means that the face has fewer vertices.
    sizes <- rowSums(!is.na(faces))
    rows <- t(faces)
    numbers <- as.double(rows[row(rows) <= rep(sizes, each = ncol(faces))])
  } else if (is.list(faces) && all(vapply(faces, is.numeric, NA))) {
    sizes <- lengths(faces)
    numbers <- as.double(unlist(faces))
  } else {
    stop("faces must be a matrix of vertex numbers, or a list of them", call. = FALSE)
  }
  wrong <- !is.finite(numbers) | numbers < 1 | numbers != floor(numbers)
  if (any(wrong)) {
    face <- rep(seq_along(sizes), sizes)[which(wrong)[1]]
    stop("face ", face, " of the mesh must have whole numbers, 1 or more: the first vertex is 1",
         call. = FALSE)
  }
  list(sizes = sizes, numbers = numbers)
}
