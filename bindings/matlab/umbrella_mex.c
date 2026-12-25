#include "mex.h"
#include "ubiquitous_umbrella.h"

/* points = umbrella_mex(name, values, on_surface, n, seed)
 *
 * The .m files check the arguments and give the clear messages. The checks
 * here only make sure that a wrong call cannot crash the program. */
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
  char name[32], text[256];
  size_t dimensions;
  double n, seed;
  int i;

  (void)nlhs;
  if (nrhs != 5) mexErrMsgIdAndTxt("umbrella:badInput", "wrong number of arguments");
  for (i = 1; i < 5; i++)
    if (!mxIsDouble(prhs[i]) || mxIsComplex(prhs[i]) || mxIsSparse(prhs[i]) ||
        (i > 1 && mxIsEmpty(prhs[i])))
      mexErrMsgIdAndTxt("umbrella:badInput", "the values of the shape must be numbers");
  if (!mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name))
    mexErrMsgIdAndTxt("umbrella:badInput", "unknown shape");
  dimensions = umbrella_dimensions(name);
  if (dimensions == 0)
    mexErrMsgIdAndTxt("umbrella:badInput", "unknown shape");
  n = mxGetScalar(prhs[3]);
  seed = mxGetScalar(prhs[4]);
  if (!(n >= 0 && n < 9007199254740992.0 && seed >= 0 && seed < 9007199254740992.0))
    mexErrMsgIdAndTxt("umbrella:badInput", "wrong number of points, or wrong seed");

  /* The library keeps its threads. "clear all" must not unload their code. */
  if (!mexIsLocked()) mexLock();

  plhs[0] = mxCreateUninitNumericMatrix((mwSize)n, dimensions, mxDOUBLE_CLASS, mxREAL);
  if (umbrella_sample(name, mxGetPr(prhs[1]), mxGetNumberOfElements(prhs[1]),
                      mxGetScalar(prhs[2]) != 0, (uint64_t)seed, (size_t)n, mxGetPr(plhs[0]),
                      text, sizeof text))
    mexErrMsgIdAndTxt("umbrella:badInput", "%s", text);
}
