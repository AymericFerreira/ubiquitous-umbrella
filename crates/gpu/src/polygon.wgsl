// The points of a polygon. It has too many vertices for the uniform buffer.

// A triangle for the interior, or an edge for the outline.
struct Part {
    // Share of all the parts up to this one: low, high.
    limit: vec2u,
    // The first vertex, split like a Place.
    high: vec2f,
    low: vec2f,
    // From the first vertex to the others. An edge has only one.
    first: vec2f,
    second: vec2f,
}

@group(0) @binding(2) var<storage, read> parts: array<Part>;

// The part of each point: the first one with a limit above its first draw. The
// last limit is above all the draws.
var<private> chosen: array<u32, POINTS>;

// Searches for all the points at once. One search after the other, inside
// `point`, takes 3 times longer: the driver then keeps the draws in slow
// memory.
fn prepare(stream: vec2u, first: u32) {
    for (var i = 0u; i < POINTS; i++) {
        chosen[i] = 0u;
    }
    // Halves the parts that are left, at most 32 times.
    var left = arrayLength(&parts);
    while left > 1u {
        let half = left / 2u;
        for (var i = 0u; i < POINTS; i++) {
            let limit = parts[chosen[i] + half - 1u].limit;
            chosen[i] += select(half, 0u, is_below(draws[i * DRAWS], limit));
        }
        left -= half;
    }
}

fn polygon_interior(i: u32) -> vec3f {
    let part = parts[chosen[i / DRAWS]];
    let shares = triangle_shares(i + 1u);
    return vec3f(part.high + (part.low + shares.x * part.first + shares.y * part.second), 0.0);
}

fn polygon_surface(i: u32) -> vec3f {
    let part = parts[chosen[i / DRAWS]];
    return vec3f(part.high + (part.low + unit(draws[i + 1u]) * part.first), 0.0);
}
