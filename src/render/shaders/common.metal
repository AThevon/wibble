// The creature's shaders, compiled at runtime (src/render/mod.rs) with
// newLibraryWithSource, so the build needs no Xcode. The files are joined in
// this order: common, creature, stone, fur, melow, sprig, film, fx, toy.
//
// Spaces: "creature" is glTF meters (Y up, facing +Z); "window" is points
// with y up, after `model`; "view" is window points pitched 6 degrees down,
// looking along -Z, so V is always (0, 0, 1). Lighting is linear, each
// surface is tonemapped (Khronos PBR Neutral) as it is shaded, blended
// premultiplied, resolved in linear and encoded to sRGB by the last pass.

#include <metal_stdlib>
using namespace metal;

// Mirrors render::uniforms::Globals field for field.
struct Globals {
    float4x4 model;
    float4x4 view;
    float4x4 proj;
    float4x4 normal_mat;
    float4 viewport;   // px w, px h, px per pt, pt per m
    float4 misc;       // time, dark, quality, mirror
    float4 flags;      // dual depth, ripple count
    float4 view_obj;
    float4 key_dir;    // xyz toward the light, w intensity
    float4 key_col;
    float4 back_dir;
    float4 back_col;
    float4 sky;        // rgb, w intensity
    float4 ground;
    float4 cool_dir;
    float4 cool_col;   // w intensity (dark theme only)
    float4 body;
    float4 freckle;
    float4 lining;
    float4 cheek;
    float4 feet;
    float4 loop_c;
    float4 iris_l;
    float4 iris_r;
    float4 sss;
    float4 rim;
    float4 lid_line;
    float4 freckle_glow;
    float4 gaze;       // x, y, pupil radius, wet
    float4 lid_l;      // upper, lower, shape, tilt
    float4 lid_r;
    float4 mouth;      // shape, open, curve, chew phase
    float4 fx;         // blush, freckles, chase (-1 none), inner light
    float4 film;       // coverage, bulge, mode, pop age (-1 none)
    float4 film2;      // pop origin uv, has flash
    float4 flash;
    float4 inner;      // position, strength
    float4 ripple_a[4];
    float4 ripple_b[4];
    float4 shadow;     // centre x, ground y, scale, alpha
    float4 shadow2;    // foot alpha, half width, half height, foot spacing (pt)
    float4 recolor;    // progress, running, unused, unused
    float4 old[12];    // the coat it leaves: body .. freckle_glow
    float4 agate;      // a mineral's agate band (mask R), linear
    float4 bowl;       // its geode's bowl (mask A)
    float4 old_agate;  // the ones a recolor leaves
    float4 old_bowl;
    float4 crystal;    // the crystals' light, eased: level, flicker, twinkle, flash
    float4 geode;      // the geode at rest (creature m), dull
    float4 look;       // mineral, breathe
    float4 dust;       // the dust it raises, linear
    float4 fur;        // furry, pupil slit, tail puff, unused
    float4 prop;       // a prop's fixed colour, linear
    float4 fruit;      // fruity, lens glint (0..2), lens see-through, unused
    float4 lens;       // a fruity kind's lens glass, linear
    float4 lens_sky;   // the sky its lenses mirror
    float4 speckle;    // its speckles' colour, w how far the rind mixes to it
    float4 juice;      // its juice box's carton, label band, straw
    float4 juice_label;
    float4 straw;
    float4 plant;      // potted, glaze, bloom open, bloom pollen
    float4 heart;      // a potted plant's flower heart, w the glaze a recolor leaves
    float4 old_heart;  // the heart a recolor leaves
    float4 pollen;     // its pollen, linear
    float4 water;      // its water
    float4 crumb;      // its soil's crumbs
};

// The colours a point wears (docs/creature.md), and how much of the recolor's light
// band (docs/creature.md) lies on it.
struct Pal {
    float3 body;
    float3 freckle;
    float3 lining;
    float3 cheek;
    float3 feet;
    float3 loop_c;
    float3 iris_l;
    float3 iris_r;
    float3 sss;
    float3 rim;
    float3 lid_line;
    float3 glow;
    float band;
};

// The palette at hole distance `d` (COLOR_0.A: 0 on the tunnel's wall, 1
// on the outer edge): the new coat where the wipe has passed (d under its
// progress), the old one beyond, and a band 15% lighter 0.04 wide between.
Pal palette_at(constant Globals& g, float d) {
    Pal p;
    p.body = g.body.rgb;
    p.freckle = g.freckle.rgb;
    p.lining = g.lining.rgb;
    p.cheek = g.cheek.rgb;
    p.feet = g.feet.rgb;
    p.loop_c = g.loop_c.rgb;
    p.iris_l = g.iris_l.rgb;
    p.iris_r = g.iris_r.rgb;
    p.sss = g.sss.rgb;
    p.rim = g.rim.rgb;
    p.lid_line = g.lid_line.rgb;
    p.glow = g.freckle_glow.rgb;
    p.band = 0.0;
    if (g.recolor.y < 0.5) return p;
    float t = g.recolor.x;
    // A soft front, 0.08 wide: a sharp one read as a sticker peeling.
    float w = 1.0 - smoothstep(t - 0.08, t, d);
    p.body = mix(g.old[0].rgb, p.body, w);
    p.freckle = mix(g.old[1].rgb, p.freckle, w);
    p.lining = mix(g.old[2].rgb, p.lining, w);
    p.cheek = mix(g.old[3].rgb, p.cheek, w);
    p.feet = mix(g.old[4].rgb, p.feet, w);
    p.loop_c = mix(g.old[5].rgb, p.loop_c, w);
    p.iris_l = mix(g.old[6].rgb, p.iris_l, w);
    p.iris_r = mix(g.old[7].rgb, p.iris_r, w);
    p.sss = mix(g.old[8].rgb, p.sss, w);
    p.rim = mix(g.old[9].rgb, p.rim, w);
    p.lid_line = mix(g.old[10].rgb, p.lid_line, w);
    p.glow = mix(g.old[11].rgb, p.glow, w);
    float band = saturate(1.0 - abs(d - (t - 0.04)) / 0.045);
    p.band = band * band * (3.0 - 2.0 * band);
    return p;
}

// Hole distance for the parts without COLOR_0.A (feet, nubs, antenna,
// eyes), from where the point sits at rest, fitted to the body's: the
// hole's rim is 0, the eyes and feet about 0.75, the nubs and antenna 1.
float hole_distance(float3 rest_pos) {
    return saturate((length(rest_pos.xy - float2(0.0, 0.31)) - 0.125) / 0.25);
}

// A mineral's (stone.metal): the distance from its geode, where a recolor
// starts, 0 .. 1.
float geode_distance(float3 rest_pos, constant Globals& g) {
    return saturate((distance(rest_pos, g.geode.xyz) - 0.10) / 0.55);
}

struct DrawInfo {
    float4 material;   // kind, side, masks, decal
    float4 options;    // ripples, film bulge, stone lids
};

struct Vertex {
    packed_float3 position;
    packed_float3 normal;
    packed_float2 uv0;
    packed_float2 uv1;
    packed_float4 color;
    packed_float4 joints;
    packed_float4 weights;
};

constant float PI = 3.14159265;

// docs/creature.md, fixed colours, linear.
constant float3 INK = float3(0.0086, 0.0070, 0.0242);       // #17142B
constant float3 CREAM = float3(1.0, 0.9301, 0.8388);        // #FFF7EC
constant float3 PLUM = float3(0.1046, 0.0168, 0.0513);      // #5B2340
constant float3 SOAP = float3(0.8069, 0.9047, 1.0);         // #E8F4FF
constant float3 SHADOW = float3(0.0103, 0.0091, 0.0296);    // #1A1830
constant float3 SHEEN = float3(1.0, 0.8963, 0.7913);        // #FFF3E6

float luma(float3 c) { return dot(c, float3(0.2126, 0.7152, 0.0722)); }

// Khronos PBR Neutral.
float3 tonemap(float3 color) {
    const float start = 0.8 - 0.04;
    const float desaturation = 0.15;
    float x = min(color.r, min(color.g, color.b));
    float offset = x < 0.08 ? x - 6.25 * x * x : 0.04;
    color -= offset;
    float peak = max(color.r, max(color.g, color.b));
    if (peak < start) return max(color, 0.0);
    const float d = 1.0 - start;
    float new_peak = 1.0 - d * d / (peak + d - start);
    color *= new_peak / peak;
    float g = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
    return mix(color, float3(new_peak), g);
}

float hash12(float2 p) {
    float3 p3 = fract(float3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float value_noise(float2 p) {
    float2 i = floor(p);
    float2 f = fract(p);
    // Quintic: no grid creases once the film's colours amplify it.
    float2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float a = hash12(i);
    float b = hash12(i + float2(1, 0));
    float c = hash12(i + float2(0, 1));
    float d = hash12(i + float2(1, 1));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(float2 p, int octaves) {
    float sum = 0.0;
    float amp = 0.5;
    float norm = 0.0;
    for (int i = 0; i < octaves; i++) {
        sum += amp * value_noise(p);
        norm += amp;
        p = float2x2(1.6, 1.2, -1.2, 1.6) * p + 7.3;
        amp *= 0.5;
    }
    return sum / norm;
}

// Coverage of a shape at signed distance `d` (negative inside), `w` the
// width of a pixel in the same units.
float cover(float d, float w) { return saturate(0.5 - d / max(w, 1e-6)); }

float seg_dist(float2 p, float2 a, float2 b) {
    float2 pa = p - a;
    float2 ba = b - a;
    float h = saturate(dot(pa, ba) / max(dot(ba, ba), 1e-12));
    return length(pa - ba * h);
}

// Distance to the parabola y = c + k (1 - (x / hw)^2), x in -hw..hw.
float parabola_dist(float2 p, float hw, float c, float k) {
    float best = 1e9;
    float2 prev = float2(-hw, c);
    for (int i = 1; i <= 12; i++) {
        float x = -hw + 2.0 * hw * float(i) / 12.0;
        float2 next = float2(x, c + k * (1.0 - (x / hw) * (x / hw)));
        best = min(best, seg_dist(p, prev, next));
        prev = next;
    }
    return best;
}

// Approximate signed distance to an ellipse with radii r.
float ellipse_sd(float2 p, float2 r) {
    float k0 = length(p / r);
    float k1 = length(p / (r * r));
    return k0 * (k0 - 1.0) / max(k1, 1e-6);
}

// Soap film reflectance for a film `t` nm thick seen at cos(angle) `cos_i`
// (docs/creature.md: water, n = 1.33).
float3 thin_film(float t, float cos_i) {
    float sin2 = 1.0 - cos_i * cos_i;
    float cos_t = sqrt(max(1.0 - sin2 / (1.33 * 1.33), 0.0));
    float3 lambda = float3(650.0, 540.0, 450.0);
    return 0.5 + 0.5 * cos(4.0 * PI * 1.33 * t * cos_t / lambda);
}

// Normalized GGX: 1 at the peak, for shaped highlights.
float ggx_shape(float nh, float a) {
    float a2 = a * a;
    float d = nh * nh * (a2 - 1.0) + 1.0;
    return (a2 * a2) / (d * d);
}

float ggx(float nh, float a) {
    float a2 = a * a;
    float d = nh * nh * (a2 - 1.0) + 1.0;
    return a2 / (PI * d * d);
}

float smith_vis(float nl, float nv, float a) {
    float k = a * 0.5;
    return 0.25 / max((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k), 1e-4);
}

float charlie(float nh, float r) {
    float inv = 1.0 / r;
    float sin2 = max(1.0 - nh * nh, 1e-4);
    return (2.0 + inv) * pow(sin2, inv * 0.5) / (2.0 * PI);
}

// What the gummy body shader needs of one surface point (docs/creature.md).
struct Jelly {
    float3 albedo;
    float3 N;          // view space: highlights, reflections, the edge
    float3 Nd;         // view space: the diffuse light (the soft volume)
    float ao;
    float thickness;   // meters along the view
    float sheen;       // mask
    float trans;       // transmission factor
    float3 trans_tint; // what light turns into inside (the sss tint, mostly)
    float3 sss;        // the coat's sss tint, and its rim tint
    float3 rim;
    float clearcoat;   // shaped highlight factor
    float rough;       // base GGX roughness
    float spec;        // base and coat scale (0 on ink)
};

// The studio the creature's glossy coat reflects: a bright sky above, a
// warm floor below, and one big soft window up on the key side. Stylized,
// in the light rig's colours, so the coat reads as a toy's.
float3 studio(float3 R, constant Globals& g) {
    float sky = smoothstep(-0.25, 0.55, R.y);
    float3 env = mix(g.ground.rgb * 0.18, g.sky.rgb * 0.75, sky);
    float2 w = float2(R.x + 0.42, R.y - 0.52);
    float window = smoothstep(0.30, 0.18, length(max(abs(w) - float2(0.16, 0.10), 0.0)) + 0.02);
    env += g.key_col.rgb * window * 1.4 * step(0.0, R.z);
    return env;
}

// Linear lit colour of a jelly point, before the tonemap.
float3 shade_jelly(Jelly s, constant Globals& g) {
    const float3 V = float3(0.0, 0.0, 1.0);
    float3 N = s.N;
    float3 Nd = s.Nd;
    float3 L = g.key_dir.xyz;
    float3 Lb = g.back_dir.xyz;
    bool dark = g.misc.y > 0.5;
    float nv = saturate(dot(N, V));
    float nl = dot(Nd, L);

    // 1. Wrap diffuse through a soft stylized ramp, the terminator tinted
    // toward the sss tint (docs/creature.md: 25%), the shadow side kept saturated: the
    // light scattered inside comes out coloured, never grey.
    float wrap = saturate((nl + 0.45) / 1.45);
    float ramp = mix(wrap, smoothstep(0.08, 0.92, wrap), 0.6);
    float terminator = smoothstep(0.04, 0.22, wrap) * (1.0 - smoothstep(0.32, 0.56, wrap));
    float3 tint = s.sss * (luma(s.albedo) / max(luma(s.sss), 1e-3));
    float3 albedo = mix(s.albedo, tint, 0.25 * terminator);
    // Contact shadows where parts meet and inside the tunnel, softly on the key.
    float key_ao = mix(1.0, s.ao, 0.3);
    float3 color = albedo * g.key_col.rgb * g.key_dir.w * ramp * key_ao;

    // 7. Hemisphere ambient, occluded.
    float up = Nd.y * 0.5 + 0.5;
    float3 hemi = mix(g.ground.rgb * g.ground.w, g.sky.rgb * g.sky.w, up);
    color += s.albedo * hemi * s.ao;
    color += s.trans_tint * s.albedo * 0.3 * (1.0 - ramp) * s.ao * min(s.trans, 1.0);

    // 3. Transmission: thin parts glow with the sss tint.
    // A floor on the thickness keeps silhouettes from turning all tint.
    // Thin parts (the pillars, the porthole's rim, the nubs) glow against
    // the back light: a gummy, not satin plastic.
    float T = exp(-max(s.thickness, 0.04) * 4.8) * s.trans;
    float3 Hb = normalize(Lb + N * 0.3);
    float through = pow(saturate(dot(V, -Hb)), 2.5) * g.back_dir.w;
    color += s.trans_tint * T * (1.3 * through * g.back_col.rgb + 0.3 * g.key_col.rgb);
    // ...and the thick core holds its light in: a touch darker.
    color *= 1.0 - 0.1 * smoothstep(0.18, 0.45, s.thickness);

    // The light that went in on the key side gathers and comes out low on
    // the far side, as in a gummy or a marble: a soft inner glow opposite
    // the highlight, in the sss tint (only where the volume faces us).
    float3 out_dir = normalize(float3(-L.x, -0.45 * L.y, 0.85));
    float gather = smoothstep(0.45, 0.95, dot(Nd, out_dir)) * smoothstep(0.1, 0.5, dot(Nd, V));
    color += s.trans_tint * gather * 0.22 * min(s.trans, 1.3) * s.ao;

    // 4. Specular: a soft base lobe and one or two crisp shaped highlights.
    float nls = dot(N, L);
    float3 H = normalize(L + V);
    float nh = saturate(dot(N, H));
    float a = s.rough * s.rough;
    float fres = 0.04 + 0.96 * pow(1.0 - saturate(dot(V, H)), 5.0);
    color += g.key_col.rgb * ggx(nh, a) * smith_vis(saturate(nls), max(nv, 1e-3), a) * fres
             * saturate(nls) * s.spec;
    float coat = smoothstep(0.55, 0.62, ggx_shape(nh, 0.24) * saturate(nls + 0.1)) * 0.9;
    float3 Hb2 = normalize(Lb + V);
    float back_coat = smoothstep(0.6, 0.7, ggx_shape(saturate(dot(N, Hb2)), 0.13)
                                 * saturate(dot(N, Lb) + 0.2)) * 0.45;
    color += (coat * g.key_col.rgb + back_coat * g.back_col.rgb) * s.clearcoat * s.spec;

    // The glossy coat reflects the studio, mostly at grazing angles.
    float3 R = reflect(-V, N);
    float coat_f = 0.04 + 0.96 * pow(1.0 - nv, 5.0);
    color += studio(R, g) * coat_f * 0.55 * s.clearcoat * s.spec * mix(0.6, 1.0, s.ao);

    // 5. Peach fuzz sheen on the crown.
    float vis = 1.0 / max(4.0 * (saturate(nls) + nv - saturate(nls) * nv), 1e-3);
    color += SHEEN * 0.18 * s.sheen * charlie(nh, 0.55) * vis * saturate(nls);

    // 6. The edge, by theme: never an outline, the last pixel not the brightest.
    float f = pow(1.0 - nv, 3.5) * smoothstep(0.02, 0.12, nv);
    if (dark) {
        // A dark coat (Midnight) on a dark desktop needs more of its rim to
        // stand out: up to twice as much, as the coat darkens.
        float boost = 1.0 + 1.2 * smoothstep(0.25, 0.08, luma(s.albedo));
        color += 0.7 * boost * s.rim * f * saturate(nls + 0.6);
        color += g.cool_col.w * g.cool_col.rgb * f * saturate(dot(N, g.cool_dir.xyz) + 0.3) * 2.0;
    } else {
        color *= 1.0 - 0.15 * f;
        color += 0.25 * s.rim * f * saturate(dot(N, Lb) + 0.3);
    }
    return color;
}

float3 linear_to_srgb(float3 c) {
    c = saturate(c);
    return select(1.055 * pow(c, float3(1.0 / 2.4)) - 0.055, c * 12.92, c <= 0.0031308);
}
