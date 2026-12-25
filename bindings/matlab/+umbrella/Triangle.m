function shape = Triangle(a, b, c)
%TRIANGLE  A triangle in 2D.
%   shape = umbrella.Triangle(a, b, c) creates the shape.
%   Its surface is the outline.
%
%   a, b, c: the vertices, 2 numbers each.
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Triangle([0 0], [3 0], [1 2]), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 3
    error('umbrella:badInput', 'Triangle needs 3 vertices');
  end
  shape = umbrella.internal.new_shape('triangle', {
    'a', a, 2
    'b', b, 2
    'c', c, 2
  });
end
