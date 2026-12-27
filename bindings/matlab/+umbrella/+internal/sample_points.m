function points = sample_points(shape, on_surface, n, seed)
  if ~isstruct(shape) || ~isscalar(shape) || ~isfield(shape, 'name') || ~isfield(shape, 'values')
    error('umbrella:badInput', 'shape must be a shape, such as umbrella.Sphere()');
  end
  n = umbrella.internal.whole(n, 'n');
  seed = umbrella.internal.whole(seed, 'seed');
  extra = {};
  if isfield(shape, 'sizes') && isfield(shape, 'faces'), extra = {shape.sizes, shape.faces}; end
  points = umbrella.internal.umbrella_mex(shape.name, shape.values, on_surface, n, seed, extra{:});
end
