function x = whole(x, name)
% Checks a whole number, and makes it a double.
  if ~isnumeric(x) || ~isreal(x) || numel(x) ~= 1 || ~isfinite(x) || x < 0 || x ~= floor(x)
    error('umbrella:badInput', '%s must be one whole number, 0 or more', name);
  end
  % Above this limit, a double cannot hold every whole number.
  if x > 2^53 - 1
    error('umbrella:badInput', '%s must not be larger than 9007199254740991', name);
  end
  x = full(double(x));
end
