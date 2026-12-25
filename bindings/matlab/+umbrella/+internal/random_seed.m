function seed = random_seed()
% Takes a seed from the generator of the user, so rng or rand('twister', s) fixes it.
  seed = floor(rand() * 2^53);
end
