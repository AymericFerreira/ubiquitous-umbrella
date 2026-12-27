function shape = new_shape(name, inputs)
% Each row of inputs has a name, a value, and how many numbers it needs.
  values = [];
  for i = 1:size(inputs, 1)
    [argument, value, count] = inputs{i, :};
    if ~isnumeric(value) || ~isreal(value) || numel(value) ~= count
      if count == 1
        error('umbrella:badInput', '%s must be one number', argument);
      end
      error('umbrella:badInput', '%s must be %d numbers', argument, count);
    end
    values = [values, reshape(full(double(value)), 1, [])]; %#ok<AGROW>
  end
  shape = struct('name', name, 'values', values);
  % Making 0 points checks the shape, so a wrong shape stops here.
  umbrella.internal.sample_points(shape, 0, 0, 0);
end
