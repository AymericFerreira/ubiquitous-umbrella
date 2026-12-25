function shape = Cylinder(radius, height, center)
%CYLINDER  A cylinder in 3D, with its axis along z.
%   shape = umbrella.Cylinder(radius, height, center) creates the shape.
%   Its center is at half its height.
%   Its surface is the side and the two end disks.
%
%   radius: one number, greater than 0. Default: 1.
%   height: the length along z. Default: 1.
%   center: 3 numbers. Default: [0 0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Cylinder(1, 2), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, radius = 1; end
  if nargin < 2, height = 1; end
  if nargin < 3, center = [0 0 0]; end
  shape = umbrella.internal.new_shape('cylinder', {
    'radius', radius, 1
    'height', height, 1
    'center', center, 3
  });
end
