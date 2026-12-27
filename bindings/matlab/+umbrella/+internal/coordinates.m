function values = coordinates(x, count, name)
% Checks a matrix with one vertex per row, and puts its numbers in one row.
  if ~isnumeric(x) || ~isreal(x) || ndims(x) ~= 2 || size(x, 2) ~= count
    error('umbrella:badInput', '%s must be a matrix of numbers with %d columns', name, count);
  end
  % The library reads one vertex after the other.
  values = reshape(full(double(x)).', 1, []);
end
