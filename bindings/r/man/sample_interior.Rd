\name{sample_interior}
\alias{sample_interior}
\alias{sample_surface}
\title{Uniform random points in or on a shape}
\description{
  \code{sample_interior} gives points inside the shape.
  \code{sample_surface} gives points on its boundary.
  For a flat shape, the boundary is the outline.
}
\usage{
sample_interior(shape, n, seed = NULL)
sample_surface(shape, n, seed = NULL)
}
\arguments{
  \item{shape}{A shape, such as \code{\link{Sphere}()}.}
  \item{n}{The number of points. A whole number, 0 or more.}
  \item{seed}{A whole number from 0 to 2^53 - 1 that fixes the points. With
    \code{NULL}, the seed comes from the random numbers of R.}
}
\details{
  The same seed gives the same points, with any number of threads.
  On another operating system, the last digits can be a little different.

  Without a seed, you get new points each time.
  \code{\link{set.seed}} then fixes the points, like for \code{\link{runif}}.
  With a seed, the random numbers of R do not change.
}
\value{
  A matrix with one point per row. It has 2 columns in 2D, and 3 columns in 3D.
}
\seealso{\link{shapes}}
\examples{
sample_interior(Disk(), 5, seed = 42)

set.seed(1)
sample_surface(Torus(major_radius = 2, minor_radius = 0.5), 5)
}
