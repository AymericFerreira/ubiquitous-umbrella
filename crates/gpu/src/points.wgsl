// Makes points. Another shader calls `start(first)`, then `point(0)` to
// `point(7)`. The Rust code adds these at the top, one version per kind of
// point:
// - DIM: numbers per point, 2 or 3
// - DRAWS: random numbers used per point, 1 to 4
// - BLOCK: points per random stream, the same as on the CPU
// - point(i): makes one of the 8 points of `start`
// - prepare(stream, first): more work at the end of `start`, for some shapes

struct Place {
    // A coordinate in f64 is split in two f32, so that a shape far from 0
    // does not lose the low bits of its position.
    high: vec4f,
    low: vec4f,
}

struct Params {
    key: array<vec4u, 2>,
    // The random stream of the first point, as a u64.
    stream_low: u32,
    stream_high: u32,
    count: u32,
    // Two limits between 0 and 1, as 53-bit whole numbers: low, high, low, high.
    limits: vec4u,
    // One more limit: low, high.
    third_limit: vec4u,
    places: array<Place, 3>,
    sizes: array<vec4f, 5>,
}

@group(0) @binding(0) var<uniform> params: Params;
// 8 points use exactly DRAWS blocks of ChaCha, so no block is computed twice.
const POINTS = 8u;

// Each draw is a u64 (low word, high word) that stands for a number in [0, 1).
var<private> draws: array<vec2u, POINTS * DRAWS>;

fn rotate_left(v: vec4u, bits: u32) -> vec4u {
    return (v << vec4u(bits)) | (v >> vec4u(32u - bits));
}

// Writes the 8 draws of one ChaCha8 block. The layout is the one of the
// rand_chacha crate: constants, key, then the 64-bit counter and the 64-bit
// stream, which are `position`.
fn chacha8(position: vec4u, to: u32) {
    let constants = vec4u(0x61707865u, 0x3320646eu, 0x79622d32u, 0x6b206574u);
    var a = constants;
    var b = params.key[0];
    var c = params.key[1];
    var d = position;
    for (var i = 0u; i < 4u; i++) {
        a += b; d = rotate_left(d ^ a, 16u);
        c += d; b = rotate_left(b ^ c, 12u);
        a += b; d = rotate_left(d ^ a, 8u);
        c += d; b = rotate_left(b ^ c, 7u);
        b = b.yzwx; c = c.zwxy; d = d.wxyz;
        a += b; d = rotate_left(d ^ a, 16u);
        c += d; b = rotate_left(b ^ c, 12u);
        a += b; d = rotate_left(d ^ a, 8u);
        c += d; b = rotate_left(b ^ c, 7u);
        b = b.wxyz; c = c.zwxy; d = d.yzwx;
    }
    // The CPU keeps the top 53 bits of each u64, so drop the low 11.
    let kept = vec4u(0xfffff800u, 0xffffffffu, 0xfffff800u, 0xffffffffu);
    a = (a + constants) & kept;
    b = (b + params.key[0]) & kept;
    c = (c + params.key[1]) & kept;
    d = (d + position) & kept;
    draws[to] = a.xy;
    draws[to + 1u] = a.zw;
    draws[to + 2u] = b.xy;
    draws[to + 3u] = b.zw;
    draws[to + 4u] = c.xy;
    draws[to + 5u] = c.zw;
    draws[to + 6u] = d.xy;
    draws[to + 7u] = d.zw;
}

const TAU = 6.283185307179586;
const LOW = 0x1p-32;

// The next functions turn a draw u into f32. An f32 has only 24 bits, so each
// one does its subtraction on whole numbers first, where it is exact.

// u, from 0 to 1. Rounding can give exactly 1.
fn unit(u: vec2u) -> f32 {
    return (f32(u.y) + f32(u.x) * LOW) * LOW;
}

// 1 - u, still precise when u is close to 1.
fn one_minus(u: vec2u) -> f32 {
    return (f32(~u.y) + (1.0 - f32(u.x) * LOW)) * LOW;
}

// u - 0.5, still precise when u is close to 0.5.
fn centered(u: vec2u) -> f32 {
    return (f32(bitcast<i32>(u.y ^ 0x80000000u)) + f32(u.x) * LOW) * LOW;
}

// 0.5 with the sign of u - 0.5.
fn end(u: vec2u) -> f32 {
    return select(-0.5, 0.5, u.y >= 0x80000000u);
}

// Choices between two sides must be exact. A rounded choice would sometimes
// put a point on another side than the CPU does.
fn is_below(u: vec2u, limit: vec2u) -> bool {
    let low = (u.x >> 11u) | (u.y << 21u);
    let high = u.y >> 11u;
    return high < limit.y || (high == limit.y && low < limit.x);
}

// Tells if a is smaller than b.
fn is_less(a: vec2u, b: vec2u) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}

// a - b, exact. b must not be larger than a.
fn minus(a: vec2u, b: vec2u) -> vec2u {
    return vec2u(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}

// How many of the two limits are at or below u: 0, 1 or 2.
fn pick(u: vec2u) -> u32 {
    return select(1u, 0u, is_below(u, params.limits.xy))
        + select(1u, 0u, is_below(u, params.limits.zw));
}

// Tells if s + t > 1, with the same rounding as the CPU.
fn sum_above_one(s: vec2u, t: vec2u) -> bool {
    let low = s.x + t.x;
    let high = s.y + t.y;
    let carry = select(0u, 1u, low < s.x);
    let total = high + carry;
    let overflow = high < s.y || total < high;
    // One step above 1 is 2048 here. An f64 rounds that sum down to 1.
    return overflow && (total != 0u || low > 2048u);
}

// Sine and cosine of a full turn times u. The built-in functions may be wrong
// by 2^-11, so use polynomials (from Cephes) on an eighth of a turn.
fn sin_cos(u: vec2u) -> vec2f {
    let quarter = (u.y + 0x20000000u) >> 30u;
    let rest = bitcast<i32>(u.y - (quarter << 30u));
    let x = (f32(rest) + f32(u.x) * LOW) * (LOW * TAU);
    let z = x * x;
    let s = x + x * z * (-1.6666654611e-1 + z * (8.3321608736e-3 - z * 1.9515295891e-4));
    let c = 1.0 - 0.5 * z
        + z * z * (4.166664568298827e-2 + z * (-1.388731625493765e-3 + z * 2.443315711809948e-5));
    let turned = select(vec2f(s, c), vec2f(c, -s), (quarter & 1u) == 1u);
    return select(turned, -turned, quarter >= 2u);
}

// WGSL has no cube root, and does not promise that pow is precise.
fn cube_root(x: f32) -> f32 {
    // Dividing the bits by 3 divides the exponent by 3: right within 4 %.
    var y = bitcast<f32>(bitcast<u32>(x) / 3u + 0x2a5137a0u);
    // One Halley step, then one Newton step. The last one only adds a small
    // correction, so its own rounding does not matter.
    let cube = y * y * y;
    y *= (cube + 2.0 * x) / (2.0 * cube + x);
    y -= (y * y * y - x) / (3.0 * y * y);
    return select(y, 0.0, x == 0.0);
}

fn at(place: u32, offset: vec3f) -> vec3f {
    let origin = params.places[place];
    return origin.high.xyz + (origin.low.xyz + offset);
}

fn disk_interior(i: u32) -> vec3f {
    let r = params.sizes[0].x * sqrt(unit(draws[i]));
    return at(0u, vec3f(r * sin_cos(draws[i + 1u]).yx, 0.0));
}

fn disk_surface(i: u32) -> vec3f {
    return at(0u, vec3f(params.sizes[0].x * sin_cos(draws[i]).yx, 0.0));
}

fn rectangle_interior(i: u32) -> vec3f {
    let along = vec2f(centered(draws[i]), centered(draws[i + 1u]));
    return at(0u, vec3f(params.sizes[0].xy * along, 0.0));
}

fn rectangle_surface(i: u32) -> vec3f {
    let x = draws[i + 1u];
    let y = draws[i + 2u];
    let along = select(
        vec2f(end(x), centered(y)),
        vec2f(centered(x), end(y)),
        is_below(draws[i], params.limits.xy),
    );
    return at(0u, vec3f(params.sizes[0].xy * along, 0.0));
}

// A uniform point of a triangle, as shares of two of its edges.
fn triangle_shares(i: u32) -> vec2f {
    let a = draws[i];
    let b = draws[i + 1u];
    let fold = sum_above_one(a, b);
    return vec2f(select(unit(a), one_minus(a), fold), select(unit(b), one_minus(b), fold));
}

// The next two are for triangles in 2D and in 3D.
fn triangle_interior(i: u32) -> vec3f {
    let shares = triangle_shares(i);
    // The third edge goes back to the first vertex, so it is turned around.
    return at(0u, shares.x * params.sizes[0].xyz - shares.y * params.sizes[2].xyz);
}

fn triangle_surface(i: u32) -> vec3f {
    let edge = pick(draws[i]);
    return at(edge, unit(draws[i + 1u]) * params.sizes[edge].xyz);
}

// With h = 2u - 1, the point of the unit sphere at the height h.
fn unit_sphere(height: vec2u, angle: vec2u) -> vec3f {
    // The ring 1 - h² is 4u(1 - u). This form keeps its precision near the
    // poles.
    let ring = 2.0 * sqrt(unit(height) * one_minus(height));
    return vec3f(ring * sin_cos(angle).yx, 2.0 * centered(height));
}

fn sphere_interior(i: u32) -> vec3f {
    let r = params.sizes[0].x * cube_root(unit(draws[i]));
    return at(0u, r * unit_sphere(draws[i + 1u], draws[i + 2u]));
}

fn sphere_surface(i: u32) -> vec3f {
    return at(0u, params.sizes[0].x * unit_sphere(draws[i], draws[i + 1u]));
}

fn ellipsoid_interior(i: u32) -> vec3f {
    let r = cube_root(unit(draws[i]));
    return at(0u, params.sizes[0].xyz * (r * unit_sphere(draws[i + 1u], draws[i + 2u])));
}

fn cuboid_interior(i: u32) -> vec3f {
    let along = vec3f(centered(draws[i]), centered(draws[i + 1u]), centered(draws[i + 2u]));
    return at(0u, params.sizes[0].xyz * along);
}

fn cuboid_surface(i: u32) -> vec3f {
    let x = draws[i + 1u];
    let y = draws[i + 2u];
    let z = draws[i + 3u];
    let along = select(
        vec3f(centered(x), centered(y), centered(z)),
        vec3f(end(x), end(y), end(z)),
        vec3u(0u, 1u, 2u) == vec3u(pick(draws[i])),
    );
    return at(0u, params.sizes[0].xyz * along);
}

// The sizes of a cylinder are the radius, the radius and the height.
fn cylinder_at(r: f32, angle: vec2u, level: f32) -> vec3f {
    return at(0u, params.sizes[0].xyz * vec3f(r * sin_cos(angle).yx, level));
}

fn cylinder_interior(i: u32) -> vec3f {
    return cylinder_at(sqrt(unit(draws[i])), draws[i + 1u], centered(draws[i + 2u]));
}

fn cylinder_surface(i: u32) -> vec3f {
    let level = draws[i + 2u];
    let on_side = is_below(draws[i], params.limits.xy);
    let r = select(sqrt(unit(draws[i + 3u])), 1.0, on_side);
    return cylinder_at(r, draws[i + 1u], select(end(level), centered(level), on_side));
}

// The three cuts are sorted and subtracted as whole numbers. So a small gap
// between two cuts loses nothing.
fn tetrahedron_interior(i: u32) -> vec3f {
    let x = draws[i];
    let y = draws[i + 1u];
    let z = draws[i + 2u];
    let swap = is_less(y, x);
    let small = select(x, y, swap);
    let large = select(y, x, swap);
    let low = select(small, z, is_less(z, small));
    let high = select(z, large, is_less(z, large));
    let middle = select(select(z, small, is_less(z, small)), large, is_less(large, z));
    return at(0u, unit(low) * params.sizes[0].xyz
        + unit(minus(middle, low)) * params.sizes[1].xyz
        + unit(minus(high, middle)) * params.sizes[2].xyz);
}

// The first face starts at the second vertex, the others at the first one.
// Each face uses two of the five edges in `sizes`.
fn tetrahedron_surface(i: u32) -> vec3f {
    let face = pick(draws[i])
        + select(1u, 0u, is_below(draws[i], params.third_limit.xy));
    var edges = array(vec2u(3u, 4u), vec2u(1u, 2u), vec2u(0u, 2u), vec2u(0u, 1u));
    let edge = edges[face];
    let shares = triangle_shares(i + 1u);
    return at(select(0u, 1u, face == 0u),
        shares.x * params.sizes[edge.x].xyz + shares.y * params.sizes[edge.y].xyz);
}

// Like for a cylinder. The level is 0.5 at the tip.
fn cone_interior(i: u32) -> vec3f {
    let from_tip = cube_root(unit(draws[i]));
    return cylinder_at(from_tip * sqrt(unit(draws[i + 1u])), draws[i + 2u], 0.5 - from_tip);
}

fn cone_surface(i: u32) -> vec3f {
    let share = sqrt(unit(draws[i + 1u]));
    let on_side = is_below(draws[i], params.limits.xy);
    return cylinder_at(share, draws[i + 2u], select(-0.5, 0.5 - share, on_side));
}

// A point of the half balls, at the share r of the radius.
fn capsule_balls(r: f32, height: vec2u, angle: vec2u) -> vec3f {
    let size = params.sizes[0].xyz;
    let ends = vec3f(0.0, 0.0, size.z * end(height));
    return at(0u, ends + r * size.x * unit_sphere(height, angle));
}

fn capsule_interior(i: u32) -> vec3f {
    let share = unit(draws[i + 1u]);
    let angle = draws[i + 2u];
    let height = draws[i + 3u];
    if is_below(draws[i], params.limits.xy) {
        return cylinder_at(sqrt(share), angle, centered(height));
    }
    return capsule_balls(cube_root(share), height, angle);
}

fn capsule_surface(i: u32) -> vec3f {
    let angle = draws[i + 1u];
    let height = draws[i + 2u];
    if is_below(draws[i], params.limits.xy) {
        return cylinder_at(1.0, angle, centered(height));
    }
    return capsule_balls(1.0, height, angle);
}

// A point of the tube, at the share r of the minor radius. The sizes are the
// major radius, the minor radius, and the second divided by the first.
fn torus_at(r: f32, i: u32) -> vec3f {
    let size = params.sizes[0].xyz;
    let tube = r * sin_cos(draws[i]);
    // This compares with a rounded number. So for a draw that is almost equal
    // to the limit, the CPU can decide otherwise. Its point is then at the
    // mirror place. In a test, this was 1 of 200 million points.
    let mirrors = 2.0 * centered(draws[i + 1u]) >= tube.y * size.z;
    let ring = size.x + size.y * select(tube.y, -tube.y, mirrors);
    return at(0u, vec3f(ring * sin_cos(draws[i + 2u]).yx, size.y * tube.x));
}

fn torus_interior(i: u32) -> vec3f {
    return torus_at(sqrt(unit(draws[i])), i + 1u);
}

fn torus_surface(i: u32) -> vec3f {
    return torus_at(1.0, i);
}

// Prepares the points `first` to `first + 7`. `first` is a multiple of 8.
fn start(first: u32) {
    let low = params.stream_low + first / BLOCK;
    // The sum wrapped around when it is smaller than one of its parts.
    let carry = select(0u, 1u, low < params.stream_low);
    let stream = vec2u(low, params.stream_high + carry);
    let counter = (first % BLOCK) / POINTS * DRAWS;
    for (var i = 0u; i < DRAWS; i++) {
        chacha8(vec4u(counter + i, 0u, stream), i * 8u);
    }
    prepare(stream, first % BLOCK);
}
