function test_umbrella()
%TEST_UMBRELLA  Tests the umbrella package. It stops at the first error.
%   Run build.m first.
  addpath(fileparts(mfilename('fullpath')));

  % A shape, then the lowest and the highest corner of the space it fills.
  c = [3 -7 11];
  outline = [3 -7; 8 -6.5; 6 -5.5; 7.5 -2; 5 -4; 2 -3];
  square = [0 0; 4 0; 4 4; 0 4];
  hole = [1 1; 2 1; 2 3; 1 3];
  box = [3 -7 11; 8 -7 11; 8 -5 11; 3 -5 11; 3 -7 12; 8 -7 12; 8 -5 12; 3 -5 12];
  box_faces = [1 2 3 4; 5 6 7 8; 1 2 6 5; 2 3 7 6; 3 4 8 7; 4 1 5 8];
  cases = {
    umbrella.Disk(2.5, c(1:2)), [0.5 -9.5], [5.5 -4.5]
    umbrella.Rectangle([5 0.8], c(1:2)), [0.5 -7.4], [5.5 -6.6]
    umbrella.Triangle([3 -7], [8 -6], [4 -4.5]), [3 -7], [8 -4.5]
    umbrella.Polygon(outline), [2 -7], [8 -2]
    umbrella.Polygon(square, {hole, [3 1; 3.5 1; 3 2]}), [0 0], [4 4]
    umbrella.Mesh(box, box_faces), [3 -7 11], [8 -5 12]
    umbrella.ConvexHull(box), [3 -7 11], [8 -5 12]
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

  % The holes are empty, and their outlines are part of the surface.
  frame = umbrella.Polygon(square, {hole});
  in_box = @(p, low, high) all(p > repmat(low, size(p, 1), 1) & p < repmat(high, size(p, 1), 1), 2);
  assert(~any(in_box(umbrella.sample_interior(frame, 50000, 1), [1 1], [2 3])));
  on_hole = in_box(umbrella.sample_surface(frame, 50000, 1), [0.5 0.5], [2.5 3.5]);
  assert(abs(mean(on_hole) - 6 / 22) < 0.01);
  assert(isequal(umbrella.Polygon(square), umbrella.Polygon(square, {})));

  % All the ways to give the same faces.
  triangles = [box_faces(:, 1:3); box_faces(:, [1 3 4])];
  mesh = umbrella.Mesh(box, triangles);
  assert(isequal(mesh, umbrella.Mesh(box, int32(triangles))));
  assert(isequal(mesh, umbrella.Mesh(box, num2cell(triangles, 2))));
  assert(isequal(mesh, umbrella.Mesh(box, [triangles, NaN(12, 2)])));
  % Faces with 3, 4 and 5 vertices: a house.
  house = [0 0 0; 2 0 0; 2 0 1; 1 0 2; 0 0 1; 0 3 0; 2 3 0; 2 3 1; 1 3 2; 0 3 1];
  house_faces = {1:5, 6:10, [1 2 7 6], [2 3 8 7], [3 4 9 8], [4; 5; 10; 9], [5 1 6], [5 6 10]};
  padded = [1:5; 6:10; 1 2 7 6 NaN; 2 3 8 7 NaN; 3 4 9 8 NaN; 4 5 10 9 NaN; ...
    5 1 6 NaN NaN; 5 6 10 NaN NaN];
  assert(isequal(umbrella.Mesh(house, house_faces), umbrella.Mesh(house, padded)));

  % A mesh that is not closed has only a surface. Vertices count from 1.
  open_box = umbrella.Mesh(box, box_faces([1 3:6], :));
  assert(isequal(size(umbrella.sample_surface(open_box, 10)), [10 3]));

  % Only the last shapes stay ready. The others are prepared again.
  many = cell(1, 10);
  expected = cell(1, 10);
  for i = 1:10
    many{i} = umbrella.Mesh(box * i, box_faces);
    expected{i} = umbrella.sample_interior(many{i}, 10, 1);
  end
  for i = [1:10, 10:-1:1, 3, 3]
    assert(isequal(expected{i}, umbrella.sample_interior(many{i}, 10, 1)));
  end

  % A shape is normal data, so it can be saved.
  file = [tempname() '.mat'];
  save(file, 'mesh');
  loaded = load(file);
  delete(file);
  assert(isequal(umbrella.sample_interior(mesh, 10, 1), umbrella.sample_interior(loaded.mesh, 10, 1)));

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

  fails(@() umbrella.Polygon(), 'vertices must be a matrix');
  fails(@() umbrella.Polygon(square, hole), 'holes must be a cell array');
  fails(@() umbrella.Polygon(square, {1:4}), 'each hole must be a matrix of numbers with 2 columns');
  fails(@() umbrella.Polygon(square, {hole(1:2, :)}), 'at least 3');
  fails(@() umbrella.Polygon(square, {hole + 9}), 'inside');
  fails(@() umbrella.Polygon(square, {hole, hole}), 'overlap');
  fails(@() umbrella.Polygon(square, {hole * NaN}), 'finite');

  fails(@() umbrella.sample_interior(open_box, 1), 'the edge between vertices 5 and 6 ');
  fails(@() umbrella.sample_interior(open_box, 0), 'not closed');
  fails(@() umbrella.Mesh(box), 'needs vertices and faces');
  fails(@() umbrella.Mesh(square, box_faces), 'vertices must be a matrix of numbers with 3 columns');
  fails(@() umbrella.Mesh(zeros(0, 3), box_faces), 'face 1 of the mesh uses a vertex that does not exist');
  fails(@() umbrella.Mesh(box * Inf, box_faces), 'finite');
  fails(@() umbrella.Mesh(box, []), 'at least one face');
  fails(@() umbrella.Mesh(box, {}), 'at least one face');
  fails(@() umbrella.Mesh(box, {1:3, 1:2}), 'face 2 of the mesh must have at least 3 vertices');
  fails(@() umbrella.Mesh(box, {1:3, []}), 'face 2 of the mesh must have at least 3 vertices');
  fails(@() umbrella.Mesh(box, [1:3; NaN(1, 3)]), 'face 2 of the mesh must have at least 3 vertices');
  fails(@() umbrella.Mesh(box, [1:3; 1 2 9]), 'face 2 of the mesh uses a vertex that does not exist');
  fails(@() umbrella.Mesh(box, [1:3; 3:-1:1]), 'face 2 of the mesh has the same vertices');
  fails(@() umbrella.Mesh(box, {1:3, [1 2 3 8]}), 'face 2 of the mesh is not flat');
  fails(@() umbrella.Mesh(box, {1:3, [1 4 2 3]}), 'the outline of face 2 of the mesh');
  fails(@() umbrella.Mesh(box, [1 1 2]), 'area');
  for bad = [0, -1, 1.5, NaN, Inf]
    fails(@() umbrella.Mesh(box, [1:3; 1 bad 2]), 'face 2 of the mesh must have whole numbers, 1 or more');
    fails(@() umbrella.Mesh(box, {1:3, [1 bad 2]}), 'face 2 of the mesh must have whole numbers, 1 or more');
  end
  for bad = {'abc', true, {'abc'}, {{1}}, 1i, ones(2, 2, 2)}
    fails(@() umbrella.Mesh(box, bad{1}), 'faces must be a matrix of vertex numbers, or a cell array');
  end
  fails(@() umbrella.ConvexHull(), 'points must be a matrix');
  fails(@() umbrella.ConvexHull(square), 'points must be a matrix of numbers with 3 columns');
  fails(@() umbrella.ConvexHull(box(1:4, :)), 'one plane');
  fails(@() umbrella.ConvexHull(box(1:3, :)), 'at least 4');
  % A shape that someone changed by hand cannot crash the program.
  damaged = mesh;
  damaged.sizes(1) = 4;
  fails(@() umbrella.sample_interior(damaged, 1), 'wrong number of vertices in the faces');
  damaged.sizes(1) = -1;
  fails(@() umbrella.sample_interior(damaged, 1), 'must be whole numbers');
  damaged.name = 'blob';
  damaged.sizes = [];
  fails(@() umbrella.sample_interior(damaged, 1), 'unknown shape');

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
