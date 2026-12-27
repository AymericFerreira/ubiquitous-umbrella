function shape = ConvexHull(points)
%CONVEXHULL  The smallest convex solid that holds all the points.
%   shape = umbrella.ConvexHull(points) creates the shape.
%   Give only the corners of the solid, in any order. No faces are needed.
%   Its surface is its faces.
%
%   Points inside the solid are ignored. So it cannot have inward corners,
%   holes or cavities. For such a solid, use umbrella.Mesh.
%
%   points: an n x 3 matrix with one point per row. It needs at least 4 points
%       that are not in one plane.
%
%   Example:
%     pyramid = umbrella.ConvexHull([0 0 0; 2 0 0; 2 2 0; 0 2 0; 1 1 3]);
%     points = umbrella.sample_interior(pyramid, 1000);
%
%   See also umbrella.Mesh, umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, points = []; end
  points = umbrella.internal.coordinates(points, 3, 'points');
  shape = umbrella.internal.prepared_shape('convex_hull', points, [], []);
end
