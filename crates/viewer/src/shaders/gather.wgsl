// Copies the counts of raster.wgsl, so the rest works like for count.wgsl.

@group(0) @binding(0) var drawn: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> counts: array<u32>;

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) pixel: vec3u) {
    let size = textureDimensions(drawn);
    if all(pixel.xy < size) {
        let count = textureLoad(drawn, pixel.xy, 0).x;
        counts[pixel.y * size.x + pixel.x] = u32(count);
    }
}
