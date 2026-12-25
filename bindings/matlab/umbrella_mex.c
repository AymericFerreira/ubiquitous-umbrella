#include "mex.h"
#include "ubiquitous_umbrella.h"

/* points = umbrella_mex(shape, values, on_surface, seed, n) */
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
  char name[32], error[256];
  if (nrhs != 5 || mxGetString(prhs[0], name, sizeof name)) mexErrMsgTxt("wrong arguments");
  size_t n = (size_t)mxGetScalar(prhs[4]);
  plhs[0] = mxCreateUninitNumericMatrix(n, umbrella_dimensions(name), mxDOUBLE_CLASS, mxREAL);
  if (umbrella_sample(name, mxGetPr(prhs[1]), mxGetNumberOfElements(prhs[1]), mxGetScalar(prhs[2]) != 0,
                      (uint64_t)mxGetScalar(prhs[3]), n, mxGetPr(plhs[0]), error, sizeof error))
    mexErrMsgTxt(error);
}
