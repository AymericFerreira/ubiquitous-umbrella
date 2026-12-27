function points = sample_interior(shape, n, seed)
%SAMPLE_INTERIOR  Uniform random points inside a shape.
%   points = umbrella.sample_interior(shape, n) gives n points, one per row.
%   The result has 2 columns in 2D, and 3 columns in 3D.
%
%   points = umbrella.sample_interior(shape, n, seed) fixes the points.
%   The seed is a whole number from 0 to 2^53 - 1.
%   Without it, the seed comes from rand, so you get new points each time.
%   MATLAB resets rand when it starts. For new points in each session, call
%   rng('shuffle') first.
%
%   Example:
%     shape = umbrella.Sphere(2, [0 0 1]);
%     points = umbrella.sample_interior(shape, 1000, 42);
%
%   See also umbrella.sample_surface
  if nargin < 2
    error('umbrella:badInput', 'sample_interior needs a shape and a number of points');
  end
  if nargin < 3, seed = umbrella.internal.random_seed(); end
  points = umbrella.internal.sample_points(shape, 0, n, seed);
end
