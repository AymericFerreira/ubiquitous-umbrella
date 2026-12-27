function points = sample_surface(shape, n, seed)
%SAMPLE_SURFACE  Uniform random points on the boundary of a shape.
%   points = umbrella.sample_surface(shape, n) gives n points, one per row.
%   The result has 2 columns in 2D, and 3 columns in 3D.
%   For a flat shape, the boundary is the outline.
%
%   points = umbrella.sample_surface(shape, n, seed) fixes the points.
%   The seed is a whole number from 0 to 2^53 - 1.
%   Without it, the seed comes from rand, so you get new points each time.
%   MATLAB resets rand when it starts. For new points in each session, call
%   rng('shuffle') first.
%
%   Example:
%     shape = umbrella.Torus(2, 0.5);
%     points = umbrella.sample_surface(shape, 1000, 42);
%
%   See also umbrella.sample_interior
  if nargin < 2
    error('umbrella:badInput', 'sample_surface needs a shape and a number of points');
  end
  if nargin < 3, seed = umbrella.internal.random_seed(); end
  points = umbrella.internal.sample_points(shape, 1, n, seed);
end
