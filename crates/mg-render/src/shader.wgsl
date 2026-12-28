// Lit meshes, after the game's stock shaders (vslit/fslit, inc_standard,
// inc_lighting, inc_material): per-fragment lighting in view space, linear
// and unclamped ("enhanced lighting"), textures linearised with pow 2.2,
// Lambert diffuse and GGX specular without 1/pi, Schlick Fresnel (^5) and
// geometric term (k = roughness), light softening and translucence (the
// "High Quality" setting), the legacy environment-map rule (texture alpha =
// 1 - reflectivity), EE point-light attenuation, then back to gamma, fog in
// gamma space and the "legacy balanced" colour clamp. Normal, specular,
// roughness, height (parallax and occlusion) and self-illumination maps as
// the normal-mapped variants (fslit_nm); their tangent frame is the stock
// shaders' (the vertex tangent, the bitangent N × T by its sign) where the
// model has tangents, else from screen-space derivatives (the tangents made
// for a mesh without, for the game's shaders, are left alone).

// (`Frame`: `frame.wgsl`, put before this source.)

struct Light {
    // View-space position.
    pos: vec4<f32>,
    // Linear colour; a = cutoff distance squared, negative: ambient only.
    color: vec4<f32>,
};

struct Draw {
    // Model to world; the view matrix is the frame's, so coplanar meshes
    // (tile floors) get equal depths and the first drawn stays.
    world: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
    // Material diffuse, a = mesh alpha.
    diffuse: vec4<f32>,
    ambient: vec4<f32>,
    // Self-illumination, linear.
    emissive: vec4<f32>,
    // alpha discard value, environment-mapped, has texture, unlit (decal)
    params: vec4<f32>,
    // specularity, roughness, metallicness overrides (0 = derive), texture has alpha
    material: vec4<f32>,
    // normal, specular, roughness, height map bound
    maps: vec4<f32>,
    // self-illumination map bound, displacement offset, displacement
    // multiplier, normal-mapped variant
    maps2: vec4<f32>,
    // Custom specular colour (linear), w = 1 when set.
    spec_color: vec4<f32>,
    // x = the environment map is a cube map; w = the part of a see-through
    // mesh drawn: 1 its solid part, 2 the rest (0: all of it)
    extra: vec4<f32>,
    // A rippling texture (the game's procedural water): x = how far its
    // picture is pushed about (a part of its width), y = how fast; 0: still.
    // z = 1 for water (`bumpmaptexture shinywater`): waves cross it.
    // w = 1: multiplied by the shadows' mask (a see-through mesh's soft
    // part that receives the shadows, drawn after they are laid).
    water: vec4<f32>,
    // A known custom shader's doings (the `vertexalpha` pair): x = which
    // (1 vertex colors, 2 an alpha mask on the second coordinates, 4 a
    // lightmap there, 8 a flow map slides the texture), y = slide speed,
    // z = shadow reduction, w = shadow brightening.
    effect: vec4<f32>,
    // The texture's turn (the game's `m_texture`: a tile's ground turned
    // with it): x = cos, y = sin.
    uv_turn: vec4<f32>,
    // x = number of lights, y = first light index in order, z = first bone,
    // w bits: 1 generated tangents, 2 cut away foreground
    light_count: vec4<u32>,
};

// From this alpha a see-through mesh's surface counts as solid.
const SOLID_ALPHA: f32 = 0.95;

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> lights: array<Light>;
// Skin bone matrices (bind pose to current pose, in the skin node's space).
@group(0) @binding(2) var<storage, read> bones: array<mat4x4<f32>>;
// Every draw's values, and which of them this vertex or fragment is of:
// nothing is bound anew from one draw to the next but its material, when
// that is another. Draws of one mesh are instances of one draw; an
// instance's values are those `order` names for its number.
@group(0) @binding(3) var<storage, read> draws: array<Draw>;
// Offset to the draw order, packed light indices, then the draw order.
@group(0) @binding(4) var<storage, read> order: array<u32>;
// The shadows laid so far: what the picture was multiplied by (white
// where none are).
@group(0) @binding(5) var shadow_mask: texture_2d<f32>;
var<private> this_draw: u32;
@group(1) @binding(0) var tex0: texture_2d<f32>;
@group(1) @binding(1) var tex_env: texture_2d<f32>;
@group(1) @binding(2) var samp0: sampler;
@group(1) @binding(3) var samp_env: sampler;
@group(1) @binding(4) var tex_normal: texture_2d<f32>;
@group(1) @binding(5) var tex_spec: texture_2d<f32>;
@group(1) @binding(6) var tex_rough: texture_2d<f32>;
@group(1) @binding(7) var tex_height: texture_2d<f32>;
@group(1) @binding(8) var tex_illum: texture_2d<f32>;
@group(1) @binding(9) var tex_env_cube: texture_cube<f32>;
@group(1) @binding(10) var tex_mask: texture_2d<f32>;
@group(1) @binding(11) var tex_flow: texture_2d<f32>;

struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Tangent and the bitangent's sign; zero without tangents.
    @location(5) tangent: vec4<f32>,
    // The model's vertex color and second texture coordinates.
    @location(6) color: vec4<f32>,
    @location(7) uv1: vec2<f32>,
    // The instance's place among the frame's, in the order they are drawn.
    @builtin(instance_index) instance: u32,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) pos_view: vec3<f32>,
    @location(1) normal_view: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tangent_view: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) uv1: vec2<f32>,
    @location(6) @interpolate(flat) draw: u32,
    @location(7) vertex_light: vec3<f32>,
};

fn legacy() -> bool {
    return frame.time.y > 0.5;
}

fn point(i: u32) -> Light {
    return lights[order[draws[this_draw].light_count.y + i]];
}

fn attenuation(f: f32) -> f32 {
    let fade = select(1.0 - f, 1.0, legacy());
    return fade / (frame.light_params.x + frame.light_params.y * f);
}

// Without enhanced lighting a plain mesh is lit at its vertices, in
// gamma space. A normal map still needs per-fragment lighting.
fn vertex_light(pos: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var ambient = frame.area_ambient.rgb;
    var diffuse = vec3<f32>(0.0);
    let count = draws[this_draw].light_count.x;
    for (var i = 0u; i <= count; i++) {
        var l = frame.area_dir.xyz;
        var c = frame.area_diffuse.rgb;
        if (i < count) {
            let light = point(i);
            let delta = light.pos.xyz - pos;
            let r2 = abs(light.color.a);
            if (r2 == 0.0) { continue; }
            c = light.color.rgb * attenuation(dot(delta, delta) / r2);
            if (light.color.a < 0.0) {
                ambient += c;
                continue;
            }
            l = normalize(delta);
        }
        let d = dot(n, l);
        let back = max(-d, 0.0) * (1.0 - clamp(draws[this_draw].diffuse.a, 0.0, 1.0));
        diffuse += c * (back + 2.0 * smoothstep(0.0, 2.0, d * 0.8 + 0.2));
    }
    return clamp(draws[this_draw].emissive.rgb + ambient * draws[this_draw].ambient.rgb
        + diffuse * draws[this_draw].diffuse.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn finish(v: VertexIn, pos: vec3<f32>, normal: vec3<f32>, tangent: vec4<f32>) -> VertexOut {
    var out: VertexOut;
    // (`mat2(m_texture) * vTcIn`.)
    let turn = draws[this_draw].uv_turn.xy;
    let uv = vec2<f32>(turn.x * v.uv.x - turn.y * v.uv.y, turn.y * v.uv.x + turn.x * v.uv.y);
    out.draw = this_draw;
    out.color = v.color;
    out.uv1 = v.uv1;
    let p = frame.view * (draws[this_draw].world * vec4<f32>(pos, 1.0));
    out.pos_view = p.xyz;
    out.clip = frame.proj * p;
    // The sky: at the far plane, behind everything and never cut off by it.
    if (draws[this_draw].extra.y > 0.5) {
        out.clip.z = out.clip.w * 0.99999;
    }
    out.normal_view = (draws[this_draw].normal_matrix * vec4<f32>(normal, 0.0)).xyz;
    if (legacy() && draws[this_draw].maps2.w < 0.5) {
        out.vertex_light = vertex_light(out.pos_view, normalize(out.normal_view));
    }
    out.uv = uv;
    let t = frame.view * (draws[this_draw].world * vec4<f32>(tangent.xyz, 0.0));
    out.tangent_view = vec4<f32>(t.xyz, tangent.w);
    return out;
}

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    this_draw = order[order[0] + v.instance];
    return finish(v, v.pos, v.normal, v.tangent);
}

struct SkinIn {
    @location(3) bones: vec4<u32>,
    @location(4) weights: vec4<f32>,
};

// Up to four bone influences, as the game's skinned shaders (vslit_sk).
@vertex
fn vs_skinned(v: VertexIn, s: SkinIn) -> VertexOut {
    this_draw = order[order[0] + v.instance];
    var pos = vec3<f32>(0.0);
    var normal = vec3<f32>(0.0);
    var tangent = vec3<f32>(0.0);
    var total = 0.0;
    for (var i = 0u; i < 4u; i = i + 1u) {
        let w = s.weights[i];
        if (w > 0.0) {
            let m = bones[draws[this_draw].light_count.z + s.bones[i]];
            pos = pos + w * (m * vec4<f32>(v.pos, 1.0)).xyz;
            normal = normal + w * (m * vec4<f32>(v.normal, 0.0)).xyz;
            tangent = tangent + w * (m * vec4<f32>(v.tangent.xyz, 0.0)).xyz;
            total = total + w;
        }
    }
    if (total <= 0.0) {
        return finish(v, v.pos, v.normal, v.tangent);
    }
    return finish(v, pos / total, normal, vec4<f32>(tangent, v.tangent.w));
}

fn lin(c: vec3<f32>) -> vec3<f32> {
    if (legacy()) { return c; }
    return sign(c) * pow(abs(c), vec3<f32>(2.2));
}

fn gam(c: vec3<f32>) -> vec3<f32> {
    if (legacy()) { return c; }
    return sign(c) * pow(abs(c), vec3<f32>(1.0 / 2.2));
}

fn fresnel(spec0: f32, c: f32) -> f32 {
    let f = 1.0 - c;
    let f2 = f * f;
    return mix(spec0, 1.0, f2 * f2 * f);
}

// A normal map's x and y turned back as the texture was turned
// (`transpose(mat2(m_texture))`): the tangents are the model's, which
// turned with the tile while its texture coordinates turned the other way.
fn unturn(t: vec2<f32>) -> vec2<f32> {
    let turn = draws[this_draw].uv_turn.xy;
    return vec2<f32>(turn.x * t.x + turn.y * t.y, -turn.y * t.x + turn.x * t.y);
}

// A direction in the texture turned as the texture was (`mat2(m_texture)`).
fn turn(t: vec2<f32>) -> vec2<f32> {
    let turn = draws[this_draw].uv_turn.xy;
    return vec2<f32>(turn.x * t.x - turn.y * t.y, turn.y * t.x + turn.x * t.y);
}

// The environment map's 2D ("sphere") coordinates, view space.
fn env_coords(n: vec3<f32>, pos_view: vec3<f32>) -> vec2<f32> {
    let e = n.xy / (1.0 + abs(n.z)) + 0.5 * pos_view.xy / (-pos_view.z + 0.2);
    return 0.5 * e + vec2<f32>(0.5, 0.25);
}

// The level of detail a cube map of `size` texels a side is read at for
// the direction `r` whose screen derivatives are `d1` and `d2`: the
// derivatives of the coordinates on the face `r` points at (its other two
// components over the major one), as the graphics APIs define it.
fn cube_level(r: vec3<f32>, d1: vec3<f32>, d2: vec3<f32>, size: f32) -> f32 {
    let a = abs(r);
    var m = r.z;
    var c = r.xy;
    var c1 = d1.xy;
    var c2 = d2.xy;
    var m1 = d1.z;
    var m2 = d2.z;
    if (a.x >= a.y && a.x >= a.z) {
        m = r.x;
        c = r.yz;
        c1 = d1.yz;
        c2 = d2.yz;
        m1 = d1.x;
        m2 = d2.x;
    } else if (a.y >= a.z) {
        m = r.y;
        c = r.xz;
        c1 = d1.xz;
        c2 = d2.xz;
        m1 = d1.y;
        m2 = d2.y;
    }
    let mm = max(m * m, 1e-12);
    // (Face coordinates from 0 to 1 are half of c / m, so `size` texels
    // span 2 of c / m.)
    let g1 = (c1 * m - c * m1) / mm * (0.5 * size);
    let g2 = (c2 * m - c * m2) / mm * (0.5 * size);
    let rho = max(length(g1), length(g2));
    return max(log2(max(rho, 1e-8)), 0.0);
}

// "Legacy balanced" colour clamp: values above 1 desaturate towards white.
fn color_clamp(c: vec3<f32>) -> vec3<f32> {
    let m = max(c.r, max(c.g, c.b));
    if (m <= 1.0) {
        return c;
    }
    let k = (m - 1.0) / m;
    return clamp(vec3<f32>(m) - (vec3<f32>(m) - c) * (1.0 - k * k), vec3<f32>(0.0), vec3<f32>(1.0));
}

struct Accum {
    ambient: vec3<f32>,
    diffuse: vec3<f32>,
    specular: vec3<f32>,
};

fn normalize_or_zero(x: vec3<f32>) -> vec3<f32> {
    let l2 = dot(x, x);
    if (l2 > 1e-30) {
        return x * inverseSqrt(l2);
    }
    return vec3<f32>(0.0);
}

// The tangent frame (columns +u, +v, the surface normal; view space) from
// screen-space derivatives of the position and texture coordinates
// (Schüler's cotangent frame; negated because framebuffer y points down).
fn tangent_frame(
    n: vec3<f32>,
    dp1: vec3<f32>,
    dp2: vec3<f32>,
    duv1: vec2<f32>,
    duv2: vec2<f32>,
) -> mat3x3<f32> {
    let dp2perp = cross(dp2, n);
    let dp1perp = cross(n, dp1);
    let t = -(dp2perp * duv1.x + dp1perp * duv2.x);
    let b = -(dp2perp * duv1.y + dp1perp * duv2.y);
    return mat3x3<f32>(normalize_or_zero(t), normalize_or_zero(b), n);
}

fn height_at(uv: vec2<f32>, duv1: vec2<f32>, duv2: vec2<f32>) -> f32 {
    return textureSampleGrad(tex_height, samp0, uv, duv1, duv2).r;
}

// Parallax: the game's iterative search (inc_displacement), height read as
// depth 1 - h. `v` points towards the eye. With the model's own tangents
// (`own`), the direction is turned as the texture was (`mat2(m_texture)`,
// as the normal map's is turned back): they turned with the tile.
fn displace(
    uv0: vec2<f32>,
    tsb: mat3x3<f32>,
    own: bool,
    v: vec3<f32>,
    surface_n: vec3<f32>,
    pos_view: vec3<f32>,
    duv1: vec2<f32>,
    duv2: vec2<f32>,
) -> vec2<f32> {
    var multiplier = draws[this_draw].maps2.z;
    if (multiplier == 0.0) {
        multiplier = 1.0;
    }
    var modifier = 1.0 + 0.5 * dot(-v, surface_n);
    modifier = modifier * modifier / (max(-pos_view.z, 1e-3) * 0.125);
    var iterations =
        32.0 * multiplier * clamp(modifier * frame.light_params.w / 1080.0, 0.0, 1.0);
    if (iterations <= 0.5) {
        return uv0;
    }
    var vd = transpose(tsb) * v;
    if (own) {
        vd = vec3<f32>(turn(vd.xy), vd.z);
    }
    iterations = floor(iterations + 0.5);
    var segment = 1.0 / iterations;
    let h = 0.5 * vd.z + 0.5;
    var step = vd.xy * 0.05 * ((1.0 - vd.z) / (h * h) + 1.0);
    let start = uv0 + draws[this_draw].maps2.y * step;
    step = step * multiplier;
    var delta = 1.0 - height_at(start, duv1, duv2);
    var current = delta * segment;
    for (var i = i32(iterations); i > 1; i = i - 1) {
        delta = 1.0 - height_at(start - step * current, duv1, duv2) - current;
        if (delta < 0.0) {
            delta = delta / max(current, 1e-4);
            segment = segment * 0.5;
        } else {
            delta = delta / max(1.0 - current, 1e-4);
        }
        current = current + delta * segment;
    }
    return start - step * current;
}

struct Surface {
    spec0: f32,
    rough: f32,
}

fn env_bias(rough: f32) -> f32 {
    return clamp(rough * 30.0 - 1.0, 0.0, 10.0);
}

fn specularity(uv: vec2<f32>, duv1: vec2<f32>, duv2: vec2<f32>,
               env_mapped: bool, env_level: f32, watery: bool) -> Surface {
    let spec_mapped = draws[this_draw].maps.y > 0.5;
    let rough_mapped = draws[this_draw].maps.z > 0.5;
    var spec0 = 0.04;
    if (draws[this_draw].material.x > 0.0) {
        spec0 = draws[this_draw].material.x;
    } else if (spec_mapped) {
        spec0 = textureSampleGrad(tex_spec, samp0, uv, duv1, duv2).r;
    } else if (env_mapped) {
        spec0 = mix(0.04, 0.98, min(env_level * 8.0, 1.0));
    }
    let env_rough = mix(0.55, 0.125, min(env_level * 2.5, 1.0));
    var rough = 0.55;
    if (draws[this_draw].material.y > 0.0) {
        rough = draws[this_draw].material.y;
    } else if (rough_mapped) {
        rough = textureSampleGrad(tex_rough, samp0, uv, duv1, duv2).r;
    } else if (spec_mapped) {
        rough = mix(0.125, 0.55, (1.0 - spec0) * (1.0 - spec0));
        if (env_mapped) {
            rough = min(rough, env_rough);
        }
    } else if (env_mapped) {
        rough = env_rough;
    }
    // (Water shines: smooth, and mirror enough to show the sky.)
    if (watery) {
        spec0 = max(spec0, 0.25);
        rough = min(rough, 0.15);
    }
    return Surface(spec0, rough);
}

// The same four simplex corners as the pick test in cutaway.rs.
// Integer coordinates keep the gradient lattice stable at large offsets.
fn lattice_hash(n: u32) -> u32 {
    return ((34u * n + 1u) * n) % 289u;
}

fn wall_noise(p: vec3<f32>) -> f32 {
    let cell = floor(p + dot(p, vec3<f32>(1.0 / 3.0)));
    let d = p - cell + dot(cell, vec3<f32>(1.0 / 6.0));
    let order = step(d.yzx, d);
    let other = 1.0 - order.zxy;
    let corners = array(vec3<f32>(0.0), min(order, other), max(order, other), vec3<f32>(1.0));
    let origin = cell - 289.0 * floor(cell / 289.0);
    var value = 0.0;
    for (var k = 0u; k < 4u; k++) {
        let q = d - corners[k] + f32(k) / 6.0;
        let f = max(0.6 - dot(q, q), 0.0);
        let v = vec3<u32>(origin + corners[k]);
        let i = lattice_hash(v.x + lattice_hash(v.y + lattice_hash(v.z))) % 49u;
        let xy = vec2<f32>(f32(i / 7u), f32(i % 7u)) * (2.0 / 7.0) - 13.0 / 14.0;
        let z = 1.0 - abs(xy.x) - abs(xy.y);
        let folded = select(xy, xy - sign(xy), z <= 0.0);
        value += f * f * f * f * dot(q, normalize(vec3<f32>(folded, z)));
    }
    return 42.0 * value;
}

fn wall_opening(in: VertexOut) -> f32 {
    let offset = -in.pos_view.z - frame.cut_plane.x;
    if (offset >= 0.0) { return 0.0; }
    let opening = frame.cutaway;
    let diameter = clamp(opening.z - (opening.w - opening.z) * opening.z * 12.5 / in.pos_view.z,
                         opening.z, opening.w);
    let size = frame.light_params.zw;
    let pixel = vec2<f32>(in.clip.x, size.y - in.clip.y);
    let delta = (2.0 * pixel - size * (1.0 + opening.xy)) / min(size.x, size.y);
    let r2 = dot(delta, delta) / (diameter * diameter);
    if (r2 >= 1.0) { return 0.0; }
    let world = (transpose(frame.view) * vec4<f32>(in.pos_view - frame.view[3].xyz, 0.0)).xyz;
    let height = clamp(world.z - frame.cut_plane.z - frame.cut_plane.y, 0.0, 1.0);
    if (height <= 0.0) { return 0.0; }
    let noise = 0.5 + 0.5 * wall_noise(world);
    return (1.0 - r2 - 0.35 * noise + 0.5 / offset) * height;
}

@fragment
fn fs_main(in: VertexOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var c = shade(in, front);
    if ((draws[this_draw].light_count.w & 2u) != 0u) {
        let level = wall_opening(in);
        if (level >= 0.3) {
            discard;
            return vec4<f32>(0.0);
        }
        if (level > 0.0) {
            c = vec4<f32>(c.rgb * (1.0 - 0.8 * level * level / 0.09), c.a);
        }
    }
    // (A soft part drawn after the shadows, darkened where they are.)
    if (draws[this_draw].water.w > 0.5) {
        // (Within it: white is a texel alone, where none is laid.)
        let at = min(vec2<u32>(in.clip.xy), textureDimensions(shadow_mask) - vec2<u32>(1u));
        c = vec4<f32>(c.rgb * textureLoad(shadow_mask, at, 0).r, c.a);
    }
    return c;
}

fn shade(in: VertexOut, front: bool) -> vec4<f32> {
    this_draw = in.draw;
    // Derivatives first, while every fragment of the quad is running.
    let dp1 = dpdx(in.pos_view);
    let dp2 = dpdy(in.pos_view);
    let duv1 = dpdx(in.uv);
    let duv2 = dpdy(in.uv);
    let env_mapped = draws[this_draw].params.y > 0.5;
    let has_texture = draws[this_draw].params.z > 0.5;
    let normal_mapped = draws[this_draw].maps.x > 0.5;
    let height_mapped = draws[this_draw].maps.w > 0.5;
    let nm_variant = draws[this_draw].maps2.w > 0.5;
    let surface_n = normalize(select(-in.normal_view, in.normal_view, front));
    let v = -normalize(in.pos_view);
    // The tangent frame: the model's own tangents, else (and for those
    // made for the game's shaders, light_count.w) the derivatives'.
    var tsb = tangent_frame(surface_n, dp1, dp2, duv1, duv2);
    let own_t = in.tangent_view.xyz;
    let own = in.tangent_view.w != 0.0 && dot(own_t, own_t) > 1e-12
        && (draws[this_draw].light_count.w & 1u) == 0u;
    if (own) {
        let tn = normalize(own_t);
        let handed = select(-1.0, 1.0, in.tangent_view.w >= 0.0);
        tsb = mat3x3<f32>(tn, cross(surface_n, tn) * handed, surface_n);
    }
    // Tangent frame and parallax.
    var uv = in.uv;
    // A rippling texture (`proceduretype arturo`) and water: the picture
    // pushed about by two slow waves each way (an approximation of the
    // game's procedure, which is its own), as far (x) and as fast (y, the
    // clock's rate) as the renderer's `ripple_of` says.
    if (draws[this_draw].water.x > 0.0) {
        let t = frame.time.x * draws[this_draw].water.y;
        let k = 6.2831853;
        let wave = vec2<f32>(
            sin(k * uv.y * 1.0 + t) + sin(k * uv.x * 0.7 + t * 0.63 + 1.3),
            cos(k * uv.x * 1.0 + t * 0.81) + cos(k * uv.y * 0.6 + t * 0.47 + 2.1),
        );
        uv = uv + wave * draws[this_draw].water.x;
    }
    // A known custom shader's doings (see `Draw.effect`).
    let fx = u32(draws[this_draw].effect.x + 0.5);
    let fx_colors = (fx & 1u) != 0u;
    let fx_mask = (fx & 2u) != 0u;
    let fx_lightmap = (fx & 4u) != 0u;
    // Its mask or lightmap, read here, before anything is discarded, and
    // whether or not it is used: read in a branch after the discards, Metal
    // drew a see-through mesh's solid part wrong for every material
    // (`a_see_through_edge_does_not_hide_the_ground_behind_it`, on macOS).
    let baked = textureSampleLevel(tex_mask, samp0, in.uv1, 0.0);
    // The texture slid along its flow map (lava, water), as fast as the
    // material says.
    if ((fx & 8u) != 0u) {
        let way = textureSampleLevel(tex_flow, samp0, in.uv, 0.0).rg * 2.0 - 1.0;
        uv = uv + way * (draws[this_draw].effect.y * frame.time.x);
    }
    if (height_mapped) {
        uv = displace(uv, tsb, own, v, surface_n, in.pos_view, duv1, duv2);
    }

    // The normal map: RG only, Z rebuilt.
    var n = surface_n;
    if (normal_mapped) {
        let s = textureSampleGrad(tex_normal, samp0, uv, duv1, duv2).rg * 2.0 - 1.0;
        let t = select(s, unturn(s), own);
        n = normalize(tsb * vec3<f32>(t, sqrt(max(1.0 - dot(t, t), 0.0))));
    }
    // The environment map's coordinates' derivatives, here too: the game
    // samples the map with the roughness as a bias over the level they
    // give (`inc_envmap`'s `texture2D(texUnitEnv, uv, bias)`), so a
    // magnified map stays sharp however rough. Taken from the normal it
    // reflects by, as the game's are: the normal map's at the coordinates
    // the parallax moved, a normal facing away bent towards the eye (as
    // below); before anything is discarded.
    var n_env = n;
    let nv_env = dot(n_env, v);
    if (nv_env < 0.0) {
        n_env = normalize(n_env - nv_env * v);
    }
    let env_uv = env_coords(n_env, in.pos_view);
    let denv1 = dpdx(env_uv);
    let denv2 = dpdy(env_uv);
    let view_to_world =
        transpose(mat3x3<f32>(frame.view[0].xyz, frame.view[1].xyz, frame.view[2].xyz));
    let env_dir = view_to_world * reflect(-v, n_env);
    let ddir1 = dpdx(env_dir);
    let ddir2 = dpdy(env_dir);

    let initial_alpha = clamp(draws[this_draw].diffuse.a, 0.0, 1.0);
    var color = vec4<f32>(1.0, 1.0, 1.0, initial_alpha);

    // Base texture.
    var tex = vec4<f32>(1.0);
    var env_level = 0.0;
    if (has_texture) {
        if (draws[this_draw].water.z > 1.5) {
            // Compressed rippling water keeps the fallback's flat gray.
            // Use the same center sample of the smallest mip as fswater.
            // Blend over the scene directly here, without depth refraction.
            let clarity = textureSampleLevel(tex0, samp0, vec2<f32>(0.5), 20.0).a;
            color.a = color.a * clarity;
            tex = vec4<f32>(vec3<f32>(72.0 / 255.0), 1.0);
        } else {
            tex = textureSampleGrad(tex0, samp0, uv, duv1, duv2);
        }
        if (draws[this_draw].material.w < 0.5) {
            tex.a = 1.0;
        }
    }
    if (env_mapped) {
        if (has_texture) {
            env_level = 1.0 - tex.a;
            if (!legacy() || nm_variant) {
                tex = vec4<f32>(mix(tex.rgb, vec3<f32>(0.666667), env_level), tex.a);
            }
        } else {
            tex = vec4<f32>(0.666667, 0.666667, 0.666667, 1.0);
            env_level = 1.0;
        }
        color = vec4<f32>(color.rgb * lin(tex.rgb), color.a);
    } else {
        color = color * vec4<f32>(lin(tex.rgb), tex.a);
        // The alpha of a layer blended into what is under it: a mask's, on
        // the second coordinates, else the texture's by the vertex color's.
        if (fx_mask) {
            color.a = clamp(draws[this_draw].diffuse.a, 0.0, 1.0) * baked.r;
        } else if (fx_lightmap) {
            color.a = 1.0;
        } else if (fx_colors) {
            color.a = color.a * in.color.a;
        }
    }

    let watery = draws[this_draw].water.z > 0.5;
    // On software OpenGL, scaling explicit gradients gives a different
    // reflection on normal maps than the game's implicit level with bias.
    // Read it while all four fragments can still supply derivatives. Leave
    // that work until after the alpha and lighting tests on other adapters.
    var surface: Surface;
    var reflection: vec3<f32>;
    if (SAMPLER_BIAS) {
        surface = specularity(uv, duv1, duv2, env_mapped, env_level, watery);
        reflection = textureSampleBias(tex_env, samp_env, env_uv, env_bias(surface.rough)).rgb;
    }

    // Every `discard` here is followed by a `return`: a discarded fragment
    // that went on running (as WGSL has it, and as Metal's
    // `discard_fragment` does) wrote its depth on Metal, so a see-through
    // mesh's solid part hid what was behind the whole of it
    // (`a_see_through_edge_does_not_hide_the_ground_behind_it`, on macOS).
    // Nothing after takes a derivative, so nothing is lost by stopping.
    if (env_mapped && initial_alpha <= draws[this_draw].params.x) {
        discard;
        return vec4<f32>(0.0);
    }

    // The sky fade multiplies its color by its texture, blended over the sky by
    // the texture's alpha, as the client's `fst` draws it with the fog's
    // color as `globalColor` (`reading_sky_fade`: `skyblurpoly`'s band is
    // white with its alpha falling off; its red, 1 there, made the band
    // solid).
    if (draws[this_draw].extra.z > 0.5) {
        let t = textureSampleGrad(tex0, samp0, uv, duv1, duv2);
        return vec4<f32>(draws[this_draw].diffuse.rgb * t.rgb, t.a);
    }

    if (!env_mapped) {
        if (!fx_mask && color.a <= draws[this_draw].params.x) {
            discard;
            return vec4<f32>(0.0);
        }
        if (fx_mask && color.a <= 0.004) {
            discard;
            return vec4<f32>(0.0);
        }
    }

    // A see-through mesh in two parts: what is nearly opaque of it first
    // (hiding what is behind), the rest afterwards (hiding nothing). A
    // cut-out (3) is solid where it was not cut. A solid mesh of an
    // instance drawn see-through lays its depth alone first (4): blended
    // at no opacity, it changes no color.
    if (draws[this_draw].extra.w > 3.5) {
        return vec4<f32>(0.0);
    }
    // The alpha the light through it from behind is weighed by: a
    // cut-out's own (the mesh's times the texel's) though it is drawn
    // solid, as the game's lighting takes it (`batch6_cut_out_lighter`: a
    // disc of mesh `alpha 0.5` a quarter lighter, lit from behind).
    let light_alpha = color.a;
    if (draws[this_draw].extra.w > 2.5) {
        color.a = 1.0;
    } else if (draws[this_draw].extra.w > 1.5) {
        if (color.a >= SOLID_ALPHA) {
            discard;
            return vec4<f32>(0.0);
        }
    } else if (draws[this_draw].extra.w > 0.5) {
        if (color.a < SOLID_ALPHA) {
            discard;
            return vec4<f32>(0.0);
        }
    }

    // A marker: unlit, in its material's colour.
    if (draws[this_draw].params.w > 1.5) {
        return vec4<f32>(color_clamp(gam(color.rgb * draws[this_draw].diffuse.rgb)), color.a);
    }
    // Unlit (TXI decal).
    if (draws[this_draw].params.w > 0.5) {
        return vec4<f32>(color_clamp(gam(color.rgb)), color.a);
    }

    if (legacy() && !nm_variant) {
        var base = color.rgb;
        if (env_mapped) {
            var env: vec3<f32>;
            if (draws[this_draw].extra.x > 0.5) {
                env = textureSampleLevel(tex_env_cube, samp_env, env_dir, 0.0).rgb;
            } else {
                env = textureSampleGrad(tex_env, samp_env, env_uv, denv1, denv2).rgb;
            }
            base = mix(base, env, env_level);
        }
        var rgb = base * in.vertex_light;
        if (draws[this_draw].maps2.x > 0.5) {
            let glow = textureSampleGrad(tex_illum, samp0, uv, duv1, duv2).r;
            rgb = base * base * (in.vertex_light + glow);
        }
        return finish_color(in, vec4<f32>(rgb, color.a), baked, fx);
    }

    // Water: small waves crossing it tip its surface this way and that, so
    // what it reflects (the environment, the lights) moves over it. Waves
    // of Moonglow's own, standing in for Enhanced Edition's water shader.
    if (watery) {
        // Where the fragment is in the world: waves there run on from tile
        // to tile (by its texture coordinates, each tile had its own).
        let view_rot = mat3x3<f32>(frame.view[0].xyz, frame.view[1].xyz, frame.view[2].xyz);
        let world = transpose(view_rot) * (in.pos_view - frame.view[3].xyz);
        let t = frame.time.x;
        // Six trains of waves, of lengths and headings that don't repeat
        // together, over ground bent a little so their crests aren't
        // straight: (heading, waves a metre, speed, height).
        let bent = world.xy
            + 0.45 * vec2<f32>(
                sin(world.y * 0.83 + t * 0.31) + sin(world.x * 0.41 - t * 0.17),
                cos(world.x * 0.71 - t * 0.27) + cos(world.y * 0.37 + t * 0.21),
            );
        var slope = vec2<f32>(0.0);
        let trains = array<vec4<f32>, 6>(
            vec4<f32>(0.35, 3.1, 1.3, 0.034),
            vec4<f32>(1.95, 4.3, 1.7, 0.030),
            vec4<f32>(3.60, 5.9, 2.2, 0.024),
            vec4<f32>(5.10, 7.7, 2.8, 0.020),
            vec4<f32>(2.75, 10.3, 3.4, 0.014),
            vec4<f32>(4.40, 13.1, 4.1, 0.010),
        );
        for (var i = 0; i < 6; i = i + 1) {
            let w = trains[i];
            let heading = vec2<f32>(cos(w.x), sin(w.x));
            slope = slope + heading * (cos(dot(bent, heading) * w.y + t * w.z) * w.w);
        }
        n = normalize(n + view_rot * vec3<f32>(-slope, 0.0));
    }

    // Occlusion from the height map's local depth.
    var ao = 1.0;
    var surface_fade = 10.0;
    if (height_mapped) {
        let blur = exp2(max(0.0, 7.0 - log2(max(-in.pos_view.z, 1e-3))));
        let around = height_at(uv, duv1 * blur, duv2 * blur);
        let occlusion = clamp(around - height_at(uv, duv1, duv2), 0.0, 0.9);
        ao = (1.0 - occlusion) * (1.0 - occlusion);
        surface_fade = 1.0 / mix(1.0, 0.1, ao * ao);
    }

    // Material values (SetupSpecularity).
    let albedo = color.rgb * draws[this_draw].diffuse.rgb;
    if (!SAMPLER_BIAS) {
        surface = specularity(uv, duv1, duv2, env_mapped, env_level, watery);
    }
    let spec0 = surface.spec0;
    let rough = surface.rough;
    var metal = clamp(10.0 * spec0 - 0.4, 0.0, 1.0);
    if (draws[this_draw].material.z > 0.0) {
        metal = draws[this_draw].material.z;
    } else if (nm_variant) {
        let m = spec0 * spec0;
        metal = clamp(m / (0.04 + 0.96 * m), 0.0, 1.0);
    }
    var spec_color: vec3<f32>;
    if (draws[this_draw].spec_color.w > 0.5) {
        spec_color = draws[this_draw].spec_color.rgb;
    } else if (legacy()) {
        spec_color = albedo;
    } else if (height_mapped) {
        spec_color = mix(vec3<f32>(1.0), albedo, metal);
    } else {
        let max_albedo = max(albedo.r, max(albedo.g, albedo.b));
        spec_color = mix(vec3<f32>(min(1.0, max_albedo / 0.217638)), albedo, metal);
    }

    // Bend normals facing away from the eye.
    var n_dot_v = dot(n, v);
    if (n_dot_v < 0.0) {
        n = normalize(n - n_dot_v * v);
        n_dot_v = 0.0;
    }
    let r2 = rough * rough;
    let k = rough;
    // Light through transparent surfaces from behind.
    let translucence = 1.0 - light_alpha;

    var acc: Accum;
    acc.ambient = frame.area_ambient.rgb;
    acc.diffuse = vec3<f32>(0.0);
    acc.specular = vec3<f32>(0.0);

    // The area light, then point lights.
    let count = draws[this_draw].light_count.x;
    for (var i = 0u; i <= count; i = i + 1u) {
        var l: vec3<f32>;
        var c: vec3<f32>;
        var att: f32;
        if (i == count) {
            l = normalize(frame.area_dir.xyz);
            c = frame.area_diffuse.rgb;
            att = 1.0;
        } else {
            let light = point(i);
            let to_light = light.pos.xyz - in.pos_view;
            let d2 = dot(to_light, to_light);
            let r_cut2 = abs(light.color.a);
            if (r_cut2 == 0.0 || (!legacy() && d2 > r_cut2)) {
                continue;
            }
            let f = d2 / r_cut2;
            att = attenuation(f);
            if (light.color.a < 0.0) {
                acc.ambient = acc.ambient + light.color.rgb * att;
                continue;
            }
            l = normalize(to_light);
            c = light.color.rgb;
        }
        var n_dot_l = dot(n, l);
        if (translucence > 0.0 && n_dot_l < 0.0) {
            acc.diffuse = acc.diffuse + c * (att * -n_dot_l * translucence);
        }
        // Softened: light reaches a little past the terminator.
        if (n_dot_l <= select(-0.25, 0.0, nm_variant)) {
            continue;
        }
        var a = att;
        if (nm_variant) {
            // No light around corners of the surface itself.
            a = a * clamp(dot(surface_n, l) * surface_fade, 0.0, 1.0);
        }
        a = a * 2.0 * smoothstep(0.0, 2.0, n_dot_l * 0.8 + 0.2);
        n_dot_l = max(n_dot_l, 0.0);
        acc.diffuse = acc.diffuse + c * a;
        // A smooth surface has no rough lobe. At grazing angles the
        // reciprocal below can be infinite even though its weight is zero.
        if (r2 == 0.0) {
            continue;
        }
        let v_dot_h = sqrt(dot(v, l) * 0.5 + 0.5);
        let n_dot_h = clamp((n_dot_l + n_dot_v) * 0.5 / max(v_dot_h, 1e-4), 0.0, 1.0);
        let den = n_dot_h * n_dot_h * (r2 - 1.0) + 1.0;
        let g_l = 1.0 / (n_dot_l * (1.0 - k) + k);
        acc.specular = acc.specular + c * a * (1.0 / (den * den)) * g_l * fresnel(spec0, v_dot_h);
    }

    var ambient = acc.ambient * draws[this_draw].ambient.rgb;
    let diffuse = acc.diffuse * draws[this_draw].diffuse.rgb;
    var specular = vec3<f32>(0.0);
    if (r2 > 0.0) {
        specular = acc.specular * (r2 * 0.25) / (n_dot_v * (1.0 - k) + k);
    }
    let env_spec = mix(fresnel(spec0, n_dot_v), spec0, sqrt(rough));
    var env_sample: vec3<f32>;
    if (draws[this_draw].params.y < 0.0) {
        // Keep a metal's diffuse share, just as with a black environment
        // in the game shaders. Removing the map does not repaint the metal.
        env_sample = vec3<f32>(0.0);
    } else if (draws[this_draw].extra.x > 0.5) {
        // Cube maps: the reflected view in world space.
        // (At the level the direction's derivatives give, worked out here:
        // `textureSampleGrad` on a cube map is written for Metal with 2D
        // gradients, which it refuses.)
        let r = view_to_world * reflect(-v, n);
        let size = f32(textureDimensions(tex_env_cube).x);
        let level = cube_level(r, ddir1, ddir2, size);
        env_sample = lin(textureSampleLevel(tex_env_cube, samp_env, r, level).rgb);
    } else if (SAMPLER_BIAS && !watery) {
        env_sample = lin(reflection);
    } else {
        // Water tips the normal after discards. Use the still surface's
        // derivatives there too. A bias of b scales them by 2^b.
        let at = env_coords(n, in.pos_view);
        let bias = exp2(env_bias(rough));
        env_sample = lin(textureSampleGrad(tex_env, samp_env, at, denv1 * bias, denv2 * bias).rgb);
    }
    specular = specular + (ambient + diffuse) * env_sample * ao * env_spec;
    ambient = ambient * ao;
    var total = draws[this_draw].emissive.rgb + (1.0 - env_spec) * (ambient + diffuse);
    total = max(total, vec3<f32>(0.0));
    if (legacy()) { total = min(total, vec3<f32>(1.0)); }
    var rgb = color.rgb * total;
    if (draws[this_draw].maps2.x > 0.5) {
        rgb = rgb + lin(textureSampleGrad(tex_illum, samp0, uv, duv1, duv2).rgb);
    }
    if (color.a > 0.001 && color.a < 1.0) {
        specular = specular / max(color.a, 0.1);
    }
    rgb = rgb + spec_color * specular;

    // Back to gamma; fog in gamma space.
    return finish_color(in, vec4<f32>(gam(rgb), color.a), baked, fx);
}

fn finish_color(in: VertexOut, color: vec4<f32>, baked: vec4<f32>, fx: u32) -> vec4<f32> {
    var rgb = color.rgb;
    // Baked shading: a lightmap on the second coordinates, else the vertex
    // colors, their shadows eased as the material says.
    if ((fx & 4u) != 0u) {
        rgb = rgb * baked.rgb;
    } else if ((fx & 1u) != 0u) {
        let lit = min(in.color.rgb * (max(draws[this_draw].effect.z, 0.0) + 1.0), vec3<f32>(1.0));
        rgb = rgb * min(lit + max(draws[this_draw].effect.w, 0.0), vec3<f32>(1.0));
    }
    if (frame.fog.x > 0.5) {
        let f = clamp((-in.pos_view.z - frame.fog.y) * frame.fog.w, 0.0, 1.0);
        rgb = mix(rgb, frame.fog_color.rgb, f);
    }
    return vec4<f32>(color_clamp(rgb), color.a);
}
