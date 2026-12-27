function shape = prepared_shape(name, values, sizes, faces)
% The compiled function keeps the last shapes of this kind ready, because they
% can be slow to prepare. It finds them by their content.
  shape = struct('name', name, 'values', values, 'sizes', sizes, 'faces', faces);
  % Making 0 points checks the shape. An open mesh has only a surface.
  umbrella.internal.sample_points(shape, 1, 0, 0);
end
