#include <stdlib.h>
#include <string.h>

#include "mex.h"
#include "ubiquitous_umbrella.h"

/* points = umbrella_mex(name, values, on_surface, n, seed)
 * points = umbrella_mex(name, vertices, on_surface, n, seed, sizes, faces)
 *
 * The second form is for polygons, meshes and convex hulls.
 *
 * The .m files check the arguments and give the clear messages. The checks
 * here only make sure that a wrong call cannot crash the program. */

/* Polygons and meshes can be slow to prepare, so the last ones stay here. A
 * shape is found again by its content. So the user only has normal data, that
 * can be copied, saved, and sent to another process. */
#define KEPT 4

typedef struct {
  umbrella_shape *shape; /* NULL when this place is free. */
  char name[32];
  size_t counts[3]; /* The lengths of the vertices, sizes and faces. */
  double *numbers;  /* All of them, one after the other. */
  unsigned long long last_use;
} kept_shape;

static kept_shape kept[KEPT];
static unsigned long long uses = 0;

static int is_same(const kept_shape *entry, const char *name, const mxArray *parts[3]) {
  const double *numbers = entry->numbers;
  int i;
  if (entry->shape == NULL || strcmp(entry->name, name) != 0) return 0;
  for (i = 0; i < 3; i++)
    if (entry->counts[i] != mxGetNumberOfElements(parts[i])) return 0;
  for (i = 0; i < 3; i++) {
    size_t count = entry->counts[i];
    if (count > 0 && memcmp(numbers, mxGetPr(parts[i]), count * sizeof(double)) != 0) return 0;
    numbers += count;
  }
  return 1;
}

/* MATLAB frees this memory at the end of the call. */
static size_t *whole_numbers(const mxArray *array) {
  size_t count = mxGetNumberOfElements(array), i;
  const double *values = mxGetPr(array);
  size_t *numbers = (size_t *)mxMalloc((count + 1) * sizeof(size_t));
  for (i = 0; i < count; i++) {
    if (!(values[i] >= 0 && values[i] < 9007199254740992.0))
      mexErrMsgIdAndTxt("umbrella:badInput", "the sizes and faces of the shape must be whole numbers");
    numbers[i] = (size_t)values[i];
  }
  return numbers;
}

static umbrella_shape *prepare(const char *name, const mxArray *parts[3], char *text, size_t size) {
  const double *vertices = mxGetPr(parts[0]);
  size_t count = mxGetNumberOfElements(parts[0]);
  size_t size_count = mxGetNumberOfElements(parts[1]);
  size_t *sizes = whole_numbers(parts[1]);
  size_t *faces = whole_numbers(parts[2]);
  if (strcmp(name, "polygon") == 0)
    return umbrella_polygon(vertices, count / 2, sizes, size_count, text, size);
  if (strcmp(name, "mesh") == 0)
    return umbrella_mesh(vertices, count / 3, faces, mxGetNumberOfElements(parts[2]), sizes,
                         size_count, 1, text, size);
  if (strcmp(name, "convex_hull") == 0)
    return umbrella_convex_hull(vertices, count / 3, text, size);
  mexErrMsgIdAndTxt("umbrella:badInput", "unknown shape");
  return NULL;
}

/* Returns the shape. It stays valid until the next call. */
static const umbrella_shape *find_shape(const char *name, const mxArray *parts[3]) {
  kept_shape *oldest = &kept[0];
  umbrella_shape *shape;
  double *numbers;
  size_t total = 0, start = 0;
  char text[256];
  int i;

  uses++;
  for (i = 0; i < KEPT; i++) {
    if (is_same(&kept[i], name, parts)) {
      kept[i].last_use = uses;
      return kept[i].shape;
    }
    if (kept[i].last_use < oldest->last_use) oldest = &kept[i];
  }

  shape = prepare(name, parts, text, sizeof text);
  if (shape == NULL) mexErrMsgIdAndTxt("umbrella:badInput", "%s", text);
  for (i = 0; i < 3; i++) total += mxGetNumberOfElements(parts[i]);
  numbers = (double *)malloc((total + 1) * sizeof(double));
  if (numbers == NULL) {
    umbrella_shape_free(shape);
    mexErrMsgIdAndTxt("umbrella:badInput", "not enough memory");
  }

  umbrella_shape_free(oldest->shape);
  free(oldest->numbers);
  oldest->shape = shape;
  oldest->numbers = numbers;
  oldest->last_use = uses;
  strcpy(oldest->name, name);
  for (i = 0; i < 3; i++) {
    size_t count = mxGetNumberOfElements(parts[i]);
    if (count > 0) memcpy(numbers + start, mxGetPr(parts[i]), count * sizeof(double));
    oldest->counts[i] = count;
    start += count;
  }
  return shape;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
  char name[32], text[256];
  const umbrella_shape *shape = NULL;
  size_t dimensions;
  double n, seed;
  int i, on_surface, failed;

  (void)nlhs;
  if (nrhs != 5 && nrhs != 7) mexErrMsgIdAndTxt("umbrella:badInput", "wrong number of arguments");
  for (i = 1; i < nrhs; i++)
    if (!mxIsDouble(prhs[i]) || mxIsComplex(prhs[i]) || mxIsSparse(prhs[i]) ||
        (i > 1 && i < 5 && mxIsEmpty(prhs[i])))
      mexErrMsgIdAndTxt("umbrella:badInput", "the values of the shape must be numbers");
  if (!mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name))
    mexErrMsgIdAndTxt("umbrella:badInput", "unknown shape");
  on_surface = mxGetScalar(prhs[2]) != 0;
  n = mxGetScalar(prhs[3]);
  seed = mxGetScalar(prhs[4]);
  if (!(n >= 0 && n < 9007199254740992.0 && seed >= 0 && seed < 9007199254740992.0))
    mexErrMsgIdAndTxt("umbrella:badInput", "wrong number of points, or wrong seed");

  /* The library keeps its threads. "clear all" must not unload their code. */
  if (!mexIsLocked()) mexLock();

  if (nrhs == 7) {
    const mxArray *parts[3];
    parts[0] = prhs[1];
    parts[1] = prhs[5];
    parts[2] = prhs[6];
    shape = find_shape(name, parts);
    dimensions = umbrella_shape_dimensions(shape);
  } else {
    dimensions = umbrella_dimensions(name);
    if (dimensions == 0) mexErrMsgIdAndTxt("umbrella:badInput", "unknown shape");
  }

  plhs[0] = mxCreateUninitNumericMatrix((mwSize)n, dimensions, mxDOUBLE_CLASS, mxREAL);
  if (shape != NULL)
    failed = umbrella_shape_sample(shape, on_surface, (uint64_t)seed, (size_t)n, mxGetPr(plhs[0]),
                                   text, sizeof text);
  else
    failed = umbrella_sample(name, mxGetPr(prhs[1]), mxGetNumberOfElements(prhs[1]), on_surface,
                             (uint64_t)seed, (size_t)n, mxGetPr(plhs[0]), text, sizeof text);
  if (failed) mexErrMsgIdAndTxt("umbrella:badInput", "%s", text);
}
