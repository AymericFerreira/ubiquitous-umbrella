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
\alias{Mesh}
\alias{ConvexHull}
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
Polygon(vertices, holes = NULL)

Sphere(radius = 1, center = c(0, 0, 0))
Cuboid(size = c(1, 1, 1), center = c(0, 0, 0))
Cylinder(radius = 1, height = 1, center = c(0, 0, 0))
Cone(radius = 1, height = 1, center = c(0, 0, 0))
Capsule(radius = 1, height = 1, center = c(0, 0, 0))
Ellipsoid(radii = c(1, 1, 1), center = c(0, 0, 0))
Torus(major_radius = 1, minor_radius = 0.5, center = c(0, 0, 0))
Tetrahedron(a, b, c, d)
Triangle3D(a, b, c)
Mesh(vertices, faces)
ConvexHull(points)
}
\arguments{
  \item{radius}{The radius. One number, greater than 0.}
  \item{center}{The center of the shape. 2 numbers in 2D, 3 numbers in 3D.}
  \item{size}{The length of the sides along each axis. 2 numbers in 2D, 3
    numbers in 3D.}
  \item{a, b, c, d}{The vertices. Each one has 2 numbers for
    \code{Triangle}, and 3 numbers for \code{Tetrahedron} and
    \code{Triangle3D}.}
  \item{vertices}{A matrix or a data frame with one vertex per row. For
    \code{Polygon}, it has 2 columns, and the vertices are in order. For
    \code{Mesh}, it has 3 columns.}
  \item{holes}{A list with one matrix for each hole, in the same format as
    \code{vertices}. \code{NULL} means no holes.}
  \item{faces}{The vertex numbers of each face, in order around the face.
    \strong{The first vertex is number 1}. Give a matrix with one face per row,
    or a list with one vector for each face. The faces in a list can have
    different lengths. In a matrix, a shorter face has \code{NA} at the end of
    its row.}
  \item{points}{A matrix or a data frame with 3 columns and one point per row.
    It needs at least 4 points that are not in one plane.}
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
      cross or touch itself. Do not repeat the first vertex at the end. The
      holes must be inside the outline. They must not touch or overlap each
      other, and they must not touch the outline. Its surface is the outline,
      and the outlines of the holes.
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
    \item \code{Mesh}: a shape in 3D made of flat faces. Its surface is the
      faces.
    \item \code{ConvexHull}: the smallest convex solid that holds all the
      points. Points inside the solid are ignored. So it cannot have inward
      corners, holes or cavities. For such a solid, use \code{Mesh}.
  }
}
\section{Meshes}{
  The interior exists only when the mesh is closed: each edge belongs to 2
  faces, or to another even number of faces. Otherwise
  \code{sample_interior} gives an error. \code{sample_surface} always works.

  Each face must be flat. The direction of the faces does not matter. A closed
  surface inside another one makes a cavity. Parts must not overlap, and the
  mesh must not cross itself. This is not checked, and the common space then
  counts as outside.

  In Python, the faces count the vertices from 0. Here they count from 1, and
  so do the errors.

  A large mesh takes time to create, but then sampling is fast. So create it
  once, and use it many times. A mesh or a polygon can be saved, or sent to
  another R process. It is prepared again at its first use there.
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

# A square with a hole.
frame <- Polygon(rbind(c(0, 0), c(4, 0), c(4, 4), c(0, 4)),
                 holes = list(rbind(c(1, 1), c(3, 1), c(3, 3), c(1, 3))))
sample_interior(frame, 5)

# A pyramid with a square base.
corners <- rbind(c(0, 0, 0), c(2, 0, 0), c(2, 2, 0), c(0, 2, 0), c(1, 1, 3))
faces <- list(1:4, c(1, 2, 5), c(2, 3, 5), c(3, 4, 5), c(4, 1, 5))
sample_interior(Mesh(corners, faces), 5)
sample_interior(ConvexHull(corners), 5)
}
