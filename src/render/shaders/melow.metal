// A fruity kind's materials (docs/melow.md, src/render/look.rs): a fresh
// fruit's waxy rind (a satin sheen, a faint warmth under it at the edges,
// tiny pores and speckles, a watermelon's soft stripes, a cantaloupe's
// raised net, a plain rind's tinted ribs), its vine limbs, its stem and
// brows, a thin leaf lit through, its sunglasses' glossy frame and mirror
// lenses, and a juice box. The jelly's light rig, ramp, edge by theme and
// tonemap (`shade_matte`, `shade_jelly`), nothing seen through, no
// thickness pass, no ripples: one family with the others.
//
// The palette on a fruit: `body` the rind, `freckle` the stripes (mask
// R), `lining` the net (mask B), `cheek` the blush (mask G) and the
// tongue, `feet` the limbs, `loop_c` the stem and brows; the agate and
// the bowl (its `Variant::extra`) the leaf and the frame. A rind colour
// equal to its stripe's or its net's hides that pattern. A recolor sweeps
// down from the top of its head (`geode_distance`).

// COLOR_0.b of a part (docs/melow.md).
constant float FRUIT_ARM = 0.125;
constant float FRUIT_HAND = 0.25;
constant float FRUIT_LEG = 0.375;
constant float FRUIT_BROW = 0.875;

// The ribs, as the build lays them (tools/blender/melow_spec.py: RIB_N,
// U_SEAM_DEG, BODY_C, BODY_R; a test keeps them equal): RIB_N meridional
// grooves round the melon's axis, the seam's azimuth a quarter turn from
// +X, the face between two of them.
constant float RIB_N = 10.0;
constant float RIB_SEAM = 1.5707963;
constant float RIB_CENTER_Y = 0.420;
constant float RIB_HALF_HEIGHT = 0.300;

// Where on a rib a rest position is (glTF axes, y up, +z to the front):
// x 0 on a groove to 0.5 on the crest between two, y how much the ribs
// show there (faded toward the stem and the blossom end, where they
// gather).
static float2 rib_at(float3 rp) {
    // Blender's (x, y) round its z axis are glTF's (x, -z).
    float a = atan2(-rp.z, rp.x) - RIB_SEAM;
    float t = a * RIB_N / (2.0 * M_PI_F) + 0.5;
    float along = abs(t - round(t));
    float zn = clamp((rp.y - RIB_CENTER_Y) / RIB_HALF_HEIGHT, -1.0, 1.0);
    return float2(along, pow(saturate(1.0 - zn * zn), 0.6));
}

// The surface tilted by the slope of `h` over it (screen space, after
// Mikkelsen): `P` the point and `h` its height, both in pixels. Its
// derivatives are taken per pixel quad, so it is called in a branch
// every pixel of a draw takes alike.
static float3 bumped(float3 N, float3 P, float h) {
    float3 dpx = dfdx(P);
    float3 dpy = dfdy(P);
    float dhx = dfdx(h);
    float dhy = dfdy(h);
    float3 r1 = cross(dpy, N);
    float3 r2 = cross(N, dpx);
    float det = dot(dpx, r1);
    float3 grad = (det < 0.0 ? -1.0 : 1.0) * (dhx * r1 + dhy * r2);
    return normalize(abs(det) * N - grad);
}

// A satin highlight: a broad soft bloom and a smaller, softer-edged spot
// than the jelly's crisp coat (a waxy rind, a matte plastic).
static float3 satin(float3 N, float gloss, constant Globals& g) {
    const float3 V = float3(0.0, 0.0, 1.0);
    float3 L = g.key_dir.xyz;
    float3 H = normalize(L + V);
    float nh = saturate(dot(N, H));
    float lit = saturate(dot(N, L) + 0.1);
    float spot = smoothstep(0.2, 0.9, ggx_shape(nh, 0.2)) * 0.24;
    if (g.misc.z < 0.5) {
        // On Battery the spot alone: the bloom and the back light's are
        // faint.
        return g.key_col.rgb * spot * lit * gloss;
    }
    float bloom = ggx_shape(nh, 0.42) * 0.10;
    float3 Hb = normalize(g.back_dir.xyz + V);
    float back = smoothstep(0.3, 0.8, ggx_shape(saturate(dot(N, Hb)), 0.16))
                 * saturate(dot(N, g.back_dir.xyz) + 0.2) * 0.12;
    return (g.key_col.rgb * (bloom + spot) * lit + g.back_col.rgb * back) * gloss;
}

// Its leaf (`Variant::extra[0]`, the agate's slot) and its frame
// (`extra[1]`, the bowl's) at recolor distance `d`, as `palette_at`.
static float3 fruit_extra(constant Globals& g, float d, bool frame) {
    float3 now = frame ? g.bowl.rgb : g.agate.rgb;
    if (g.recolor.y < 0.5) return now;
    float w = 1.0 - smoothstep(g.recolor.x - 0.08, g.recolor.x, d);
    return mix(frame ? g.old_bowl.rgb : g.old_agate.rgb, now, w);
}

// How dark a rind is (a watermelon's): its face then drawn in cream, the
// mouth's line and the brows, so it reads on the dark green.
static float dark_rind(float3 rind) {
    return 1.0 - smoothstep(0.2, 0.32, luma(rind));
}

// The mouth on a rind: the jelly's shapes, its line a dark tone of the stem,
// a cream one on a dark rind.
static Ink fruit_mouth(float2 m, float2 aa, float3 stem, float3 rind, constant Globals& g) {
    Ink ink = mouth_decal(m, aa, g);
    if (ink.alpha > 0.0) {
        float line = 1.0 - saturate(distance(ink.color, INK) * 12.0);
        float3 dark = stem * 0.22 + INK * 0.4;
        ink.color = mix(ink.color, mix(dark, CREAM * 0.86, dark_rind(rind)), line);
    }
    return ink;
}

fragment float4 rind_fragment(VOut in [[stage_in]],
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
    // The body's tile is the atlas's lower half; a part's rides in its
    // TEXCOORD_1 (`render::atlas_tiles`).
    bool body = kind == 0;
    bool tiled = kind == 1 || kind == 2 || kind == 8;
    float2 tile = tiled ? float2(0.25) : float2(1.0, 0.5);
    float2 tile_lo = tiled ? in.uv1 : floor(min(in.uv0, 0.99999) / tile) * tile;
    float4 m = (body || tiled) ? atlas(mask, smooth, in.uv0, tile_lo, tile) : float4(0.0);
    float4 mw = fwidth(m);
    // What is finer than a couple of pixels fades out (no shimmer at
    // desktop size); none of it on Battery.
    float3 q = in.rest_pos * 420.0;
    float fine = g.misc.z > 0.5 ? saturate(1.4 - 1.6 * length(fwidth(q.xy))) : 0.0;
    float3 P = float3(in.position.x, -in.position.y, -in.depth_m * g.viewport.w * g.viewport.z);
    float m_per_px = 1.0 / max(g.viewport.w * g.viewport.z, 1e-3);

    float d = geode_distance(in.rest_pos, g);
    Pal p = palette_at(g, d);
    float nv = saturate(dot(N, V));

    Jelly s;
    s.N = N;
    s.Nd = N;
    s.ao = mix(1.0, in.color.r, 0.6);
    s.thickness = 0.0;
    s.trans = 0.0;
    s.sheen = 0.0;
    s.clearcoat = 0.0;
    s.rough = 0.6;
    s.spec = 0.35;
    s.albedo = p.body;
    s.rim = p.rim;
    float gloss = 0.0;
    float coat = 0.0;
    float warm = 0.0;
    float through = 0.0;
    float stripe = 0.0;
    float3 warm_col = float3(0.0);

    if (body) {
        // The rind: the stripes soft-edged and a little mottled inside,
        // the net raised in ridges, pale speckles, tiny pores, the ribs'
        // creases, the face kept smooth.
        float face = in.color.a;
        // Crisp-ish where the stripes contrast (a watermelon's), a soft
        // mottling where they are close to the rind (the others' sutures).
        float contrast = smoothstep(0.88, 0.6, luma(p.freckle) / max(luma(p.body), 1e-3));
        float edge = mix(0.45, clamp(1.2 * mw.r, 0.14, 0.35), contrast);
        stripe = smoothstep(0.5 - edge, 0.5 + edge, m.r) * mix(0.2, 1.0, contrast);
        // (The palette is the draw's: these branches cost nothing where
        // they are not taken.)
        float mottle = contrast > 0.0 ? value_noise(in.rest_pos.xy * 38.0 + in.rest_pos.z * 21.0) : 0.5;
        float3 band = p.freckle * mix(0.92, 1.08, mottle);
        s.albedo = mix(s.albedo, band, stripe);
        // The net shows only where its colour is not the rind's.
        float has_net = smoothstep(0.02, 0.12, distance(p.lining, p.body));
        float net = smoothstep(0.2, 0.8, m.b) * has_net;
        s.albedo = mix(s.albedo, p.lining, net);
        // The face, where the mask thins the net (a faint net stays, its
        // fade long), a touch of the net's tone, so it reads as neither a
        // smudge nor a plate.
        s.albedo = mix(s.albedo, mix(p.body, p.lining, 0.3), 0.5 * face * has_net * (1.0 - net));
        // The ribs on a plain rind (a honeydew's, a canary's; not under a
        // watermelon's stripes nor a cantaloupe's net): the grooves a
        // deeper, richer tone of the rind, the crests paler and creamier,
        // a fine pale line along each crest where it is wider than a
        // pixel; soft, faded toward the poles, none on the face.
        float2 rib = rib_at(in.rest_pos);
        float rib_aa = fwidth(rib.x);
        float ribbed = (1.0 - contrast) * (1.0 - has_net);
        if (ribbed > 0.0) {
            // Off the face, and thinned on a long ramp under and round it
            // (an oval a little wider than the face, reaching well down
            // the belly), so the grooves die out as they climb toward the
            // mouth instead of all stopping at one height, a hem.
            float3 rp = in.rest_pos;
            float around = length(float2(rp.x / 0.26, (rp.y - 0.50) / 0.24));
            float front = saturate((rp.z - 0.05) / 0.15);
            float near_face = front * (1.0 - smoothstep(0.62, 0.92, around));
            float show = ribbed * rib.y * (1.0 - smoothstep(0.0, 0.7, face)) * (1.0 - 0.6 * near_face);
            float seam = exp(-pow(rib.x / 0.17, 2.0)) * show;
            float crest = smoothstep(0.18, 0.5, rib.x) * show;
            float line = exp(-pow((0.5 - rib.x) / 0.03, 2.0)) * saturate(1.5 - 25.0 * rib_aa) * show;
            float3 rel = p.body / max(max(p.body.r, max(p.body.g, p.body.b)), 1e-3);
            // The groove's tone: richer in the rind's own hue (its strongest
            // channel kept), then a fifth darker than the rind whatever its
            // hue, so a yellow's grooves are no heavier than a green's. On
            // a yellow the red never leads the green more than the rind's
            // own (a hair less: a gold leaning green, an olive seam), or
            // the grooves turn amber and the melon a pumpkin.
            rel.r = min(rel.r, 0.94 * rel.g);
            float3 rich = mix(float3(1.0), pow(rel, 1.5), 0.55);
            float3 deep = rich * 0.80 * luma(p.body) / max(luma(p.body * rich), 1e-4);
            float3 pale = mix(p.body, CREAM, 0.18) * 1.03 / max(p.body, 1e-3);
            s.albedo *= mix(float3(1.0), deep, seam);
            s.albedo *= mix(float3(1.0), pale, crest);
            // The crest's line: cream on a soft rind (a honeydew's); on a
            // saturated one (a canary's) fainter and a pale tone of the
            // rind, or it reads as whitish scratches.
            float sat = 1.0 - min(p.body.r, min(p.body.g, p.body.b)) / max(max(p.body.r, max(p.body.g, p.body.b)), 1e-3);
            float vivid = smoothstep(0.6, 0.9, sat);
            float3 line_col = mix(CREAM, mix(p.body, CREAM, 0.55), vivid);
            s.albedo = mix(s.albedo, line_col, 0.2 * (1.0 - 0.5 * vivid) * line);
        }
        // Its cells sit a touch deeper, its ridges catch the light (a
        // couple of millimetres raised, faded where finer than a pixel).
        if (has_net > 0.0) {
            float ridge = 0.0022 * has_net * saturate(1.6 - 0.9 * mw.b * 30.0);
            s.N = bumped(N, P, m.b * ridge / m_per_px);
            s.albedo *= mix(1.0, mix(0.9, 1.0, m.b), has_net);
        }
        float speck = smoothstep(0.35, 0.75, m.a) * (1.0 - face);
        s.albedo = mix(s.albedo, g.speckle.rgb, g.speckle.w * speck * mix(0.6, 1.0, fine));
        // Pores: tiny darker dots, only where they are bigger than a pixel.
        if (fine > 0.0) {
            float pore = smoothstep(0.78, 0.92, value_noise(q.xy * 0.6 + q.z * 0.37));
            s.albedo *= 1.0 - 0.07 * pore * fine * (1.0 - 0.7 * face);
        }
        // The ribs' creases (COLOR_0.g) a touch deeper.
        s.albedo *= mix(0.92, 1.02, smoothstep(0.25, 0.75, in.color.g));
        // The blush (mask G).
        // The blush grows from the cheeks' middle as it deepens, nearly
        // opaque inside a short soft edge: a pink faded over a green rind
        // would turn brown.
        float grow = 1.0 - 0.75 * g.fx.x;
        float blush = smoothstep(grow - 0.22, grow + 0.12, m.g) * min(g.fx.x * 3.0, 1.0);
        s.albedo = mix(s.albedo, p.cheek, 0.85 * blush);
        s.ao = mix(1.0, in.color.r, 0.7);
        s.rough = 0.5;
        s.spec = 0.5;
        gloss = 1.0 - 0.45 * net;
        coat = 0.10;
        warm = 1.0;
        // Under the rind, a paler, warmer flesh, seen where the light
        // grazes it.
        warm_col = min(mix(p.body, p.cheek, 0.25) * 1.35 + 0.02, 1.0);
    } else if (kind == 1) {
        // The limbs: a soft matte vine, the soles (mask B in the feet's
        // tile) a lighter tone, the arms and legs a touch darker where they
        // turn away so a hand over the melon reads by its edge.
        float part = in.color.b;
        float sole = smoothstep(0.35, 0.65, m.b);
        s.albedo = mix(p.feet, min(p.feet * 1.35 + 0.03, 1.0), sole);
        if (abs(part - FRUIT_ARM) < 0.06 || abs(part - FRUIT_LEG) < 0.06 || abs(part - FRUIT_HAND) < 0.06) {
            s.albedo *= mix(0.72, 1.0, smoothstep(0.05, 0.6, nv));
        }
        s.ao = mix(1.0, in.color.r, 0.6);
        s.rough = 0.6;
        s.spec = 0.4;
        gloss = 0.45;
        warm = 0.4;
        warm_col = min(p.feet * 1.4 + 0.02, 1.0);
    } else if (kind == 2) {
        // The stem, matte and a little fibrous along its length; the
        // brows (COLOR_0.b) smooth and a touch darker.
        bool brow = abs(in.color.b - FRUIT_BROW) < 0.06;
        float2 f = float2(in.uv0.x * 900.0, in.uv0.y * 60.0);
        float fibre = value_noise(f) - 0.5;
        float fibre_fine = saturate(1.5 - 1.2 * length(fwidth(f)));
        s.albedo = p.loop_c * (brow ? 0.82 : 1.0 + 0.16 * fibre * fibre_fine);
        if (brow) s.albedo = mix(s.albedo, CREAM * 0.82, dark_rind(p.body));
        // Its root a little greener and deeper, where it leaves the melon.
        if (!brow) s.albedo = mix(s.albedo, mix(p.loop_c, p.feet, 0.35) * 0.85, (1.0 - smoothstep(0.0, 0.35, in.color.a)) * 0.5);
        s.ao = mix(1.0, in.color.r, 0.5);
        s.rough = 0.7;
        s.spec = 0.3;
        gloss = brow ? 0.35 : 0.2;
    } else if (kind == 8) {
        // The leaf: thin, a little waxy, its veins (mask R) a darker tone,
        // lit through toward the light behind it.
        float vein = smoothstep(0.3, 0.7, m.r);
        s.albedo = mix(fruit_extra(g, d, false), fruit_extra(g, d, false) * 0.7, vein);
        s.ao = mix(1.0, in.color.r, 0.4);
        s.rough = 0.45;
        s.spec = 0.45;
        gloss = 0.7;
        through = 1.0 - 0.5 * vein;
    } else if (kind == 9) {
        // The frame: glossy plastic, a crisp highlight along its brow bar;
        // the temples a touch deeper.
        float temple = smoothstep(0.75, 0.95, in.color.b);
        s.albedo = fruit_extra(g, d, true) * mix(1.0, 0.85, temple);
        s.ao = 1.0;
        s.clearcoat = 1.0;
        s.rough = 0.3;
        s.spec = 1.0;
    } else {
        // The juice box: its carton, the label band round it (COLOR_0.b),
        // its straw (COLOR_0.g); a soft satin.
        s.albedo = mix(g.juice.rgb, g.juice_label.rgb, smoothstep(0.4, 0.6, in.color.b));
        s.albedo = mix(s.albedo, g.straw.rgb, smoothstep(0.4, 0.6, in.color.g));
        s.albedo *= 0.88 + 0.12 * in.color.r;
        s.ao = 1.0;
        s.rough = 0.5;
        s.spec = 0.5;
        gloss = 0.6;
    }
    // A warm terminator, never grey: light scatters a little in a fruit.
    s.sss = s.albedo * float3(1.12, 1.05, 0.82);
    s.trans_tint = s.sss;

    if (info.material.w > 0.5 && in.rest_normal.z > 0.2) {
        Ink ink = fruit_mouth(mouth_uv, mouth_aa, p.loop_c, p.body, g);
        s.albedo = mix(s.albedo, ink.color, ink.alpha);
        gloss *= 1.0 - 0.6 * ink.alpha;
        warm *= 1.0 - ink.alpha;
    }

    // The wipe's front: a band 15% lighter.
    s.albedo *= 1.0 + 0.15 * p.band;

    float3 color = s.clearcoat > 0.0 ? shade_jelly(s, g) : shade_matte(s, g);
    float3 L = g.key_dir.xyz;
    float nl = dot(s.N, L);
    // The sky's bounce in the shadow side, so a deep rind stays of its hue.
    color += s.albedo * g.sky.rgb * 0.08 * s.ao;
    // The waxy satin, and a faint mirror of the studio at grazing angles.
    float glint = g.crystal.x;
    float crest = 0.0;
    if (body && g.fx.z >= 0.0) {
        // Over 1, a band of light sweeps across the rind from its left to
        // its right (`ctrl_fx.z` the phase).
        float at = mix(0.5, -0.5, g.fx.z);
        float sweep = exp(-pow((in.rest_pos.x - at + 0.3 * (in.rest_pos.y - 0.42)) / 0.07, 2.0));
        glint = g.fx.y * (0.35 + 0.9 * sweep);
        crest = g.fx.y * sweep;
    }
    if (!body) glint = 0.0;
    float gl = gloss * (1.0 + 1.4 * glint);
    color += satin(s.N, gl, g) * s.ao;
    // (On Battery the studio's mirror only when it gleams: a faint term.)
    float mirror = (coat + 0.25 * glint) * gloss * (g.misc.z > 0.5 || glint > 0.0 ? 1.0 : 0.0);
    if (mirror > 0.0) {
        float3 R = reflect(-V, s.N);
        float fres = 0.04 + 0.96 * pow(1.0 - nv, 5.0);
        color += studio(R, g) * fres * mirror * s.ao;
    }
    if (glint > 0.0) {
        // Proud, the rind gleams: each colour brightened by a share of
        // itself (the stripes keep their contrast), the sweep's crest a
        // touch whiter.
        float lobe = pow(saturate(dot(s.N, normalize(L + V))), 5.0);
        color += s.albedo * glint * (0.10 + 0.3 * lobe + 0.25 * pow(1.0 - nv, 2.0)) * s.ao;
        color += SHEEN * crest * (0.05 + 0.18 * lobe) * (1.0 - 0.6 * stripe) * s.ao;
    }
    if (warm > 0.0 && g.misc.z > 0.5) {
        // The flesh under the rind: a faint warmth where the light grazes
        // the edge (lit side and back light), never the very last pixel
        // (none on Battery).
        float edge = pow(1.0 - nv, 2.5) * smoothstep(0.0, 0.15, nv);
        float lit = 0.6 * saturate(nl + 0.4) + 0.5 * saturate(dot(s.N, g.back_dir.xyz) + 0.3) * g.back_dir.w;
        color += warm_col * edge * lit * 0.16 * warm * s.ao;
    }
    if (through > 0.0) {
        // Light through the leaf: from behind it (the back light, or the
        // key on its far side), a brighter, yellower green.
        float3 Hb = normalize(g.back_dir.xyz + s.N * 0.3);
        float back = pow(saturate(dot(V, -Hb)), 2.0) * g.back_dir.w;
        float behind = saturate(-nl);
        float3 lit_green = min(fruit_extra(g, d, false) * float3(1.25, 1.45, 0.7) + float3(0.04, 0.05, 0.0), 1.0);
        color += lit_green * through * (0.10 + 0.35 * back + 0.45 * behind);
    }
    if (body && g.misc.y > 0.5) {
        // In the dark theme a dark rind (a watermelon's) gets a soft light
        // rim, so its round stands off the night.
        float rim = pow(1.0 - nv, 3.0) * smoothstep(0.0, 0.12, nv) * dark_rind(p.body);
        color += mix(p.body, float3(1.0), 0.6) * rim * 0.35 * s.ao;
    }
    color = tonemap(color);
    return float4(color, 1.0);
}

// The lenses: mirror shades with a retro sunset in them. Over a crisp
// horizon the sky runs from a warm glow (`lens_sky` toward gold) up
// through coral and pink into the deep glass (`lens`) at the top; under
// it the sea, the deep glass with a few bright ripples of the sun under
// the horizon. The reflection follows the head (its normal), so the
// horizon slides as it tilts and turns. Two crisp bars of light shine
// across each lens's upper corner. `ctrl_glasses.x` brightens it; past 1
// a ting of light sweeps across both lenses from its left to its right
// (TEXCOORD_1.x). `ctrl_glasses.y` lets its eyes show through, the glass
// blended over them.
constant float3 SUNSET_GOLD = float3(1.0, 0.70, 0.22);
constant float3 SUNSET_PINK = float3(0.92, 0.16, 0.36);
// How far out the lenses reach, metres (tools/blender/melow_spec.py:
// LENS_X + LENS_W / 2; a test keeps them equal): the ting runs from past
// one outer edge to past the other, its slant included.
constant float LENS_REACH = 0.196;

fragment float4 lens_fragment(VOut in [[stage_in]],
                              bool front [[front_facing]],
                              constant Globals& g [[buffer(0)]]) {
    const float3 V = float3(0.0, 0.0, 1.0);
    float3 N = normalize(in.normal);
    if (!front) N = -N;
    float nv = saturate(dot(N, V));
    // TEXCOORD_0 runs 0..1 over each lens, u to the right, v up (glTF's
    // v is down).
    float2 uv = float2(in.uv0.x, 1.0 - in.uv0.y);
    float3 R = reflect(-V, N);
    float aa = max(fwidth(uv.y), 1e-4);
    float glint = min(g.fruit.y, 1.0);
    float ting = g.fruit.y >= 1.0 ? fract(g.fruit.y) : -1.0;
    float clear = g.fruit.z;
    float3 deep = g.lens.rgb;
    float3 sun = g.lens_sky.rgb;

    // Where the horizon lies: lower on the lens as it looks down, higher
    // as it looks up; tilted with the head. Facing you, it crosses each
    // lens a little under its middle.
    float t = (uv.y - 0.46) + 0.45 * (R.y - 0.18) + 0.15 * R.x * (uv.x - 0.5);
    float above = smoothstep(-0.6 * aa, 0.6 * aa, t);
    // The sky: gold on the horizon, the sunset's own colour, coral, pink,
    // then the deep glass at the top.
    float h = saturate(t / 0.5);
    float3 sky = mix(mix(sun, SUNSET_GOLD, 0.55), sun, smoothstep(0.0, 0.22, h));
    sky = mix(sky, mix(sun, SUNSET_PINK, 0.75), smoothstep(0.18, 0.55, h));
    sky = mix(sky, mix(SUNSET_PINK, deep, 0.55), smoothstep(0.5, 0.85, h));
    sky = mix(sky, deep * 1.4, smoothstep(0.8, 1.0, h));
    // The sea: the deep glass, a bright line of the sun on the horizon
    // and a few ripples of it under, thinning and fading down.
    float below = -t;
    float3 sea = deep * mix(1.25, 0.8, saturate(below / 0.4));
    float wave = uv.x * 3.0 + R.x * 2.0;
    for (int k = 0; k < 3; k++) {
        float y = 0.045 + 0.075 * float(k);
        float w = 0.010 - 0.002 * float(k);
        float line = 1.0 - smoothstep(w, w + aa, abs(below - y - 0.006 * sin(wave + float(k))));
        float span = 1.0 - smoothstep(0.16 - 0.04 * float(k), 0.2 - 0.04 * float(k), abs(uv.x - 0.5 - 0.2 * R.x));
        sea = mix(sea, mix(sun, SUNSET_GOLD, 0.4), line * span * (0.75 - 0.2 * float(k)));
    }
    float3 refl = mix(sea, sky, above);
    // The horizon itself, a thin bright line of gold.
    refl = mix(refl, mix(SUNSET_GOLD, float3(1.0), 0.35), (1.0 - smoothstep(0.6 * aa, 1.6 * aa + 0.004, abs(t))) * 0.85);
    // Mirror glass: a little more of it toward the rim; brighter in a
    // glint.
    float fres = 0.82 + 0.18 * pow(1.0 - nv, 2.0);
    float3 color = refl * fres * (0.78 + 0.5 * glint);
    if (g.misc.y > 0.5) color *= 0.86;
    // Two crisp bars of light across the upper corner toward the light,
    // sliding a little as the head turns.
    float s = uv.x * 0.9 + uv.y - 1.18 - 0.35 * R.x;
    float sa = max(fwidth(s), 1e-4);
    float bars = (1.0 - smoothstep(0.045, 0.045 + sa, abs(s)))
        + (1.0 - smoothstep(0.016, 0.016 + sa, abs(s - 0.11)));
    float corner = smoothstep(0.25, 0.55, uv.y) * smoothstep(0.92, 0.7, uv.x);
    color = mix(color, float3(1.0), saturate(bars) * corner * (0.72 + 0.2 * glint));
    // The key light's hotspot: a soft dot high on each lens (kept to a
    // spot: a lens is near flat across, so the light alone would light a
    // whole band of it at once as the head tips back).
    float3 H = normalize(g.key_dir.xyz + V);
    float2 dc = (uv - float2(0.28, 0.72)) / float2(0.18, 0.14);
    float spot = smoothstep(0.3, 0.9, ggx_shape(saturate(dot(N, H)), 0.08)) * exp(-dot(dc, dc));
    color += g.key_col.rgb * spot * (0.35 + 0.45 * glint);
    if (ting >= 0.0) {
        // The ting: a thin diagonal streak of light running across both
        // lenses, soft edged, a finer one beside it and a faint glow round
        // them, in and out smoothly. TEXCOORD_1: (x, z - the lenses'
        // middle) metres across both lenses (glTF's v is down).
        float2 w = float2(in.uv1.x, 1.0 - in.uv1.y);
        float at = mix(LENS_REACH + 0.08, -LENS_REACH - 0.08, ting);
        float d = (w.x - at + 1.1 * w.y) * 0.67;
        float fade = sin(3.14159265 * ting);
        float blade = 0.8 * exp(-pow(d / 0.006, 2.0))
            + 0.4 * exp(-pow((d - 0.019) / 0.004, 2.0))
            + 0.1 * exp(-pow(d / 0.026, 2.0));
        color += float3(1.0) * blade * fade * fade;
    }
    // In the dark theme the cool rim picks the glass out.
    if (g.misc.y > 0.5) color += g.cool_col.rgb * g.cool_col.w * 0.25 * pow(1.0 - nv, 2.0);
    color = tonemap(color);
    // See-through: the glass thins over the eyes, its reflections stay a
    // little.
    float alpha = 1.0 - 0.65 * clear;
    return float4(color * (alpha + 0.35 * (1.0 - alpha)), alpha);
}
