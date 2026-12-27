function [numbers, sizes] = face_list(faces)
% Returns all the vertex numbers in one row, and the number of vertices of each face.
  if iscell(faces) && all(cellfun(@(face) isnumeric(face) && isreal(face), faces(:)))
    sizes = reshape(cellfun(@numel, faces), 1, []);
    rows = cellfun(@(face) reshape(full(double(face)), 1, []), faces, 'UniformOutput', false);
    numbers = [zeros(1, 0), rows{:}];
  elseif isnumeric(faces) && isreal(faces) && ndims(faces) == 2
    % NaN at the end of a row means that the face has fewer vertices.
    columns = full(double(faces)).';
    sizes = sum(~isnan(columns), 1);
    place = repmat((1:size(columns, 1)).', 1, size(columns, 2));
    given = place <= repmat(sizes, size(columns, 1), 1);
    numbers = reshape(columns(given), 1, []);
  else
    error('umbrella:badInput', ...
      'faces must be a matrix of vertex numbers, or a cell array with one list for each face');
  end
  wrong = find(~(numbers >= 1 & numbers < 2^53 & numbers == floor(numbers)), 1);
  if ~isempty(wrong)
    face = find(cumsum(sizes) >= wrong, 1);
    error('umbrella:badInput', ...
      'face %d of the mesh must have whole numbers, 1 or more: the first vertex is 1', face);
  end
end
