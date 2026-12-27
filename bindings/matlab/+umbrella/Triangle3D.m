function shape = Triangle3D(a, b, c)
%TRIANGLE3D  A flat triangle in 3D space.
%   shape = umbrella.Triangle3D(a, b, c) creates the shape.
%   Its interior is its area. Its surface is the outline.
%
%   a, b, c: the vertices, 3 numbers each.
%
%   Example:
%     shape = umbrella.Triangle3D([0 0 0], [1 0 1], [0 1 2]);
%     points = umbrella.sample_interior(shape, 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 3
    error('umbrella:badInput', 'Triangle3D needs 3 vertices');
  end
  shape = umbrella.internal.new_shape('triangle3d', {
    'a', a, 3
    'b', b, 3
    'c', c, 3
  });
end
