#include <R.h>
#include <Rinternals.h>
#include "ubiquitous_umbrella.h"

SEXP umbrella_r(SEXP shape, SEXP values, SEXP surface, SEXP seed, SEXP n) {
  const char *name = CHAR(STRING_ELT(shape, 0));
  char text[256];
  SEXP out = PROTECT(allocMatrix(REALSXP, (int)asReal(n), (int)umbrella_dimensions(name)));
  int failed = umbrella_sample(name, REAL(values), XLENGTH(values), asLogical(surface),
                               (uint64_t)asReal(seed), (size_t)asReal(n), REAL(out), text, sizeof text);
  UNPROTECT(1);
  if (failed) Rf_error("%s", text);
  return out;
}
