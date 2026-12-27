#include <limits.h>
#include <stdint.h>
#include <string.h>

#include <Rinternals.h>
#include <R_ext/Rdynload.h>

#include "ubiquitous_umbrella.h"

/* The R code checks the arguments and gives the clear messages. The checks
 * here only make sure that a wrong call cannot crash R. */
static void check_request(SEXP n, SEXP seed) {
  double rows = asReal(n), number = asReal(seed);
  if (!(rows >= 0 && rows <= INT_MAX)) errorcall(R_NilValue, "wrong number of points");
  if (!(number >= 0 && number < 9007199254740992.0)) errorcall(R_NilValue, "wrong seed");
}

static SEXP sample_points(SEXP shape, SEXP values, SEXP on_surface, SEXP n, SEXP seed) {
  const char *name = CHAR(asChar(shape));
  size_t dimensions = umbrella_dimensions(name);
  if (dimensions == 0) errorcall(R_NilValue, "unknown shape: %s", name);
  if (!isReal(values)) errorcall(R_NilValue, "the values of the shape must be numbers");
  check_request(n, seed);

  char text[256];
  int rows = (int)asReal(n);
  SEXP out = PROTECT(allocMatrix(REALSXP, rows, (int)dimensions));
  int failed = umbrella_sample(name, REAL(values), (size_t)XLENGTH(values), asLogical(on_surface) != 0,
                               (uint64_t)asReal(seed), (size_t)rows, REAL(out), text, sizeof text);
  UNPROTECT(1);
  if (failed) errorcall(R_NilValue, "%s", text);
  return out;
}

/* A polygon or a mesh is an external pointer. It also holds its input: a list
 * with the name, the vertices, the sizes and the faces. When R saves the
 * pointer and loads it again, only the input is left. Then the shape is
 * prepared again. */
static SEXP pointer_tag(void) {
  return install("umbrella_shape");
}

static void free_shape(SEXP pointer) {
  umbrella_shape_free(R_ExternalPtrAddr(pointer));
  R_ClearExternalPtr(pointer);
}

/* R frees this memory at the end of the call. */
static size_t *whole_numbers(SEXP values) {
  R_xlen_t count = XLENGTH(values);
  size_t *numbers = (size_t *)R_alloc((size_t)count, sizeof(size_t));
  for (R_xlen_t i = 0; i < count; i++) {
    double value = REAL(values)[i];
    if (!(value >= 0 && value < 9007199254740992.0) || value > (double)SIZE_MAX)
      errorcall(R_NilValue, "the sizes and faces of the shape must be whole numbers");
    numbers[i] = (size_t)value;
  }
  return numbers;
}

static void prepare(SEXP pointer) {
  SEXP input = R_ExternalPtrProtected(pointer);
  if (!isNewList(input) || XLENGTH(input) != 4) errorcall(R_NilValue, "the shape is damaged");
  for (int i = 1; i < 4; i++)
    if (!isReal(VECTOR_ELT(input, i))) errorcall(R_NilValue, "the values of the shape must be numbers");
  const char *name = CHAR(asChar(VECTOR_ELT(input, 0)));
  SEXP vertices = VECTOR_ELT(input, 1), sizes = VECTOR_ELT(input, 2), faces = VECTOR_ELT(input, 3);
  size_t count = (size_t)XLENGTH(vertices), size_count = (size_t)XLENGTH(sizes);

  /* All that can stop with an R error comes before the shape exists. */
  size_t *size_numbers = whole_numbers(sizes);
  size_t *face_numbers = whole_numbers(faces);
  R_RegisterCFinalizer(pointer, free_shape);

  char text[256];
  umbrella_shape *shape;
  if (strcmp(name, "polygon") == 0)
    shape = umbrella_polygon(REAL(vertices), count / 2, size_numbers, size_count, text, sizeof text);
  else if (strcmp(name, "mesh") == 0)
    shape = umbrella_mesh(REAL(vertices), count / 3, face_numbers, (size_t)XLENGTH(faces),
                          size_numbers, size_count, 1, text, sizeof text);
  else if (strcmp(name, "convex_hull") == 0)
    shape = umbrella_convex_hull(REAL(vertices), count / 3, text, sizeof text);
  else
    errorcall(R_NilValue, "unknown shape: %s", name);
  if (shape == NULL) errorcall(R_NilValue, "%s", text);
  R_SetExternalPtrAddr(pointer, shape);
}

static SEXP prepare_shape(SEXP input) {
  SEXP pointer = PROTECT(R_MakeExternalPtr(NULL, pointer_tag(), input));
  prepare(pointer);
  UNPROTECT(1);
  return pointer;
}

static SEXP sample_prepared(SEXP pointer, SEXP on_surface, SEXP n, SEXP seed) {
  if (TYPEOF(pointer) != EXTPTRSXP || R_ExternalPtrTag(pointer) != pointer_tag())
    errorcall(R_NilValue, "the shape is damaged");
  check_request(n, seed);
  if (R_ExternalPtrAddr(pointer) == NULL) prepare(pointer);
  const umbrella_shape *shape = R_ExternalPtrAddr(pointer);

  char text[256];
  int rows = (int)asReal(n);
  SEXP out = PROTECT(allocMatrix(REALSXP, rows, (int)umbrella_shape_dimensions(shape)));
  int failed = umbrella_shape_sample(shape, asLogical(on_surface) != 0, (uint64_t)asReal(seed),
                                     (size_t)rows, REAL(out), text, sizeof text);
  UNPROTECT(1);
  if (failed) errorcall(R_NilValue, "%s", text);
  return out;
}

static const R_CallMethodDef methods[] = {
  {"C_sample_points", (DL_FUNC)&sample_points, 5},
  {"C_prepare_shape", (DL_FUNC)&prepare_shape, 1},
  {"C_sample_prepared", (DL_FUNC)&sample_prepared, 4},
  {NULL, NULL, 0},
};

void R_init_ubiquitousumbrella(DllInfo *dll) {
  R_registerRoutines(dll, NULL, methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
  R_forceSymbols(dll, TRUE);
}
