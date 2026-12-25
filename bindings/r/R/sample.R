sample_interior <- function(shape, n, seed = NULL) {
  sample_points(shape, FALSE, n, seed)
}

sample_surface <- function(shape, n, seed = NULL) {
  sample_points(shape, TRUE, n, seed)
}

sample_points <- function(shape, on_surface, n, seed) {
  if (!inherits(shape, "umbrella_shape")) {
    stop("shape must be a shape, such as Sphere()", call. = FALSE)
  }
  # R stores the number of rows of a matrix as an integer.
  n <- whole(n, "n", .Machine$integer.max)
  # Above this limit, a double cannot hold every whole number.
  seed <- if (is.null(seed)) random_seed() else whole(seed, "seed", 2^53 - 1)
  if (!is.null(shape$prepared)) {
    return(.Call(C_sample_prepared, shape$prepared, on_surface, n, seed))
  }
  .Call(C_sample_points, shape$name, shape$values, on_surface, n, seed)
}

# One number of runif() has only 32 random bits, so this takes two.
random_seed <- function() {
  parts <- floor(runif(2) * c(2^21, 2^32))
  parts[1] * 2^32 + parts[2]
}

whole <- function(x, name, limit) {
  if (!is.numeric(x) || length(x) != 1 || !is.finite(x) || x < 0 || x != floor(x)) {
    stop(name, " must be one whole number, 0 or more", call. = FALSE)
  }
  if (x > limit) {
    stop(name, " must not be larger than ", sprintf("%.0f", limit), call. = FALSE)
  }
  as.double(x)
}
