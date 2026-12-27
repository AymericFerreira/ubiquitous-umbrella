function build()
%BUILD  Builds the compiled part of umbrella, for MATLAB or Octave.
%   It needs Rust 1.88 or newer, and a C compiler that mex can use.
  here = fileparts(mfilename('fullpath'));
  root = fullfile(here, '..', '..');
  target = fullfile(root, 'target');
  is_octave = exist('OCTAVE_VERSION', 'builtin') ~= 0;

  options = '';
  library = fullfile(target, 'release', 'libubiquitous_umbrella_c.a');
  system_libraries = {'-lpthread', '-ldl', '-lm'};
  if ispc && is_octave
    % Octave for Windows has the GCC compiler.
    options = ' --target x86_64-pc-windows-gnu';
    library = fullfile(target, 'x86_64-pc-windows-gnu', 'release', 'libubiquitous_umbrella_c.a');
    system_libraries = {'-lws2_32', '-luserenv', '-lbcrypt', '-lntdll', '-ladvapi32', '-lsynchronization'};
  elseif ispc
    % MATLAB with the Microsoft compiler.
    library = fullfile(target, 'release', 'ubiquitous_umbrella_c.lib');
    system_libraries = {['LINKLIBS=$LINKLIBS' ...
      ' ws2_32.lib userenv.lib bcrypt.lib ntdll.lib advapi32.lib synchronization.lib']};
  end

  command = sprintf(['cargo rustc --release --locked --lib --crate-type staticlib' ...
    ' --manifest-path "%s" --target-dir "%s"%s'], ...
    fullfile(root, 'crates', 'c', 'Cargo.toml'), target, options);
  if system(command) ~= 0
    error('umbrella:build', 'cargo failed. Install Rust from https://rustup.rs');
  end

  folder = fullfile(here, '+umbrella', '+internal');
  if is_octave
    output = {'-o', fullfile(folder, 'umbrella_mex.mex')};
  else
    output = {'-outdir', folder, '-output', 'umbrella_mex'};
  end
  include = ['-I' fullfile(root, 'crates', 'c', 'include')];
  mex(include, output{:}, fullfile(here, 'umbrella_mex.c'), library, system_libraries{:});
  fprintf('umbrella is built. Add this folder to the path: %s\n', here);
end
