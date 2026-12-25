\name{shapes}
\alias{shapes}
\alias{Disk}
\alias{Rectangle}
\alias{Triangle}
\alias{Polygon}
\alias{Sphere}
\alias{Cuboid}
\alias{Cylinder}
\alias{Cone}
\alias{Capsule}
\alias{Ellipsoid}
\alias{Torus}
\alias{Tetrahedron}
\alias{Triangle3D}
\title{Create a shape}
\description{
  Each function creates one shape.
  Give the shape to \code{\link{sample_interior}} or
  \code{\link{sample_surface}} to get points.
}
\usage{
Disk(radius = 1, center = c(0, 0))
Rectangle(size = c(1, 1), center = c(0, 0))
Triangle(a, b, c)
Polygon(vertices)

Sphere(radius = 1, center = c(0, 0, 0))
Cuboid(size = c(1, 1, 1), center = c(0, 0, 0))
Cylinder(radius = 1, height = 1, center = c(0, 0, 0))
Cone(radius = 1, height = 1, center = c(0, 0, 0))
Capsule(radius = 1, height = 1, center = c(0, 0, 0))
Ellipsoid(radii = c(1, 1, 1), center = c(0, 0, 0))
Torus(major_radius = 1, minor_radius = 0.5, center = c(0, 0, 0))
Tetrahedron(a, b, c, d)
Triangle3D(a, b, c)
}
\arguments{
  \item{radius}{The radius. One number, greater than 0.}
  \item{center}{The center of the shape. 2 numbers in 2D, 3 numbers in 3D.}
  \item{size}{The length of the sides along each axis. 2 numbers in 2D, 3
    numbers in 3D.}
  \item{a, b, c, d}{The vertices. Each one has 2 numbers for
    \code{Triangle}, and 3 numbers for \code{Tetrahedron} and
    \code{Triangle3D}.}
  \item{vertices}{The vertices of the polygon, in order. A matrix or a data
    frame with 2 columns and one vertex per row.}
  \item{height}{The height along z. One number, greater than 0.}
  \item{radii}{The radius along each axis. 3 numbers.}
  \item{major_radius}{The distance from the center of the ring to the middle of
    the tube.}
  \item{minor_radius}{The radius of the tube. It must not be larger than
    \code{major_radius}.}
}
\details{
  \itemize{
    \item \code{Disk}: its surface is the circle.
    \item \code{Rectangle}: its sides are along the axes. Its surface is the
      outline.
    \item \code{Triangle}: its surface is the outline.
    \item \code{Polygon}: it can be convex or not, but its outline must not
      cross or touch itself. Do not repeat the first vertex at the end. Its
      surface is the outline.
    \item \code{Sphere}: its interior is the full ball.
    \item \code{Cuboid}: a box with its sides along the axes.
    \item \code{Cylinder}: its axis is along z. Its surface is the side and the
      two end disks.
    \item \code{Cone}: its axis is along z, and its tip is at the top. The
      center is at half the height. Its surface is the side and the base disk.
    \item \code{Capsule}: a cylinder along z with a half ball on each end. The
      height is the length of the cylinder part only.
    \item \code{Ellipsoid}: its axes are along x, y and z.
    \item \code{Torus}: a tube bent into a ring around the z axis. Its interior
      is the inside of the tube.
    \item \code{Tetrahedron}: its surface is its 4 faces.
    \item \code{Triangle3D}: a flat triangle in 3D space. Its interior is its
      area. Its surface is the outline.
  }
}
\value{
  An object of class \code{"umbrella_shape"}.
}
\examples{
sphere <- Sphere(radius = 2, center = c(0, 0, 1))
sample_surface(sphere, 5)

# An L shape.
corner <- Polygon(rbind(c(0, 0), c(3, 0), c(3, 1), c(1, 1), c(1, 3), c(0, 3)))
plot(sample_interior(corner, 1000), asp = 1, xlab = "x", ylab = "y")
}
