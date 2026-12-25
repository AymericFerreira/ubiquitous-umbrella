function shape = Sphere(radius, center)
%SPHERE  A sphere in 3D.
%   shape = umbrella.Sphere(radius, center) creates the shape.
%   Its interior is the full ball.
%
%   radius: one number, greater than 0. Default: 1.
%   center: 3 numbers. Default: [0 0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Sphere(2, [0 0 1]), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, radius = 1; end
  if nargin < 2, center = [0 0 0]; end
  shape = umbrella.internal.new_shape('sphere', {
    'radius', radius, 1
    'center', center, 3
  });
end
