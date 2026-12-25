function shape = Tetrahedron(a, b, c, d)
%TETRAHEDRON  A tetrahedron in 3D.
%   shape = umbrella.Tetrahedron(a, b, c, d) creates the shape.
%   Its surface is its 4 faces.
%
%   a, b, c, d: the vertices, 3 numbers each.
%
%   Example:
%     shape = umbrella.Tetrahedron([0 0 0], [1 0 0], [0 1 0], [0 0 1]);
%     points = umbrella.sample_interior(shape, 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 4
    error('umbrella:badInput', 'Tetrahedron needs 4 vertices');
  end
  shape = umbrella.internal.new_shape('tetrahedron', {
    'a', a, 3
    'b', b, 3
    'c', c, 3
    'd', d, 3
  });
end
