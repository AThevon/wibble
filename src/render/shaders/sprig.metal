// A potted plant's materials (docs/sprig.md, src/render/look.rs): a clay
// pot (a matte fired clay with a fine grain and a soft powdery sheen where
// it is raw, a glaze over it as glossy as its variant says: a sealed satin
// on a terracotta, a glassy coat with a crisp highlight on a glazed pot; a
// stone pot speckled), its painted band, its hairline cracks and its blush;
// dark crumbly soil; clay limbs; a satin stem a little fibrous; leaves
// waxy on top and paler under, veined, lit through from behind; a bud with
// its flower's heart and soft petals a little see-through. The jelly's
// light rig, ramp, edge by theme and tonemap (`shade_matte`, `shade_jelly`),
// nothing seen through the pot, no thickness pass, no ripples: one family
// with the others.
//
// The palette on a plant: `body` the pot, `freckle` the band (mask B),
// `lining` the soil, `cheek` the blush (mask G) and the tongue, `feet` the
// limbs, `loop_c` the stem and the calyx; the agate and the bowl (its
// `Variant::extra`) the leaves and the petals; `g.heart` its flower's
// heart and `g.plant.y` its glaze, its variant's. A recolor sweeps down
// from the top of its plant (`geode_distance`).

// COLOR_0.b of a part (docs/sprig.md).
constant float PLANT_ARM = 0.125;
constant float PLANT_HAND = 0.25;
constant float PLANT_LEG = 0.375;

// Its leaves (`Variant::extra[0]`, the agate's slot) or its petals
// (`extra[1]`, the bowl's) at recolor distance `d`, as `palette_at`.
static float3 plant_extra(constant Globals& g, float d, bool petal) {
    float3 now = petal ? g.bowl.rgb : g.agate.rgb;
    if (g.recolor.y < 0.5) return now;
    float w = 1.0 - smoothstep(g.recolor.x - 0.08, g.recolor.x, d);
    return mix(petal ? g.old_bowl.rgb : g.old_agate.rgb, now, w);
}

// Its flower's heart and its pot's glaze at recolor distance `d`.
static float3 plant_heart(constant Globals& g, float d) {
    if (g.recolor.y < 0.5) return g.heart.rgb;
    float w = 1.0 - smoothstep(g.recolor.x - 0.08, g.recolor.x, d);
    return mix(g.old_heart.rgb, g.heart.rgb, w);
}

static float plant_glaze(constant Globals& g, float d) {
    if (g.recolor.y < 0.5) return g.plant.y;
    float w = 1.0 - smoothstep(g.recolor.x - 0.08, g.recolor.x, d);
    return mix(g.heart.w, g.plant.y, w);
}

// Value noise laid round a part (`rp` rest position, `n` rest normal):
// each axis's plane weighted by how much the surface faces it, so it never
// streaks where a plane would meet the surface edge on.
static float tri_noise(float3 rp, float3 n, float scale) {
    float3 w = pow(abs(n), float3(4.0));
    w /= max(w.x + w.y + w.z, 1e-4);
    float3 p = rp * scale;
    return value_noise(p.zy) * w.x + value_noise(p.xz + 17.0) * w.y + value_noise(p.xy + 31.0) * w.z;
}

// How grey a colour is, 0 (vivid) .. 1 (grey).
static float greyness(float3 c) {
    float hi = max(c.r, max(c.g, c.b));
    float lo = min(c.r, min(c.g, c.b));
    return 1.0 - (hi - lo) / max(hi, 1e-3);
}

// A stone pot (its clay grey: a moss pot's, not a terracotta's nor a
// charcoal's): speckled, its clay mottled a little more.
static float stone_pot(float3 pot) {
    return smoothstep(0.62, 0.8, greyness(pot)) * smoothstep(0.1, 0.22, luma(pot));
}

// The mouth on a pot: the jelly's shapes, its line a light tone of the
// stem on a dark pot (a charcoal's), so it reads.
static Ink plant_mouth(float2 m, float2 aa, float3 stem, float3 pot, constant Globals& g) {
    Ink ink = mouth_decal(m, aa, g);
    if (ink.alpha > 0.0) {
        float line = 1.0 - saturate(distance(ink.color, INK) * 12.0);
        float dark = 1.0 - smoothstep(0.06, 0.14, luma(pot));
        ink.color = mix(ink.color, mix(stem, CREAM, 0.6), line * dark);
    }
    return ink;
}

fragment float4 plant_fragment(VOut in [[stage_in]],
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
    // The pot's tile is the atlas's lower half; a part's rides in its
    // TEXCOORD_1 (`render::atlas_tiles`). The bud has none.
    bool body = kind == 0;
    bool tiled = kind == 1 || kind == 2 || kind == 8 || kind == 12 || kind == 14;
    float2 tile = tiled ? float2(0.25) : float2(1.0, 0.5);
    float2 tile_lo = tiled ? in.uv1 : floor(min(in.uv0, 0.99999) / tile) * tile;
    float4 m = (body || tiled) ? atlas(mask, smooth, in.uv0, tile_lo, tile) : float4(0.0);
    float4 mw = fwidth(m);
    // Where the part is in its tile, 0..1 (a leaf's across and along).
    float2 local = tiled ? saturate((in.uv0 - tile_lo) / tile) : in.uv0;
    // What is finer than a couple of pixels fades out (no shimmer at
    // desktop size); none of it on Battery.
    bool full = g.misc.z > 0.5;
    float3 q = in.rest_pos * 260.0;
    float fine = full ? saturate(1.4 - 1.4 * length(fwidth(q.xy))) : 0.0;
    float3 P = float3(in.position.x, -in.position.y, -in.depth_m * g.viewport.w * g.viewport.z);
    float m_per_px = 1.0 / max(g.viewport.w * g.viewport.z, 1e-3);

    float d = geode_distance(in.rest_pos, g);
    Pal p = palette_at(g, d);
    float nv = saturate(dot(N, V));
    float sun = g.fx.y;
    float wet = g.fx.w;

    Jelly s;
    s.N = N;
    s.Nd = N;
    s.ao = mix(1.0, in.color.r, 0.6);
    s.thickness = 0.0;
    s.trans = 0.0;
    s.sheen = 0.0;
    s.clearcoat = 0.0;
    s.rough = 0.75;
    s.spec = 0.3;
    s.albedo = p.body;
    s.rim = p.rim;
    // Its gloss (0 matte .. 1 a glassy glaze) and how crisp its highlight
    // is; a fired clay's powdery sheen; light through it (a leaf, a petal);
    // its own light (a sunlit glow, a heart dusted with pollen).
    float gloss = 0.0;
    float crisp = 0.0;
    float powder = 0.0;
    float through = 0.0;
    float3 through_col = float3(0.0);
    float3 glow = float3(0.0);

    if (body) {
        float face = in.color.a;
        float rim_part = in.color.b;
        float glaze = plant_glaze(g, d);
        // The glaze (mask R): the dipped part, its edge a soft drip line.
        float glazed = smoothstep(0.3, 0.7, m.r);
        // The clay's grain and its firing's soft clouds (none on Battery).
        float grain = fine > 0.0 ? (tri_noise(in.rest_pos, in.rest_normal, 260.0) - 0.5) * fine : 0.0;
        float clouds = full ? tri_noise(in.rest_pos, in.rest_normal, 9.0) - 0.5 : 0.0;
        float stone = stone_pot(p.body);
        float3 clay = p.body * (1.0 + 0.07 * clouds * (1.0 + stone));
        // Raw (under the glaze line): the clay a touch deeper and drier;
        // under a glassy glaze the foot is the bare biscuit, a warm pale
        // clay of its own.
        float3 biscuit = mix(p.body * 0.86, float3(0.74, 0.58, 0.42), 0.9 * smoothstep(0.6, 0.95, glaze));
        s.albedo = mix(biscuit, clay, glazed);
        // The glaze pools where it stops: a thin deeper line along the drips.
        float pool = smoothstep(0.25, 0.55, m.r) * (1.0 - smoothstep(0.55, 0.9, m.r));
        s.albedo *= 1.0 - 0.22 * pool * glaze;
        // The grain shows on the raw clay, less under the glaze, never on
        // the face.
        s.albedo *= 1.0 + 0.10 * grain * (1.0 - 0.7 * glazed * glaze) * (1.0 - 0.6 * face);
        if (stone > 0.0) {
            // A stone pot's speckles: dark flecks and a few pale ones,
            // faded where finer than a pixel.
            float2 sp = in.rest_pos.xy * 70.0;
            float spw = saturate(1.6 - 1.2 * length(fwidth(sp)));
            float n1 = tri_noise(in.rest_pos, in.rest_normal, 70.0);
            float n2 = tri_noise(in.rest_pos + 0.37, in.rest_normal, 119.0);
            float darkf = smoothstep(0.80, 0.88, n1) * spw;
            float pale = smoothstep(0.84, 0.92, n2) * spw;
            s.albedo = mix(s.albedo, s.albedo * 0.55, 0.8 * darkf * stone * (1.0 - 0.7 * face));
            s.albedo = mix(s.albedo, mix(s.albedo, CREAM, 0.45), 0.7 * pale * stone * (1.0 - 0.7 * face));
        }
        // Its convexity: the ridges a touch lighter, the creases deeper.
        s.albedo *= mix(0.93, 1.03, smoothstep(0.25, 0.75, in.color.g));
        // The rolled rim a touch lighter on its edge, darker inside the pot.
        float inside = smoothstep(0.05, -0.2, dot(normalize(in.rest_normal.xz + 1e-5), normalize(in.rest_pos.xz + 1e-5)));
        s.albedo *= mix(1.0, mix(1.06, 0.72, inside), rim_part);
        // Hairline cracks (mask A), a darker tone, off the face.
        s.albedo *= 1.0 - 0.32 * smoothstep(0.2, 0.7, m.a) * (1.0 - face);
        // The painted band (mask B), crisp-ish, a touch glossier.
        float edge = clamp(1.2 * mw.b, 0.06, 0.3);
        float band = smoothstep(0.5 - edge, 0.5 + edge, m.b);
        s.albedo = mix(s.albedo, p.freckle * (1.0 + 0.04 * grain), band);
        // Wet after a watering: the raw clay darker, the glaze untouched.
        s.albedo *= 1.0 - 0.25 * wet * (1.0 - glazed * smoothstep(0.3, 0.8, glaze));
        // The blush (mask G) grows from the cheeks' middle as it deepens,
        // nearly opaque inside a short soft edge.
        float grow = 1.0 - 0.75 * g.fx.x;
        float blush = smoothstep(grow - 0.22, grow + 0.12, m.g) * min(g.fx.x * 3.0, 1.0);
        s.albedo = mix(s.albedo, p.cheek, 0.92 * blush);
        s.ao = mix(1.0, in.color.r, 0.7);
        gloss = glazed * glaze;
        gloss = max(gloss, 0.35 * band);
        gloss = max(gloss, 0.45 * wet * (1.0 - glazed));
        crisp = smoothstep(0.4, 0.85, glaze) * glazed * (1.0 - 0.8 * band);
        powder = 1.0 - gloss;
        // Basking: the pot warmed by the sun.
        glow = p.body * float3(1.0, 0.75, 0.45) * 0.07 * sun;
    } else if (kind == 1) {
        // The limbs: the pot's clay a deeper tone, matte and grained, the
        // soles (mask B in the feet's tile) lighter; a touch darker where
        // they turn away, so a mitten over the pot reads by its edge.
        float part = in.color.b;
        float grain = fine > 0.0 ? (value_noise(q.xy * 1.3 + q.z * 0.7) - 0.5) * fine : 0.0;
        float sole = smoothstep(0.35, 0.65, m.b);
        s.albedo = mix(p.feet, min(p.feet * 1.3 + 0.02, 1.0), sole) * (1.0 + 0.08 * grain);
        if (abs(part - PLANT_ARM) < 0.06 || abs(part - PLANT_LEG) < 0.06 || abs(part - PLANT_HAND) < 0.06) {
            s.albedo *= mix(0.74, 1.0, smoothstep(0.05, 0.6, nv));
        }
        s.ao = mix(1.0, in.color.r, 0.6);
        gloss = 0.12;
        powder = 0.8;
    } else if (kind == 2) {
        // The stem and the petioles: a fresh green, satin, fine fibres
        // along it; a touch paler where it leaves the soil.
        float2 f = float2(local.x * 40.0, local.y * 3.0);
        float fibre = fine > 0.0 ? (value_noise(f) - 0.5) * saturate(1.5 - 1.2 * length(fwidth(f))) : 0.0;
        s.albedo = p.loop_c * (1.0 + 0.14 * fibre);
        float root = 1.0 - smoothstep(0.0, 0.12, in.color.a);
        s.albedo = mix(s.albedo, mix(p.loop_c, CREAM, 0.25), 0.35 * root);
        s.albedo = mix(s.albedo, s.albedo * float3(1.1, 1.08, 0.8), 0.4 * sun);
        // Its very tip pokes up through the flower's heart: the pistil, a
        // deeper tone of the heart.
        float2 axis = in.rest_pos.xz - float2(0.0, 0.002);
        if (in.rest_pos.y > 0.786 && length(axis) < 0.0125) {
            s.albedo = mix(plant_heart(g, d) * 0.7, g.pollen.rgb, 0.3 * g.plant.w);
        }
        s.ao = mix(1.0, in.color.r, 0.5);
        gloss = 0.4;
        through = 0.25;
        through_col = min(p.loop_c * float3(1.2, 1.4, 0.7) + float3(0.03, 0.04, 0.0), 1.0);
    } else if (kind == 8) {
        // A leaf: waxy on top, paler, greyer and matte underneath
        // (COLOR_0.g), its veins (mask R) a darker tone on top and paler
        // under, its margin (mask G) paler; lit through from behind.
        float3 leaf = plant_extra(g, d, false);
        bool top = in.color.g > 0.5;
        float vein = smoothstep(0.3, 0.7, m.r);
        float3 under = mix(leaf, float3(luma(leaf)), 0.35) * 1.25 + 0.015;
        float3 base = top ? leaf : under;
        float3 vein_col = top ? leaf * 0.72 : min(under * 1.18 + 0.02, 1.0);
        s.albedo = mix(base, vein_col, 0.85 * vein);
        s.albedo = mix(s.albedo, min(base * 1.25 + float3(0.03, 0.03, 0.0), 1.0), 0.5 * smoothstep(0.3, 0.7, m.g));
        // A soft lighter tone toward its tip, its base a touch deeper.
        s.albedo *= mix(0.9, 1.04, smoothstep(0.0, 0.7, in.color.a));
        // Basking, warmer and brighter.
        s.albedo = mix(s.albedo, min(s.albedo * float3(1.18, 1.14, 0.75) + float3(0.02, 0.02, 0.0), 1.0), 0.5 * sun);
        s.ao = mix(1.0, in.color.r, 0.4);
        gloss = top ? 0.85 : 0.15;
        through = (1.0 - 0.55 * vein) * (1.0 + 1.2 * sun);
        through_col = min(leaf * float3(1.25, 1.45, 0.65) + float3(0.05, 0.06, 0.0), 1.0);
        through_col = mix(through_col, min(through_col * float3(1.2, 1.05, 0.6) + float3(0.06, 0.04, 0.0), 1.0), sun);
    } else if (kind == 12) {
        // The soil: dark, crumbly; lighter clods (mask R), damp patches
        // (mask G, darker as it is watered), pale grits (mask B); its edge
        // in the pot's shade; watered, darker all over and glistening.
        float crumbs = smoothstep(0.3, 0.75, m.r);
        float damp = smoothstep(0.3, 0.7, m.g);
        float grit = smoothstep(0.4, 0.8, m.b);
        float grain = fine > 0.0 ? (value_noise(q.xz * 1.7) - 0.5) * fine : 0.0;
        s.albedo = p.lining * (1.0 + 0.2 * grain);
        s.albedo = mix(s.albedo, min(p.lining * 1.55 + 0.01, 1.0), 0.75 * crumbs);
        s.albedo *= 1.0 - (0.22 + 0.3 * wet) * damp;
        s.albedo = mix(s.albedo, mix(p.lining, CREAM, 0.45), 0.6 * grit);
        s.albedo *= 1.0 - 0.32 * wet;
        s.albedo *= mix(1.0, 0.75, smoothstep(0.7, 1.0, in.color.a));
        if (full) {
            // The clods stand a few millimetres proud (faded where finer
            // than a pixel).
            float bump = 0.004 * saturate(1.6 - 30.0 * mw.r);
            s.N = bumped(N, P, m.r * bump / m_per_px);
        }
        s.ao = mix(1.0, in.color.r, 0.8);
        // Seen nearly edge on inside the pot: its edge light (the theme's
        // rim) is the pot's to have, not the soil's.
        s.N = normalize(s.N + float3(0.0, 0.0, 1.5));
        s.rim = p.lining;
        gloss = 0.05 + 0.7 * wet * (0.6 + 0.4 * damp);
    } else if (kind == 13) {
        // The bud: its calyx and sepals the stem's green (COLOR_0.b 0), the
        // flower's heart (1) its variant's, dusted with pollen as it opens
        // (`ctrl_bloom.y`), a little lit from inside then.
        // (The little dome in its middle is the heart's too: its pistil.)
        float2 axis = in.rest_pos.xz - float2(0.0, 0.002);
        float pistil = (in.rest_pos.y > 0.786 && length(axis) < 0.0125) ? 1.0 : 0.0;
        bool heart = in.color.b > 0.5 || pistil > 0.5;
        if (heart) {
            float3 h = plant_heart(g, d) * (1.0 - 0.25 * pistil);
            float pollen = g.plant.w;
            float2 dq = in.rest_pos.xz * 900.0 + in.rest_pos.y * 300.0;
            float dots = smoothstep(0.55, 0.8, value_noise(dq)) * saturate(1.6 - 1.2 * length(fwidth(dq)));
            s.albedo = mix(h, g.pollen.rgb, saturate(0.25 + 0.6 * pollen) * mix(0.5, 1.0, dots));
            gloss = 0.2;
            glow = mix(h, g.pollen.rgb, 0.5) * (0.06 + 0.22 * pollen) * g.plant.z;
        } else {
            s.albedo = p.loop_c * mix(0.85, 1.05, smoothstep(0.2, 0.8, in.color.a));
            // Open, the sepals' tips that stand up round the heart (over
            // it, at rest) read as its stamens: a gold of the heart.
            float tip = smoothstep(0.792, 0.802, in.rest_pos.y) * g.plant.z;
            s.albedo = mix(s.albedo, mix(plant_heart(g, d), g.pollen.rgb, 0.4), tip);
            gloss = 0.45;
            through = 0.25;
            through_col = min(p.loop_c * float3(1.2, 1.4, 0.7) + float3(0.03, 0.04, 0.0), 1.0);
        }
        s.ao = mix(1.0, in.color.r, 0.5);
    } else {
        // A petal: soft satin, its base deeper and toward its heart (mask
        // G), fine streaks from it (mask R); its outer face greener near the
        // base (COLOR_0.g 1), so the closed bud reads as a bud; light
        // through it.
        float3 petal = plant_extra(g, d, true);
        float3 h = plant_heart(g, d);
        float baseg = smoothstep(0.1, 0.9, m.g);
        float streak = smoothstep(0.3, 0.7, m.r);
        s.albedo = mix(petal, mix(petal, h, 0.45) * 0.9, 0.6 * baseg);
        s.albedo *= 1.0 - 0.12 * streak;
        float outer = in.color.g > 0.5 ? 1.0 : 0.0;
        float near_base = 1.0 - smoothstep(0.0, 0.55, in.color.a);
        s.albedo = mix(s.albedo, p.loop_c * 1.15, 0.5 * outer * near_base * (1.0 - 0.6 * g.plant.z));
        s.ao = mix(1.0, in.color.r, 0.5);
        gloss = 0.35;
        through = 0.75;
        through_col = min(petal * 1.2 + 0.03, 1.0);
        // A pale flower (the glazed pot's white, terracotta's yellow) on a
        // light desktop: its petals deeper toward their edges and their
        // tips, a touch less lit through, so the open flower's round holds
        // against a pale wall at 64 px.
        float pale = smoothstep(0.55, 0.85, luma(petal)) * (1.0 - step(0.5, g.misc.y));
        float edge = max(pow(1.0 - nv, 0.9), 0.75 * smoothstep(0.4, 1.0, in.color.a));
        s.albedo = mix(s.albedo, s.albedo * float3(0.62, 0.62, 0.74), 0.9 * pale * edge);
        s.albedo *= 1.0 - 0.16 * pale;
        through *= 1.0 - 0.4 * pale;
    }
    // A warm terminator, never grey: light scatters a little in clay and
    // in a leaf.
    s.sss = s.albedo * float3(1.12, 1.03, 0.84);
    s.trans_tint = s.sss;
    s.rough = mix(0.8, 0.3, gloss);
    s.spec = mix(0.2, 0.7, gloss);

    if (info.material.w > 0.5 && in.rest_normal.z > 0.2) {
        Ink ink = plant_mouth(mouth_uv, mouth_aa, p.loop_c, p.body, g);
        s.albedo = mix(s.albedo, ink.color, ink.alpha);
        gloss *= 1.0 - 0.6 * ink.alpha;
        powder *= 1.0 - ink.alpha;
    }

    // The wipe's front: a band 15% lighter.
    s.albedo *= 1.0 + 0.15 * p.band;

    float3 color = shade_matte(s, g);
    float3 L = g.key_dir.xyz;
    float nl = dot(s.N, L);
    // The sky's bounce in the shadow side, so a deep clay stays of its hue.
    color += s.albedo * g.sky.rgb * 0.08 * s.ao;
    // The satin of a sealed glaze, a leaf's wax, a petal: broad and soft.
    if (gloss > 0.0) {
        color += satin(s.N, 1.3 * gloss * (1.0 - 0.7 * crisp), g) * s.ao;
    }
    if (crisp > 0.0) {
        // A glassy glaze: the jelly's crisp highlights and the studio
        // mirrored at grazing angles.
        float3 H = normalize(L + V);
        float nh = saturate(dot(s.N, H));
        float coat = smoothstep(0.55, 0.62, ggx_shape(nh, 0.2) * saturate(nl + 0.1)) * 0.7;
        float3 Hb = normalize(g.back_dir.xyz + V);
        float back = smoothstep(0.6, 0.7, ggx_shape(saturate(dot(s.N, Hb)), 0.13)
                                * saturate(dot(s.N, g.back_dir.xyz) + 0.2)) * 0.4;
        color += (coat * g.key_col.rgb + back * g.back_col.rgb) * crisp * s.ao;
        float3 R = reflect(-V, s.N);
        float fres = 0.04 + 0.96 * pow(1.0 - nv, 5.0);
        // The studio's sky and floor, its window softened: a glaze's
        // mirror, not a sticker of light.
        float sky = smoothstep(-0.25, 0.55, R.y);
        float3 env = mix(g.ground.rgb * 0.18, g.sky.rgb * 0.75, sky);
        float2 w = float2(R.x + 0.42, R.y - 0.52);
        env += g.key_col.rgb * 0.7 * smoothstep(0.34, 0.1, length(max(abs(w) - float2(0.14, 0.08), 0.0)) + 0.02) * step(0.0, R.z);
        color += env * fres * 0.5 * crisp * mix(0.6, 1.0, s.ao);
    }
    if (powder > 0.0 && full) {
        // A fired clay's powdery sheen: a pale tone of the clay where the
        // light grazes it, never the very last pixel (none on Battery).
        float graze = pow(1.0 - nv, 2.2) * smoothstep(0.0, 0.15, nv);
        float lit = 0.6 * saturate(nl + 0.45) + 0.4 * saturate(dot(s.N, g.back_dir.xyz) + 0.3) * g.back_dir.w;
        float3 dust = mix(min(s.albedo * 1.4 + 0.03, 1.0), CREAM, 0.3);
        color += dust * graze * lit * 0.16 * powder * s.ao;
    }
    if (through > 0.0) {
        // Light through a leaf or a petal: from behind it (the back light,
        // or the key on its far side), a brighter, warmer tone.
        float3 Hb = normalize(g.back_dir.xyz + s.N * 0.3);
        float back = pow(saturate(dot(V, -Hb)), 2.0) * g.back_dir.w;
        float behind = saturate(-nl);
        color += through_col * through * (0.08 + 0.32 * back + 0.45 * behind);
    }
    color += glow;
    if ((body || kind == 1) && g.misc.y > 0.5) {
        // A dark pot (dusk's charcoal) and its limbs on a dark desktop: a
        // soft cool rim where they turn away, so the silhouette holds
        // there; a pot of any lighter clay is left as it is.
        float3 own = body ? p.body : p.feet;
        float dim = 1.0 - smoothstep(0.10, 0.16, dot(own, float3(0.2126, 0.7152, 0.0722)));
        float edge = pow(1.0 - nv, 2.4) * smoothstep(0.0, 0.12, nv);
        color += mix(own * 2.0 + 0.04, float3(0.55, 0.56, 0.66), 0.5) * edge * 0.6 * dim * s.ao;
    }
    color = tonemap(color);
    return float4(color, 1.0);
}
