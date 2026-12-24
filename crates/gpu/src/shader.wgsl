// The Rust code adds these at the top, one version per kind of point:
// - DIM: numbers written per point, 2 or 3
// - DRAWS: random numbers used per point, 1 to 4
// - BLOCK: points per random stream, the same as on the CPU
// - ROW: workgroups in one row of a dispatch
// - WORKGROUP: invocations in one workgroup
// - point(first): makes one point from the draws that start at `first`

struct Place {
    // A coordinate in f64 is split in two f32, so that a shape far from 0
    // does not lose the low bits of its position.
    high: vec4f,
    low: vec4f,
}

struct Params {
    key: array<vec4u, 2>,
    stream_high: u32,
    count: u32,
    // Two limits between 0 and 1, as 53-bit whole numbers: low, high, low, high.
    limits: vec4u,
    places: array<Place, 3>,
    sizes: array<vec4f, 3>,
}

@group(0) @binding(0) var<uniform> params: Params;
// Plain f32, because an array of vec3f has a hole after each point.
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

// 8 points use exactly DRAWS blocks of ChaCha, so no block is computed twice.
const POINTS = 8u;

// Each draw is a u64 (low word, high word) that stands for a number in [0, 1).
var<private> draws: array<vec2u, POINTS * DRAWS>;

fn rotate_left(v: vec4u, bits: u32) -> vec4u {
    return (v << vec4u(bits)) | (v >> vec4u(32u - bits));
}

// Writes the 8 draws of one ChaCha8 block. The layout is the one of the
// rand_chacha crate: constants, key, 64-bit counter, 64-bit stream.
fn chacha8(counter: u32, stream: u32, to: u32) {
    let constants = vec4u(0x61707865u, 0x3320646eu, 0x79622d32u, 0x6b206574u);
    let position = vec4u(counter, 0u, stream, params.stream_high);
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

fn triangle_interior(i: u32) -> vec3f {
    let a = draws[i];
    let b = draws[i + 1u];
    let fold = sum_above_one(a, b);
    let s = select(unit(a), one_minus(a), fold);
    let t = select(unit(b), one_minus(b), fold);
    // The third edge goes back to the first vertex, so it is turned around.
    return at(0u, s * params.sizes[0].xyz - t * params.sizes[2].xyz);
}

fn triangle_surface(i: u32) -> vec3f {
    let edge = pick(draws[i]);
    return at(edge, unit(draws[i + 1u]) * params.sizes[edge].xyz);
}

fn sphere_at(r: f32, height: vec2u, angle: vec2u) -> vec3f {
    // With h = 2u - 1, the ring 1 - h² is 4u(1 - u). This form keeps its
    // precision near the poles.
    let ring = 2.0 * sqrt(unit(height) * one_minus(height));
    return at(0u, r * vec3f(ring * sin_cos(angle).yx, 2.0 * centered(height)));
}

fn sphere_interior(i: u32) -> vec3f {
    let r = params.sizes[0].x * cube_root(unit(draws[i]));
    return sphere_at(r, draws[i + 1u], draws[i + 2u]);
}

fn sphere_surface(i: u32) -> vec3f {
    return sphere_at(params.sizes[0].x, draws[i], draws[i + 1u]);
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

@compute @workgroup_size(WORKGROUP)
fn main(
    @builtin(workgroup_id) group: vec3u,
    @builtin(local_invocation_index) local: u32,
) {
    let first = ((group.y * ROW + group.x) * WORKGROUP + local) * POINTS;
    if first >= params.count {
        return;
    }
    let counter = (first % BLOCK) / POINTS * DRAWS;
    for (var i = 0u; i < DRAWS; i++) {
        chacha8(counter + i, first / BLOCK, i * 8u);
    }
    for (var i = 0u; i < POINTS; i++) {
        let index = first + i;
        if index >= params.count {
            return;
        }
        let p = point(i * DRAWS);
        for (var axis = 0u; axis < DIM; axis++) {
            out[index * DIM + axis] = p[axis];
        }
    }
}
