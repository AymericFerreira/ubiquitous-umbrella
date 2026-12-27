function shape = Disk(radius, center)
%DISK  A disk in 2D.
%   shape = umbrella.Disk(radius, center) creates the shape.
%   Its surface is the circle.
%
%   radius: one number, greater than 0. Default: 1.
%   center: 2 numbers. Default: [0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Disk(2, [1 0]), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, radius = 1; end
  if nargin < 2, center = [0 0]; end
  shape = umbrella.internal.new_shape('disk', {
    'radius', radius, 1
    'center', center, 2
  });
end
