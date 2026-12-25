function shape = Capsule(radius, height, center)
%CAPSULE  A cylinder along z with a half ball on each end.
%   shape = umbrella.Capsule(radius, height, center) creates the shape.
%   The total length is height + 2 * radius.
%   The center is in the middle.
%
%   radius: one number, greater than 0. Default: 1.
%   height: the length of the cylinder part only. Default: 1.
%   center: 3 numbers. Default: [0 0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Capsule(1, 2), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, radius = 1; end
  if nargin < 2, height = 1; end
  if nargin < 3, center = [0 0 0]; end
  shape = umbrella.internal.new_shape('capsule', {
    'radius', radius, 1
    'height', height, 1
    'center', center, 3
  });
end
