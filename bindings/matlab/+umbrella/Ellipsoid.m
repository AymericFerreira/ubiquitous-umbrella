function shape = Ellipsoid(radii, center)
%ELLIPSOID  An ellipsoid in 3D, with its axes along x, y and z.
%   shape = umbrella.Ellipsoid(radii, center) creates the shape.
%   Its interior is the full volume.
%
%   radii: the radius along x, y and z. Default: [1 1 1].
%   center: 3 numbers. Default: [0 0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Ellipsoid([4 1 1]), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, radii = [1 1 1]; end
  if nargin < 2, center = [0 0 0]; end
  shape = umbrella.internal.new_shape('ellipsoid', {
    'radii', radii, 3
    'center', center, 3
  });
end
