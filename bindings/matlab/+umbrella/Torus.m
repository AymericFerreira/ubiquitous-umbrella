function shape = Torus(major_radius, minor_radius, center)
%TORUS  A tube bent into a ring around the z axis.
%   shape = umbrella.Torus(major_radius, minor_radius, center) creates the shape.
%   Its interior is the inside of the tube.
%
%   major_radius: from the center of the ring to the middle of the tube.
%       Default: 1.
%   minor_radius: the radius of the tube, not larger than major_radius.
%       Default: 0.5.
%   center: 3 numbers. Default: [0 0 0].
%
%   Example:
%     points = umbrella.sample_interior(umbrella.Torus(2, 0.5), 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, major_radius = 1; end
  if nargin < 2, minor_radius = 0.5; end
  if nargin < 3, center = [0 0 0]; end
  shape = umbrella.internal.new_shape('torus', {
    'major_radius', major_radius, 1
    'minor_radius', minor_radius, 1
    'center', center, 3
  });
end
