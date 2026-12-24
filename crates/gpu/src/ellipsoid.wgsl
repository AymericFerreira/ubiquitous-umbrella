// The points on the surface of an ellipsoid. Some points refuse their first
// candidate, so this makes all the points of `start` before `point` is called.

// The point of the unit sphere, and 1 in w when it is final.
var<private> found: array<vec4f, POINTS>;

// Makes a candidate from 4 draws. See `candidate` in the CPU crate, which
// explains the method. The sizes are the radii, their ratios, and the mean
// square of the area factor.
fn candidate(law: vec2u, height: vec2u, angle: vec2u, chance: vec2u) -> vec4f {
    var p: vec3f;
    if is_below(law, params.limits.xy) {
        p = unit_sphere(height, angle);
    } else {
        let level = 2.0 * centered(height);
        let root = cube_root(abs(level));
        // The ring is √(1 - root²). To keep its precision near the poles,
        // start from 1 - |level|, which is exact, and is 1 - root³.
        let gap = 2.0 * min(unit(height), one_minus(height));
        let ring = sqrt(gap * (1.0 + root) / (1.0 + root + root * root));
        let turned = vec3f(ring * sin_cos(angle).yx, select(-root, root, level >= 0.0));
        p = select(
            select(turned, turned.yzx, is_below(law, params.third_limit.xy)),
            turned.zxy,
            is_below(law, params.limits.zw),
        );
    }
    let stretched = p * params.sizes[1].xyz;
    let square = dot(stretched, stretched);
    let mean_square = params.sizes[2].x;
    // This compares rounded numbers. So for a draw that is almost equal to the
    // limit, the CPU can decide otherwise. Then only this point is different.
    let stays = unit(chance) * (square + mean_square) < 2.0 * sqrt(square * mean_square);
    return vec4f(p, select(0.0, 1.0, stays));
}

// `first` is the place of the first point in its block.
fn prepare(stream: vec2u, first: u32) {
    for (var i = 0u; i < POINTS; i++) {
        let at = i * DRAWS;
        found[i] = candidate(draws[at], draws[at + 1u], draws[at + 2u], draws[at + 3u]);
    }
    // The other points go on far away in the stream, like on the CPU. All of
    // them share one loop. Then a group of invocations waits less often for
    // its slowest one.
    var i = 0u;
    var block = 0u;
    while i < POINTS {
        if found[i].w == 1.0 {
            i++;
            block = 0u;
            continue;
        }
        // The CPU starts at the draws that are used up to the end of the point.
        chacha8(vec4u(block, (first + i + 1u) * DRAWS, stream), 0u);
        found[i] = candidate(draws[0], draws[1], draws[2], draws[3]);
        if found[i].w == 0.0 {
            found[i] = candidate(draws[4], draws[5], draws[6], draws[7]);
        }
        block++;
    }
}

fn ellipsoid_surface(i: u32) -> vec3f {
    return at(0u, params.sizes[0].xyz * found[i / DRAWS].xyz);
}
