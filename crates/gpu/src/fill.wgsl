// Writes the points of points.wgsl to a buffer. The Rust code adds:
// - ROW: workgroups in one row of a dispatch
// - WORKGROUP: invocations in one workgroup

// Plain f32, because an array of vec3f has a hole after each point.
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(WORKGROUP)
fn main(
    @builtin(workgroup_id) group: vec3u,
    @builtin(local_invocation_index) local: u32,
) {
    let first = ((group.y * ROW + group.x) * WORKGROUP + local) * POINTS;
    if first >= params.count {
        return;
    }
    start(first);
    for (var i = 0u; i < POINTS; i++) {
        let index = first + i;
        if index >= params.count {
            return;
        }
        let p = point(i);
        for (var axis = 0u; axis < DIM; axis++) {
            out[index * DIM + axis] = p[axis];
        }
    }
}
