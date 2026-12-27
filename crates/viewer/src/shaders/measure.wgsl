// Joins the measures of all the workgroups of finish.wgsl.

@group(0) @binding(0) var<storage, read> parts: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> summary: vec4f;

@compute @workgroup_size(1)
fn main() {
    var sum = vec4f();
    for (var i = 0u; i < arrayLength(&parts); i++) {
        let part = parts[i];
        sum = vec4f(sum.xy + part.xy, max(sum.z, part.z), 0.0);
    }
    summary = sum;
}
