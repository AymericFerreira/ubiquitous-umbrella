function shape = Cuboid(size, center)
%CUBOID  A box in 3D, with sides along the axes.
%   shape = umbrella.Cuboid(size, center) creates the shape.
%   A cube has equal sizes.
%
%   size: the length along x, y and z. Default: [1 1 1].
%   center: 3 numbers. Default: [0 0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Cuboid([1 2 3]), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, size = [1 1 1]; end
  if nargin < 2, center = [0 0 0]; end
  shape = umbrella.internal.new_shape('cuboid', {
    'size', size, 3
    'center', center, 3
  });
end
