#include <limits.h>

#include <Rinternals.h>
#include <R_ext/Rdynload.h>

#include "ubiquitous_umbrella.h"

/* The R code checks the arguments and gives the clear messages. The checks
 * here only make sure that a wrong call cannot crash R. */
static SEXP sample_points(SEXP shape, SEXP values, SEXP on_surface, SEXP n, SEXP seed) {
  const char *name = CHAR(asChar(shape));
  size_t dimensions = umbrella_dimensions(name);
  double rows = asReal(n), number = asReal(seed);
  if (dimensions == 0) errorcall(R_NilValue, "unknown shape: %s", name);
  if (!isReal(values)) errorcall(R_NilValue, "the values of the shape must be numbers");
  if (!(rows >= 0 && rows <= INT_MAX)) errorcall(R_NilValue, "wrong number of points");
  if (!(number >= 0 && number < 9007199254740992.0)) errorcall(R_NilValue, "wrong seed");

  char text[256];
  SEXP out = PROTECT(allocMatrix(REALSXP, (int)rows, (int)dimensions));
  int failed = umbrella_sample(name, REAL(values), (size_t)XLENGTH(values), asLogical(on_surface) != 0,
                               (uint64_t)number, (size_t)rows, REAL(out), text, sizeof text);
  UNPROTECT(1);
  if (failed) errorcall(R_NilValue, "%s", text);
  return out;
}

static const R_CallMethodDef methods[] = {
  {"C_sample_points", (DL_FUNC)&sample_points, 5},
  {NULL, NULL, 0},
};

void R_init_ubiquitousumbrella(DllInfo *dll) {
  R_registerRoutines(dll, NULL, methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
  R_forceSymbols(dll, TRUE);
}
