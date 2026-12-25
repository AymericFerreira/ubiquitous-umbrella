function test_umbrella()
%TEST_UMBRELLA  Tests the umbrella package. It stops at the first error.
%   Run build.m first.
  addpath(fileparts(mfilename('fullpath')));

  % A shape, then the lowest and the highest corner of the space it fills.
  c = [3 -7 11];
  outline = [3 -7; 8 -6.5; 6 -5.5; 7.5 -2; 5 -4; 2 -3];
  cases = {
    umbrella.Disk(2.5, c(1:2)), [0.5 -9.5], [5.5 -4.5]
    umbrella.Rectangle([5 0.8], c(1:2)), [0.5 -7.4], [5.5 -6.6]
    umbrella.Triangle([3 -7], [8 -6], [4 -4.5]), [3 -7], [8 -4.5]
    umbrella.Polygon(outline), [2 -7], [8 -2]
    umbrella.Sphere(2.5, c), [0.5 -9.5 8.5], [5.5 -4.5 13.5]
    umbrella.Cuboid([5 0.8 2], c), [0.5 -7.4 10], [5.5 -6.6 12]
    umbrella.Cylinder(2.5, 1.5, c), [0.5 -9.5 10.25], [5.5 -4.5 11.75]
    umbrella.Cone(0.8, 0.6, c), [2.2 -7.8 10.7], [3.8 -6.2 11.3]
    umbrella.Capsule(1, 1.5, c), [2 -8 9.25], [4 -6 12.75]
    umbrella.Ellipsoid([2.5 0.4 1], c), [0.5 -7.4 10], [5.5 -6.6 12]
    umbrella.Torus(2, 0.5, c), [0.5 -9.5 10.5], [5.5 -4.5 11.5]
    umbrella.Tetrahedron(c, [5 -5.5 11], [5 -7 12], [3 -5.5 12]), c, [5 -5.5 12]
    umbrella.Triangle3D(c, [5 -6.5 12], [3.5 -5.5 10.5]), [3 -7 10.5], [5 -5.5 12]
  };
  for i = 1:size(cases, 1)
    check_shape(@umbrella.sample_interior, cases{i, :});
    check_shape(@umbrella.sample_surface, cases{i, :});
  end

  % Inside and on the surface are not mixed up.
  distance = @(points) sqrt(sum(points.^2, 2));
  on_surface = distance(umbrella.sample_surface(umbrella.Sphere(), 1000));
  inside = distance(umbrella.sample_interior(umbrella.Sphere(), 1000));
  assert(all(abs(on_surface - 1) < 1e-12));
  assert(mean(inside < 0.99) > 0.9);

  % The default values are the same as in Python.
  assert(isequal(umbrella.Disk(), umbrella.Disk(1, [0 0])));
  assert(isequal(umbrella.Rectangle(), umbrella.Rectangle([1 1], [0 0])));
  assert(isequal(umbrella.Sphere(), umbrella.Sphere(1, [0 0 0])));
  assert(isequal(umbrella.Cuboid(), umbrella.Cuboid([1 1 1], [0 0 0])));
  assert(isequal(umbrella.Cylinder(), umbrella.Cylinder(1, 1, [0 0 0])));
  assert(isequal(umbrella.Cone(), umbrella.Cone(1, 1, [0 0 0])));
  assert(isequal(umbrella.Capsule(), umbrella.Capsule(1, 1, [0 0 0])));
  assert(isequal(umbrella.Ellipsoid(), umbrella.Ellipsoid([1 1 1], [0 0 0])));
  assert(isequal(umbrella.Torus(), umbrella.Torus(1, 0.5, [0 0 0])));
  % Other number types and columns work too.
  assert(isequal(umbrella.Sphere(int32(2), single([1; 2; 3])), umbrella.Sphere(2, [1 2 3])));

  % Without a seed, the points come from rand.
  disk = umbrella.Disk();
  rand('twister', 1); %#ok<RAND>
  first = umbrella.sample_interior(disk, 10);
  second = umbrella.sample_interior(disk, 10);
  rand('twister', 1); %#ok<RAND>
  assert(isequal(first, umbrella.sample_interior(disk, 10)));
  assert(~isequal(first, second));

  bad = {-1, 1.5, NaN, Inf, '1', true, [], [1 2], 1i, {1}};
  for i = 1:numel(bad)
    fails(@() umbrella.sample_interior(disk, bad{i}), 'n must be one whole number');
    fails(@() umbrella.sample_surface(disk, 1, bad{i}), 'seed must be one whole number');
  end
  fails(@() umbrella.sample_interior(disk, 2^53), 'n must not be larger than 9007199254740991');
  fails(@() umbrella.sample_interior(disk, 1, 2^53), 'seed must not be larger than 9007199254740991');
  fails(@() umbrella.sample_interior(disk, 1, intmax('uint64')), 'seed must not be larger');
  fails(@() umbrella.sample_interior(disk, 2^50), ''); % Not enough memory.
  last = umbrella.sample_interior(disk, 1, 2^53 - 1);
  assert(~isequal(last, umbrella.sample_interior(disk, 1, 2^53 - 2)));
  fails(@() umbrella.sample_interior(disk), 'needs a shape and a number of points');
  fails(@() umbrella.sample_interior('disk', 1), 'shape must be a shape');
  fails(@() umbrella.sample_interior(struct('name', 'blob', 'values', 1), 1), 'unknown shape');
  fails(@() umbrella.sample_interior(struct('name', 5, 'values', 1), 1), 'unknown shape');
  text_values = struct('name', 'disk', 'values', 'a');
  fails(@() umbrella.sample_interior(text_values, 1), 'must be numbers');

  fails(@() umbrella.Disk(0), 'radius must be a finite number greater than 0');
  fails(@() umbrella.Disk('1'), 'radius must be one number');
  fails(@() umbrella.Disk([1 2], 0), 'radius must be one number');
  fails(@() umbrella.Sphere(1, [0 0]), 'center must be 3 numbers');
  fails(@() umbrella.Sphere(1, [0 0 NaN]), 'center must contain only finite numbers');
  fails(@() umbrella.Rectangle([1 -1]), 'size must contain');
  fails(@() umbrella.Cylinder(1, 0), 'height must be');
  fails(@() umbrella.Ellipsoid([1 0 1]), 'radii must contain');
  fails(@() umbrella.Torus(1, 2), 'minor radius');
  fails(@() umbrella.Triangle([0 0], [1 1], [2 2]), 'one line');
  fails(@() umbrella.Triangle([0 0], [1 1]), 'needs 3 vertices');
  fails(@() umbrella.Tetrahedron([0 0 0], [1 0 0], [0 1 0], [1 1 0]), 'one plane');
  fails(@() umbrella.Polygon([0 0 1 0 0 1]), 'matrix of numbers with 2 columns');
  fails(@() umbrella.Polygon(zeros(0, 2)), 'at least 3');
  fails(@() umbrella.Polygon([0 0; 1 1; 1 0; 0 1]), 'cross');

  fprintf('All the tests of umbrella passed.\n');
end

function check_shape(sample, shape, low, high)
  points = sample(shape, 50000, 1);
  assert(isa(points, 'double'));
  assert(isequal(size(points), [50000 numel(low)]));
  assert(all(abs(min(points) - low) < 0.05));
  assert(all(abs(max(points) - high) < 0.05));
  assert(isequal(points, sample(shape, 50000, 1)));
  assert(~isequal(points, sample(shape, 50000, 2)));
  assert(isequal(size(sample(shape, 0)), [0 numel(low)]));
  assert(isequal(size(sample(shape, int32(1))), [1 numel(low)]));
end

function fails(code, message)
  found = 'no error';
  try
    code();
  catch problem
    found = problem.message;
  end
  if strcmp(found, 'no error') || isempty(strfind(found, message)) && ~isempty(message) %#ok<STREMP>
    error('expected "%s", got "%s"', message, found);
  end
end
