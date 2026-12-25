function shape = Polygon(vertices)
%POLYGON  A polygon in 2D.
%   shape = umbrella.Polygon(vertices) creates the shape.
%   It can be convex or not, but its outline must not cross or touch itself.
%   Its surface is the outline.
%
%   vertices: an n x 2 matrix with one vertex per row, in order.
%       Do not repeat the first vertex at the end.
%
%   Example:
%     corner = umbrella.Polygon([0 0; 3 0; 3 1; 1 1; 1 3; 0 3]);
%     points = umbrella.sample_interior(corner, 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1 || ~isnumeric(vertices) || ~isreal(vertices) || ndims(vertices) ~= 2 ...
      || size(vertices, 2) ~= 2
    error('umbrella:badInput', 'vertices must be a matrix of numbers with 2 columns');
  end
  % The library reads one vertex after the other.
  values = double(vertices).';
  shape = umbrella.internal.new_shape('polygon', {'vertices', values, numel(values)});
end
