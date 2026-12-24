// Turns the totals into colors, and writes the text over them.

struct Look {
    size: vec2u,
    // 1 when the picture converts colors by itself.
    converts: u32,
    is_log: u32,
    // Characters per line and lines, then the size of a font pixel.
    text: vec2u,
    zoom: u32,
}

@group(0) @binding(0) var<uniform> look: Look;
@group(0) @binding(1) var<storage, read> totals: array<vec2u>;
@group(0) @binding(2) var<storage, read> summary: vec4f;
@group(0) @binding(3) var<storage, read> text: array<u32>;
// 8 rows of 8 pixels for each character.
@group(0) @binding(4) var<storage, read> font: array<vec2u, 128>;

const EMPTY = vec3f(0.071, 0.075, 0.078);
const MIDDLE = vec3f(0.247, 0.561, 0.878);
const FULL = vec3f(0.957, 0.973, 1.0);

@vertex
fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    // One triangle that covers the picture.
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// The brightness follows the number of points on the pixel. The mean pixel
// that has points is in the middle, and twice the mean or more is white.
// With "log", the pixel with the most points is white.
fn brightness(count: f32) -> f32 {
    if look.is_log == 1u {
        return log2(1.0 + count) / log2(2.0 + summary.z);
    }
    let mean = summary.x / max(summary.y, 1.0);
    return min(count / max(2.0 * mean, 1.0), 1.0);
}

fn color(share: f32) -> vec3f {
    return select(
        mix(MIDDLE, FULL, share * 2.0 - 1.0),
        mix(EMPTY, MIDDLE, share * 2.0),
        share < 0.5,
    );
}

fn to_linear(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

@fragment
fn fragment(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let pixel = vec2u(at.xy);
    let total = totals[pixel.y * look.size.x + pixel.x];
    var result = color(brightness(f32(total.x) + f32(total.y) * 4294967296.0));

    // Each character has 8 by 8 pixels, and 4 more between the lines.
    let place = pixel / look.zoom;
    let cell = place / vec2u(8u, 12u);
    if cell.x < look.text.x && cell.y < look.text.y {
        let letter = text[cell.y * look.text.x + cell.x];
        // 0 means that the line has ended, so the picture stays clear there.
        if letter != 0u {
            result = mix(result, EMPTY, 0.75);
            let inside = place % vec2u(8u, 12u);
            if inside.y >= 2u && inside.y < 10u {
                let row = inside.y - 2u;
                let bits = font[min(letter, 127u)][row / 4u] >> ((row % 4u) * 8u + inside.x);
                if (bits & 1u) == 1u {
                    result = vec3f(0.92);
                }
            }
        }
    }
    if look.converts == 1u {
        result = to_linear(result);
    }
    return vec4f(result, 1.0);
}
