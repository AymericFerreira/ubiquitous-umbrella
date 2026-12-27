function shape = Mesh(vertices, faces)
%MESH  A shape in 3D made of flat faces.
%   shape = umbrella.Mesh(vertices, faces) creates the shape.
%   Its surface is the faces.
%
%   vertices: an n x 3 matrix with one vertex per row.
%   faces: the vertex numbers of each face, in order around the face.
%       The first vertex is number 1, like in patch and triangulation.
%       Give an m x 3 matrix with one face per row. With more columns, the
%       faces have more vertices. A face with fewer vertices than columns has
%       NaN at the end of its row, like in patch.
%       A cell array with one list of numbers for each face works too.
%
%   The interior exists only when the mesh is closed: each edge belongs to 2
%   faces, or to another even number of faces. Otherwise sample_interior gives
%   an error. sample_surface always works.
%
%   Each face must be flat. The direction of the faces does not matter.
%   A closed surface inside another one makes a cavity.
%   Parts must not overlap, and the mesh must not cross itself. This is not
%   checked, and the common space then counts as outside.
%
%   The errors count the vertices and the faces from 1.
%
%   Example:
%     vertices = [0 0 0; 2 0 0; 2 2 0; 0 2 0; 1 1 3];
%     faces = {[1 2 3 4], [1 2 5], [2 3 5], [3 4 5], [4 1 5]};
%     pyramid = umbrella.Mesh(vertices, faces);
%     points = umbrella.sample_interior(pyramid, 1000);
%
%   See also umbrella.ConvexHull, umbrella.sample_interior, umbrella.sample_surface
  if nargin < 2
    error('umbrella:badInput', 'Mesh needs vertices and faces');
  end
  vertices = umbrella.internal.coordinates(vertices, 3, 'vertices');
  [numbers, sizes] = umbrella.internal.face_list(faces);
  shape = umbrella.internal.prepared_shape('mesh', vertices, sizes, numbers);
end
