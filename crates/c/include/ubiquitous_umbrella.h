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

#ifdef __cplusplus
}
#endif

#endif
