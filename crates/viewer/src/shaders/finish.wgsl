// Adds the counts of this frame to the totals, and measures them.

@group(0) @binding(0) var<storage, read> counts: array<u32>;
// 64 bits per pixel, low half first. So build-up cannot overflow.
@group(0) @binding(1) var<storage, read_write> totals: array<vec2u>;
// Per workgroup: sum, pixels with points, largest total.
@group(0) @binding(2) var<storage, read_write> parts: array<vec4f>;
// x is 1 to keep the old totals, 0 to start again.
@group(0) @binding(3) var<uniform> keep: vec4u;

var<workgroup> measured: array<f32, WORKGROUP>;

@compute @workgroup_size(WORKGROUP)
fn main(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) local: u32) {
    let part = group.y * ROW + group.x;
    let pixel = part * WORKGROUP + local;
    var total = 0.0;
    if pixel < arrayLength(&totals) {
        let old = totals[pixel] * keep.x;
        let low = old.x + counts[pixel];
        let high = old.y + select(0u, 1u, low < old.x);
        totals[pixel] = vec2u(low, high);
        total = f32(low) + f32(high) * 4294967296.0;
    }
    measured[local] = total;
    workgroupBarrier();
    if local == 0u && part < arrayLength(&parts) {
        var sum = vec4f();
        for (var i = 0u; i < WORKGROUP; i++) {
            let one = measured[i];
            sum = vec4f(sum.x + one, sum.y + select(0.0, 1.0, one > 0.0), max(sum.z, one), 0.0);
        }
        parts[part] = sum;
    }
}
