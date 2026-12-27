// The usual way to draw points. Each one adds 1 to its pixel in a texture.

struct View {
    rows: array<vec4f, 3>,
    slice: vec4f,
    size: vec2u,
    point: u32,
}

@group(0) @binding(0) var<uniform> view: View;

// A buffer of points in 2D has no z. The graphics card then gives 0.
@vertex
fn vertex(@location(0) place: vec3f) -> @builtin(position) vec4f {
    if view.slice.w > 0.0 && abs(dot(place, view.slice.xyz)) > view.slice.w {
        // Outside of the picture, so the graphics card drops it.
        return vec4f(2.0, 2.0, 0.5, 1.0);
    }
    let p = vec4f(place, 1.0);
    let depth = dot(view.rows[2], p);
    return vec4f(dot(view.rows[0], p), dot(view.rows[1], p), 0.5 * depth, depth);
}

@fragment
fn fragment() -> @location(0) vec4f {
    return vec4f(1.0);
}
