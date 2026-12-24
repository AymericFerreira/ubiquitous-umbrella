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

// The first part with a limit above u. The last limit is above all the draws.
fn find_part(u: vec2u) -> u32 {
    var start = 0u;
    // Halves the parts that are left, at most 32 times.
    for (var left = arrayLength(&parts); left > 1u;) {
        let half = left / 2u;
        start += select(half, 0u, is_below(u, parts[start + half - 1u].limit));
        left -= half;
    }
    return start;
}

fn polygon_interior(i: u32) -> vec3f {
    let part = parts[find_part(draws[i])];
    let shares = triangle_shares(i + 1u);
    return vec3f(part.high + (part.low + shares.x * part.first + shares.y * part.second), 0.0);
}

fn polygon_surface(i: u32) -> vec3f {
    let part = parts[find_part(draws[i])];
    return vec3f(part.high + (part.low + unit(draws[i + 1u]) * part.first), 0.0);
}
