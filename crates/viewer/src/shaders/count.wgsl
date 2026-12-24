// Counts how many points fall on each pixel.

struct View {
    // Rows of the camera matrix: x, y and the distance in front of the eye.
    rows: array<vec4f, 3>,
    // Direction across the slice, and half its thickness. 0 means no slice.
    slice: vec4f,
    size: vec2u,
    // Width of a point in pixels.
    point: u32,
}

@group(1) @binding(0) var<uniform> view: View;
@group(1) @binding(1) var<storage, read_write> counts: array<atomic<u32>>;

fn count(place: vec3f) {
    if view.slice.w > 0.0 && abs(dot(place, view.slice.xyz)) > view.slice.w {
        return;
    }
    let p = vec4f(place, 1.0);
    let depth = dot(view.rows[2], p);
    let across = vec2f(dot(view.rows[0], p), -dot(view.rows[1], p));
    // The comparison also drops the points behind the eye.
    if any(abs(across) >= vec2f(depth)) {
        return;
    }
    let at = (across / depth * 0.5 + 0.5) * vec2f(view.size);
    if view.point == 1u {
        let pixel = min(vec2u(at), view.size - 1u);
        atomicAdd(&counts[pixel.y * view.size.x + pixel.x], 1u);
        return;
    }
    let corner = vec2i(floor(at - 0.5 * f32(view.point) + 0.5));
    for (var y = 0; y < i32(view.point); y++) {
        for (var x = 0; x < i32(view.point); x++) {
            let pixel = corner + vec2i(x, y);
            if all(pixel >= vec2i(0)) && all(pixel < vec2i(view.size)) {
                atomicAdd(&counts[u32(pixel.y) * view.size.x + u32(pixel.x)], 1u);
            }
        }
    }
}
