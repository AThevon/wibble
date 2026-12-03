// A furry kind's materials (docs/tiggy.md, src/render/look.rs): short plush
// fur on its body, ears, arms, legs and tail, its glossy nose, its
// whiskers and its matte prop. No fur is simulated: a velvet look, from the
// jelly's light rig, ramp, edge and tonemap (`shade_jelly`, nothing seen
// through, no glossy coat), a soft sheen at grazing angles, a fuzzy rim
// that catches the light and a centre a touch darker, so the three kinds
// belong to the same app.
//
// The palette on fur: `body` the fur, `freckle` the stripes (mask R),
// `lining` the cream (mask B), `cheek` the blush (mask G) and the tongue,
// `feet` the skin (mask A), `loop_c` the nose; the agate (its
// `Variant::extra[0]`) the whiskers. A recolor sweeps down from the top of
// its head (`geode_distance`).

// `shade_jelly` for what has nothing to see through and no glossy coat
// (`trans` and `thickness` 0, `clearcoat` 0): the same light, ramp, base
// lobe, sheen and edge by theme, without the terms that would weigh
// nothing, so plush costs less than a gummy. The nose and the prop, which
// have a coat, keep `shade_jelly`.
static float3 shade_matte(Jelly s, constant Globals& g) {
    const float3 V = float3(0.0, 0.0, 1.0);
    float3 N = s.N;
    float3 Nd = s.Nd;
    float3 L = g.key_dir.xyz;
    bool dark = g.misc.y > 0.5;
    float nv = saturate(dot(N, V));
    float nl = dot(Nd, L);
    float wrap = saturate((nl + 0.45) / 1.45);
    float ramp = mix(wrap, smoothstep(0.08, 0.92, wrap), 0.6);
    float terminator = smoothstep(0.04, 0.22, wrap) * (1.0 - smoothstep(0.32, 0.56, wrap));
    float3 tint = s.sss * (luma(s.albedo) / max(luma(s.sss), 1e-3));
    float3 albedo = mix(s.albedo, tint, 0.25 * terminator);
    float key_ao = mix(1.0, s.ao, 0.3);
    float3 color = albedo * g.key_col.rgb * g.key_dir.w * ramp * key_ao;
    float up = Nd.y * 0.5 + 0.5;
    float3 hemi = mix(g.ground.rgb * g.ground.w, g.sky.rgb * g.sky.w, up);
    color += s.albedo * hemi * s.ao;
    float nls = dot(N, L);
    if (g.misc.z > 0.5) {
        // The faint base lobe and the sheen (none on Battery, where they
        // would cost more than they show).
        float3 H = normalize(L + V);
        float nh = saturate(dot(N, H));
        float a = s.rough * s.rough;
        float fres = 0.04 + 0.96 * pow(1.0 - saturate(dot(V, H)), 5.0);
        color += g.key_col.rgb * ggx(nh, a) * smith_vis(saturate(nls), max(nv, 1e-3), a) * fres
                 * saturate(nls) * s.spec;
        float vis = 1.0 / max(4.0 * (saturate(nls) + nv - saturate(nls) * nv), 1e-3);
        color += SHEEN * 0.18 * s.sheen * charlie(nh, 0.55) * vis * saturate(nls);
    }
    float f = pow(1.0 - nv, 3.5) * smoothstep(0.02, 0.12, nv);
    if (dark) {
        float boost = 1.0 + 1.2 * smoothstep(0.25, 0.08, luma(s.albedo));
        color += 0.7 * boost * s.rim * f * saturate(nls + 0.6);
        color += g.cool_col.w * g.cool_col.rgb * f * saturate(dot(N, g.cool_dir.xyz) + 0.3) * 2.0;
    } else {
        color *= 1.0 - 0.15 * f;
        color += 0.25 * s.rim * f * saturate(dot(N, g.back_dir.xyz) + 0.3);
    }
    return color;
}

// COLOR_0.b of a limb: which part it is (docs/tiggy.md).
constant float PART_ARM = 0.125;
constant float PART_LEG = 0.375;
constant float PART_TAIL = 0.625;
constant float PART_EAR = 0.875;

static bool is_part(float id, float part) { return abs(id - part) < 0.1; }

// Its tail swells as it puffs (`ctrl_tail.y`), more toward the tip; the
// rest is placed as every creature mesh is.
vertex VOut fur_vertex(uint vid [[vertex_id]],
                       const device Vertex* vertices [[buffer(0)]],
                       constant Globals& g [[buffer(1)]],
                       constant float4x4* skin [[buffer(2)]],
                       constant DrawInfo& info [[buffer(3)]]) {
    Vertex v = vertices[vid];
    float3 p = float3(v.position);
    float3 n = float3(v.normal);
    VOut out;
    out.rest_pos = p;
    out.rest_normal = n;
    int kind = int(info.material.x + 0.5);
    if (kind == 1 && is_part(v.color.z, PART_TAIL) && g.fur.z > 0.0) {
        // Bristling: a bumpy swell, the fur standing up in tufts.
        float tufts = 0.75 + 0.5 * value_noise(p.xy * 90.0 + p.z * 40.0);
        p += n * g.fur.z * 0.022 * smoothstep(0.0, 0.7, v.color.w) * tufts;
    }
    return place_vertex(v, p, n, out, g, skin, info);
}

// The mask atlas (docs/tiggy.md, `masks.tiles`) read inside the tile at
// `lo` (`tile` its size: the body's half, a limb's quarter), kept off
// its border by as much as the filter reaches at this zoom, so no tile
// bleeds into the next along a part's seam (a light line down an arm).
static float4 atlas(texture2d<float> mask, sampler smooth, float2 uv, float2 lo, float2 tile) {
    // A pixel quad across a seam sees the jump to the tile's other side:
    // its derivatives are capped to what a part ever spans (a limb's tile
    // round 12 px at 1x), so it does not read a blurred mip there.
    float2 dx = clamp(dfdx(uv), -0.03, 0.03);
    float2 dy = clamp(dfdy(uv), -0.03, 0.03);
    float2 margin = 0.75 / 1024.0 + 1.5 * max(abs(dx), abs(dy));
    margin = min(margin, tile * 0.25);
    float2 at = clamp(uv, lo + margin, lo + tile - margin);
    return mask.sample(smooth, at, gradient2d(dx, dy));
}

fragment float4 fur_fragment(VOut in [[stage_in]],
                             bool front [[front_facing]],
                             constant Globals& g [[buffer(0)]],
                             constant DrawInfo& info [[buffer(1)]],
                             texture2d<float> mask [[texture(0)]],
                             sampler smooth [[sampler(0)]]) {
    const float3 V = float3(0.0, 0.0, 1.0);
    int kind = int(info.material.x + 0.5);
    float3 N = normalize(in.normal);
    if (!front) N = -N;
    // Derivatives before any branch.
    float2 mouth_uv = float2(in.uv1.x, 1.0 - in.uv1.y);
    float2 mouth_aa = fwidth(mouth_uv);
    // The body's tile is the atlas's lower half; a limb's tile rides in its
    // TEXCOORD_1 (`render::atlas_tiles`): a seam lies on a tile's border.
    float2 tile = kind == 1 ? float2(0.25) : float2(1.0, 0.5);
    float2 tile_lo = kind == 1 ? in.uv1 : floor(min(in.uv0, 0.99999) / tile) * tile;
    float4 m = atlas(mask, smooth, in.uv0, tile_lo, tile);
    float4 mw = fwidth(m);
    // The fur's grain: a soft clumping, faded out where it would be finer
    // than a couple of pixels (no shimmer at desktop size).
    // (None on Battery: too fine to matter at a glance, and not free.)
    float3 q = in.rest_pos * 70.0;
    float fine = g.misc.z > 0.5 ? saturate(1.6 - 2.5 * length(fwidth(q.xy))) : 0.0;
    float clump = fine > 0.0 ? value_noise(q.xy + q.z * 0.6) - 0.5 : 0.0;

    Pal p = palette_at(g, geode_distance(in.rest_pos, g));
    float nv = saturate(dot(N, V));

    Jelly s;
    s.N = N;
    s.Nd = N;
    s.ao = mix(1.0, in.color.r, 0.7);
    s.thickness = 0.0;
    s.trans = 0.0;
    s.sheen = 0.0;
    // Fur: no glossy coat, a broad faint base lobe.
    s.clearcoat = 0.0;
    s.rough = 0.85;
    s.spec = 0.25;
    s.albedo = p.body;
    s.rim = p.rim;
    float fuzz = 1.0;
    float through = 0.0;
    float cream = 0.0;
    float stripe = 0.0;

    if (kind == 5) {
        // The nose: a little glossy, its underside a touch deeper.
        s.albedo = p.loop_c * mix(0.82, 1.0, smoothstep(-0.6, 0.4, in.rest_normal.y));
        s.clearcoat = 0.7;
        s.rough = 0.35;
        s.spec = 0.8;
        s.ao = 1.0;
        fuzz = 0.0;
    } else if (kind == 7) {
        // The prop, a matte pebble of its fixed colour (COLOR_0.r its shade).
        float3 r = in.rest_pos * 60.0;
        float mottle = 0.6 * value_noise(r.xy + r.z) + 0.4 * value_noise(r.zy * 2.1 + 3.0);
        s.albedo = g.prop.rgb * (0.86 + 0.24 * in.color.r) * (0.92 + 0.16 * mottle);
        s.ao = 1.0;
        s.clearcoat = 0.08;
        s.rough = 0.62;
        s.spec = 0.75;
        fuzz = 0.0;
    } else {
        bool limb = kind == 1;
        float part = limb ? in.color.b : -1.0;
        float along = limb ? in.color.a : 0.0;
        // Cream (mask B) under the stripes (mask R: the ruffs are striped
        // over their fluff), the skin (mask A) over all.
        cream = saturate(m.b);
        s.albedo = mix(s.albedo, p.lining, cream);
        // The stripes crisp, their edge a pixel or so soft whatever the zoom.
        float edge = clamp(0.8 * mw.r, 0.1, 0.3);
        stripe = smoothstep(0.5 - edge, 0.5 + edge, m.r);
        s.albedo = mix(s.albedo, p.freckle, stripe);
        float skin_edge = clamp(mw.a, 0.12, 0.3);
        float skin = smoothstep(0.5 - skin_edge, 0.5 + skin_edge, m.a);
        s.albedo = mix(s.albedo, p.feet, skin);
        fuzz = 1.0 - skin;
        if (!limb) {
            // The blush (mask G), and the soft volume of the one round mass
            // for its diffuse light (the face plate, COLOR_0.a, smoother).
            s.albedo = mix(s.albedo, p.cheek, 0.65 * g.fx.x * m.g);
            float3 soft = normalize(in.soft_normal) * (front ? 1.0 : -1.0);
            s.Nd = normalize(mix(N, soft, 0.4));
            fine *= 1.0 - 0.7 * in.color.a;
            // Creases a touch deeper, the fluff rubbed lighter.
            s.albedo *= mix(0.94, 1.03, smoothstep(0.3, 0.8, in.color.g));
        } else {
            if (is_part(part, PART_ARM) || is_part(part, PART_LEG)) {
                // The arms and legs darken softly where they turn away, so a
                // paw over the body of the same fur reads by its outline.
                s.albedo *= mix(0.74, 1.0, smoothstep(0.06, 0.6, nv));
            }
            if (is_part(part, PART_EAR)) {
                // Light through the ear toward its tip, mostly the skin inside.
                through = along * (0.35 + 0.65 * skin);
            }
            if (is_part(part, PART_TAIL)) {
                // A puffed tail is all bristle: a fuzzier, lighter edge.
                fuzz *= 1.0 + 1.6 * g.fur.z;
            }
        }
        s.albedo *= 1.0 + 0.09 * clump * fine * (1.0 - skin);
        s.sheen = 1.2 * (1.0 - skin);
    }
    // A warm terminator, never coloured: fur scatters a little.
    s.sss = s.albedo * float3(1.15, 0.98, 0.85);
    s.trans_tint = s.sss;

    if (info.material.w > 0.5 && in.rest_normal.z > 0.2) {
        Ink ink = cat_mouth_decal(mouth_uv, mouth_aa, g);
        s.albedo = mix(s.albedo, ink.color, ink.alpha);
        s.sheen *= 1.0 - ink.alpha;
        fuzz *= 1.0 - ink.alpha;
    }

    // The wipe's front: a band 15% lighter.
    s.albedo *= 1.0 + 0.15 * p.band;

    float3 color = s.clearcoat > 0.0 ? shade_jelly(s, g) : shade_matte(s, g);
    float3 L = g.key_dir.xyz;
    float nl = dot(N, L);
    bool dark = g.misc.y > 0.5;
    // The light the fur bounces into its shadow side: the sky's, and on
    // the cream (muzzle, ruffs, belly) mostly the warm fur round it, so a
    // pale patch in shadow stays of the coat's family instead of greying.
    float shade = 1.0 - smoothstep(-0.25, 0.45, nl);
    color += s.albedo * g.sky.rgb * 0.10 * s.ao * (1.0 - 0.6 * cream * shade);
    color += s.albedo * p.body * (0.16 * cream * shade) * s.ao;
    // Velvet: the fur's tips catch the light at grazing angles, a soft
    // lighter rim of the fur's own colour (none on the very last pixel)...
    float graze = pow(1.0 - nv, 2.2) * smoothstep(0.0, 0.18, nv);
    // (A lighter tone of the fur: a dark coat's tips never grey.)
    float3 tips = mix(min(s.albedo * 1.5 + 0.015, 1.0), CREAM, 0.25 * saturate(luma(s.albedo) * 3.0));
    float lit_tips = 0.42 * saturate(nl + 0.55) * g.key_dir.w + 0.3 * saturate(dot(N, g.back_dir.xyz) + 0.4) * g.back_dir.w;
    // A dark coat on a dark desktop (Midnight): its tips a lighter tone of
    // its stripes, lit all round, so its outline still reads.
    color += tips * graze * lit_tips * fuzz * (dark ? 1.25 : 1.0) * s.ao;
    float dark_coat = dark ? smoothstep(0.15, 0.05, luma(p.body)) : 0.0;
    if (dark_coat > 0.0) {
        // Only the very outline, a thin lighter tone of its stripes: no
        // haze over the coat.
        float outline = pow(1.0 - nv, 5.0) * smoothstep(0.0, 0.1, nv);
        float3 edge = min(mix(s.albedo, p.freckle, 0.5) * 2.2 + 0.04, 1.0);
        color += edge * outline * 0.55 * dark_coat * fuzz * s.ao;
    }
    // ...and the pile seen head on is a touch deeper, for depth.
    color *= 1.0 - 0.09 * fuzz * pow(nv, 3.0) * saturate(nl + 0.3);
    // The ears glow warm against the light.
    if (through > 0.0) {
        float3 Hb = normalize(g.back_dir.xyz + N * 0.3);
        float back = pow(saturate(dot(V, -Hb)), 2.0) * g.back_dir.w;
        color += p.feet * through * (0.12 + 0.45 * back) * mix(float3(1.0), float3(1.15, 0.9, 0.8), 0.5);
    }
    // Its glint (`ctrl_fx.y`, eased: `CrystalLight`): a warm sheen over the
    // fur, proud; over 1, a band of light sweeping across it from its left
    // to its right (`ctrl_fx.z` the phase). A sheen on top of the coat, not
    // a wash over it: it brightens each colour by a share of itself (a
    // stripe stays as much darker than the fur round it), mostly at grazing
    // angles and in the light's lobe, and only the band's crest gets a
    // touch of white, off the stripes.
    float glint = g.crystal.x;
    float crest = 0.0;
    if (g.fx.z >= 0.0) {
        float at = mix(0.5, -0.5, g.fx.z);
        float band = exp(-pow((in.rest_pos.x - at + 0.25 * (in.rest_pos.y - 0.45)) / 0.07, 2.0));
        glint = g.fx.y * (0.3 + 1.1 * band);
        crest = g.fx.y * band;
    }
    float lobe = pow(saturate(dot(N, normalize(L + V))), 6.0);
    float3 warm = s.albedo * float3(1.1, 1.0, 0.86);
    color += warm * glint * fuzz * (0.12 + 0.55 * graze + 0.35 * lobe) * s.ao;
    color += SHEEN * crest * fuzz * (1.0 - stripe) * (0.04 + 0.12 * graze + 0.1 * lobe) * s.ao;
    color = tonemap(color);
    return float4(color, 1.0);
}

// ---------------------------------------------------------------- whiskers

struct Hair {
    float4 position [[position]];
    float across;      // -1 .. 1 over the drawn ribbon
    float width_px;    // its half width drawn, pixels
    float cover;       // how much of that the real ribbon covers
    float d;           // the recolor's distance
    float lit;
};

// A whisker's ribbon (TEXCOORD_1: the way from its middle to this side,
// `render::hairline`): never drawn thinner than about a pixel and a half,
// and faded by as much as it was widened, so at 1x a whisker is a faint
// hairline that holds still instead of breaking into dashes.
vertex Hair whisker_vertex(uint vid [[vertex_id]],
                           const device Vertex* vertices [[buffer(0)]],
                           constant Globals& g [[buffer(1)]],
                           constant float4x4* skin [[buffer(2)]]) {
    Vertex v = vertices[vid];
    float3 p = float3(v.position);
    float2 half_w = float2(v.uv1);
    float3 mid = p - float3(half_w, 0.0);
    float4 w = float4(v.weights);
    float4 j = float4(v.joints);
    float total = w.x + w.y + w.z + w.w;
    float4x4 M = float4x4(1.0);
    if (total > 1e-4) {
        w /= total;
        M = skin[int(j.x)] * w.x + skin[int(j.y)] * w.y + skin[int(j.z)] * w.z + skin[int(j.w)] * w.w;
    }
    float4 side = g.view * (g.model * (M * float4(p, 1.0)));
    float4 centre = g.view * (g.model * (M * float4(mid, 1.0)));
    float2 out_dir = side.xy - centre.xy;
    float half_px = length(out_dir) * g.viewport.z;
    float drawn = max(half_px, 0.75);
    float2 dir = out_dir / max(length(out_dir), 1e-6);
    side.xy = centre.xy + dir * drawn / max(g.viewport.z, 1e-3);
    // A little in front of the muzzle it grows from.
    side.z += 0.002 * g.viewport.w;
    Hair out;
    out.position = g.proj * side;
    out.across = half_w.y >= 0.0 ? 1.0 : -1.0;
    out.width_px = drawn;
    out.cover = half_px / drawn;
    out.d = geode_distance(p, g);
    float3 n = normalize((g.normal_mat * float4(0.0, 0.0, 1.0, 0.0)).xyz);
    out.lit = 0.8 + 0.2 * saturate(dot(n, g.key_dir.xyz) + 0.5);
    return out;
}

fragment float4 whisker_fragment(Hair in [[stage_in]], constant Globals& g [[buffer(0)]]) {
    // Antialiased across: the pixels from its edge.
    float edge = saturate((1.0 - abs(in.across)) * in.width_px + 0.25);
    float alpha = edge * min(in.cover, 1.0) * 0.95;
    if (alpha <= 0.002) discard_fragment();
    float3 whisker = g.agate.rgb;
    if (g.recolor.y > 0.5) {
        float w = 1.0 - smoothstep(g.recolor.x - 0.08, g.recolor.x, in.d);
        whisker = mix(g.old_agate.rgb, whisker, w);
    }
    float3 light = g.key_col.rgb * g.key_dir.w * 0.78 + g.sky.rgb * g.sky.w * 0.5;
    float3 color = tonemap(whisker * light * in.lit);
    return float4(color * alpha, alpha);
}
