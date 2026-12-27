/* Uniform random points in and on geometric shapes. */
#ifndef UBIQUITOUS_UMBRELLA_H
#define UBIQUITOUS_UMBRELLA_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Returns the number of coordinates of a point, 2 or 3. Returns 0 for an
 * unknown shape. */
size_t umbrella_dimensions(const char *shape);

/* Writes n points in `out`: first all the x, then all the y, then all the z.
 * `out` must have room for n times umbrella_dimensions(shape) numbers.
 *
 * `values` describes the shape, one number after the other:
 *   disk         radius, center (2)
 *   rectangle    size (2), center (2)
 *   triangle     3 vertices (6)
 *   polygon      3 or more vertices (2 each)
 *   sphere       radius, center (3)
 *   cuboid       size (3), center (3)
 *   cylinder     radius, height, center (3)
 *   cone         radius, height, center (3)
 *   capsule      radius, height, center (3)
 *   ellipsoid    radii (3), center (3)
 *   torus        major radius, minor radius, center (3)
 *   tetrahedron  4 vertices (12)
 *   triangle3d   3 vertices (9)
 *
 * With `on_surface` different from 0, the points are on the boundary.
 *
 * Returns 0 when it worked. Otherwise it returns 1, and writes a text in
 * `error`, which has room for `error_size` characters. */
int umbrella_sample(const char *shape, const double *values, size_t value_count,
                    int on_surface, uint64_t seed, size_t n, double *out,
                    char *error, size_t error_size);

/* A polygon with holes, or a mesh. Preparing it can be slow, so it is done
 * once. Then it can be used many times, also by several threads at once.
 *
 * The three functions that create a shape make their own copy of the arrays.
 * They return NULL when it did not work, with a text in `error`. Free the
 * shape with umbrella_shape_free. */
typedef struct umbrella_shape umbrella_shape;

/* `vertices` has 2 numbers for each vertex. The vertices of the outline come
 * first, then those of each hole. `ring_sizes` has the number of vertices of
 * the outline, then of each hole. The sizes must add up to `vertex_count`. */
umbrella_shape *umbrella_polygon(const double *vertices, size_t vertex_count,
                                 const size_t *ring_sizes, size_t ring_count,
                                 char *error, size_t error_size);

/* `vertices` has 3 numbers for each vertex. `faces` has the vertex numbers of
 * the first face, then of the second face, and so on. It has `number_count`
 * numbers in total. `face_sizes` has the number of vertices of each face. The
 * sizes must add up to `number_count`.
 *
 * `first` is the number of the first vertex: 0 or 1. The errors then count the
 * vertices and the faces in the same way.
 *
 * An open mesh works too, but it has only a surface. */
umbrella_shape *umbrella_mesh(const double *vertices, size_t vertex_count,
                              const size_t *faces, size_t number_count,
                              const size_t *face_sizes, size_t face_count,
                              size_t first, char *error, size_t error_size);

/* The smallest convex solid that holds all the points. `points` has 3 numbers
 * for each point. */
umbrella_shape *umbrella_convex_hull(const double *points, size_t point_count,
                                     char *error, size_t error_size);

/* Returns the number of coordinates of a point, 2 or 3, or 0 for NULL. */
size_t umbrella_shape_dimensions(const umbrella_shape *shape);

/* Like umbrella_sample, for a shape that is already prepared. For a mesh that
 * is not closed, asking for points inside gives an error. */
int umbrella_shape_sample(const umbrella_shape *shape, int on_surface,
                          uint64_t seed, size_t n, double *out,
                          char *error, size_t error_size);

/* Frees the shape. NULL is fine. */
void umbrella_shape_free(umbrella_shape *shape);

#ifdef __cplusplus
}
#endif

#endif
