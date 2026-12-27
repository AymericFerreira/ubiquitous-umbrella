function shape = Polygon(vertices, holes)
%POLYGON  A polygon in 2D. It can have holes.
%   shape = umbrella.Polygon(vertices) creates the shape.
%   It can be convex or not, but its outline must not cross or touch itself.
%   Its surface is the outline.
%
%   shape = umbrella.Polygon(vertices, holes) creates a polygon with holes.
%   The holes must be inside the outline. They must not touch or overlap each
%   other, and they must not touch the outline.
%   The surface is then the outline, and the outlines of the holes.
%
%   vertices: an n x 2 matrix with one vertex per row, in order.
%       Do not repeat the first vertex at the end.
%   holes: a cell array. Each cell has the vertices of one hole, in the same
%       format.
%
%   Example:
%     corner = umbrella.Polygon([0 0; 3 0; 3 1; 1 1; 1 3; 0 3]);
%     points = umbrella.sample_interior(corner, 1000);
%     frame = umbrella.Polygon([0 0; 4 0; 4 4; 0 4], {[1 1; 3 1; 3 3; 1 3]});
%     points = umbrella.sample_interior(frame, 1000);
%
%   See also umbrella.sample_interior, umbrella.sample_surface
  if nargin < 1, vertices = []; end
  if nargin < 2, holes = {}; end
  if ~iscell(holes)
    error('umbrella:badInput', 'holes must be a cell array, with one matrix for each hole');
  end
  rings = cell(1, 1 + numel(holes));
  rings{1} = umbrella.internal.coordinates(vertices, 2, 'vertices');
  for i = 1:numel(holes)
    rings{1 + i} = umbrella.internal.coordinates(holes{i}, 2, 'each hole');
  end
  sizes = cellfun(@numel, rings) / 2;
  shape = umbrella.internal.prepared_shape('polygon', [rings{:}], sizes, []);
end
