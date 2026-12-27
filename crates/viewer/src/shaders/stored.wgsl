// Counts the points of a buffer. It needs count.wgsl and the constant DIM.

@group(0) @binding(0) var<storage, read> points: array<f32>;

@compute @workgroup_size(WORKGROUP)
fn main(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) local: u32) {
    let i = (group.y * ROW + group.x) * WORKGROUP + local;
    if i >= arrayLength(&points) / DIM {
        return;
    }
    var place = vec3f(points[i * DIM], points[i * DIM + 1u], 0.0);
    if DIM == 3u {
        place.z = points[i * DIM + 2u];
    }
    count(place);
}
