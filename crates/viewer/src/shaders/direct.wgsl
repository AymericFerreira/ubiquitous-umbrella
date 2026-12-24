// Makes points and counts them at once, so they never go to memory.
// It needs the code of ubiquitous_umbrella_gpu::embed and count.wgsl.

@compute @workgroup_size(WORKGROUP)
fn main(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) local: u32) {
    let first = ((group.y * ROW + group.x) * WORKGROUP + local) * POINTS;
    if first >= params.count {
        return;
    }
    start(first);
    // Make all 8 first. Making and counting in turn takes 2 to 4 times longer.
    var made: array<vec3f, POINTS>;
    for (var i = 0u; i < POINTS; i++) {
        made[i] = point(i);
    }
    for (var i = 0u; i < POINTS; i++) {
        if first + i < params.count {
            count(made[i]);
        }
    }
}
