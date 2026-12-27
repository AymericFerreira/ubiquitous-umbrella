function shape = Rectangle(size, center)
%RECTANGLE  A rectangle in 2D, with sides along the axes.
%   shape = umbrella.Rectangle(size, center) creates the shape.
%   Its surface is the outline.
%
%   size: the length along x and y. Default: [1 1].
%   center: 2 numbers. Default: [0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Rectangle([3 1]), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, size = [1 1]; end
  if nargin < 2, center = [0 0]; end
  shape = umbrella.internal.new_shape('rectangle', {
    'size', size, 2
    'center', center, 2
  });
end
