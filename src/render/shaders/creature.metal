// The creature's meshes: GPU skinning with vertex ripples, the dual depth
// thickness pass, the gummy body (and feet, nubs, antenna), and the
// shader-drawn eyes (docs/creature.md).

struct VOut {
    float4 position [[position]];
    float3 normal;       // view space
    float3 soft_normal;  // view space: the body's proxy volume, for diffuse
    float3 rest_pos;     // creature space, at rest
    float3 rest_normal;
    float2 uv0;
    float2 uv1;
    float4 color;
    float3 obj_view;     // toward the camera, in the mesh's rest space
    float squash;        // stretch along the view, for the baked thickness
    float depth_m;       // distance from the camera plane, meters
};

// docs/creature.md: damped radial waves along the normal, and the slope they
// give the normal.
static void ripple(thread float3& p, thread float3& n, constant Globals& g) {
    int count = int(g.flags.y + 0.5);
    float offset = 0.0;
    float3 grad = float3(0.0);
    for (int i = 0; i < 4; i++) {
        if (i >= count) break;
        float3 dv = p - g.ripple_a[i].xyz;
        float d = length(dv);
        float t = g.ripple_b[i].x;
        float amp = g.ripple_a[i].w;
        // The wave front moves out at w / k (0.33 m/s).
        float front = smoothstep(0.0, 0.03, (30.0 / 90.0) * t + 0.03 - d);
        float env = exp(-d / 0.08) * exp(-t / 0.35) * front * amp;
        float phase = 90.0 * d - 30.0 * t;
        offset += sin(phase) * env;
        float slope = env * (90.0 * cos(phase) - sin(phase) / 0.08);
        grad += slope * dv / max(d, 1e-4);
    }
    p += n * offset;
    float3 tangent = grad - dot(grad, n) * n;
    n = normalize(n - tangent);
}

// Skins vertex `v`, moved to `p` with normal `n` (its rest ones in
// `out`), and places it in the window: every creature mesh's last step.
static VOut place_vertex(Vertex v, float3 p, float3 n, VOut out,
                         constant Globals& g,
                         constant float4x4* skin,
                         constant DrawInfo& info) {
    float4 w = float4(v.weights);
    float4 j = float4(v.joints);
    float total = w.x + w.y + w.z + w.w;
    float4x4 M = float4x4(1.0);
    if (total > 1e-4) {
        w /= total;
        M = skin[int(j.x)] * w.x + skin[int(j.y)] * w.y + skin[int(j.z)] * w.z + skin[int(j.w)] * w.w;
    }
    float3x3 M3 = float3x3(M[0].xyz, M[1].xyz, M[2].xyz);
    // The cofactor matrix keeps normals right under squash and stretch.
    float3x3 cof = float3x3(cross(M3[1], M3[2]), cross(M3[2], M3[0]), cross(M3[0], M3[1]));
    float det = dot(M3[0], cross(M3[1], M3[2]));
    float3 skinned_n = cof * n * (det < 0.0 ? -1.0 : 1.0);

    float4 world = M * float4(p, 1.0);
    float4 window = g.model * world;
    float4 view = g.view * window;
    out.position = g.proj * view;
    out.normal = normalize((g.normal_mat * float4(skinned_n, 0.0)).xyz);
    // The body's front is nearly flat, which lights it flat: its diffuse
    // light also follows a soft ellipsoid around it (a painter's volume),
    // skinned like the real normal so it squashes with it.
    float3 proxy = (p - float3(0.0, 0.40, -0.03)) / float3(0.30 * 0.30, 0.40 * 0.40, 0.26 * 0.26);
    float3 skinned_proxy = cof * proxy * (det < 0.0 ? -1.0 : 1.0);
    out.soft_normal = normalize((g.normal_mat * float4(skinned_proxy, 0.0)).xyz);
    if (info.options.z > 0.5) {
        // A stone's eye lens (docs/caillou.md): the shell's normal under
        // it rides in COLOR_0.ba (x and y, 0.5 + 0.5 n; z toward the
        // viewer), so its lids lie flush with the stone.
        float2 f = float2(v.color.z, v.color.w) * 2.0 - 1.0;
        float3 under = float3(f, sqrt(saturate(1.0 - dot(f, f))));
        float3 skinned_under = cof * under * (det < 0.0 ? -1.0 : 1.0);
        out.soft_normal = normalize((g.normal_mat * float4(skinned_under, 0.0)).xyz);
    }
    out.uv0 = float2(v.uv0);
    out.uv1 = float2(v.uv1);
    out.color = float4(v.color);
    out.obj_view = normalize(transpose(M3) * g.view_obj.xyz);
    out.squash = length(M3 * float3(0.0, 0.0, 1.0));
    out.depth_m = -view.z / max(g.viewport.w, 1e-3);
    return out;
}

vertex VOut creature_vertex(uint vid [[vertex_id]],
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
    if (info.options.x > 0.5) ripple(p, n, g);
    if (info.options.y > 0.5) {
        // The film's bulge (docs/creature.md): the disc domes along the hole axis,
        // up to 3.5 cm at its centre, pinned at the wall.
        float2 q = float2(v.uv0) * 2.0 - 1.0;
        p.z += g.film.y * 0.035 * saturate(1.0 - dot(q, q));
    }

    float4 w = float4(v.weights);
    float4 j = float4(v.joints);
    float total = w.x + w.y + w.z + w.w;
    float4x4 M = float4x4(1.0);
    if (total > 1e-4) {
        w /= total;
        M = skin[int(j.x)] * w.x + skin[int(j.y)] * w.y + skin[int(j.z)] * w.z + skin[int(j.w)] * w.w;
    }
    float3x3 M3 = float3x3(M[0].xyz, M[1].xyz, M[2].xyz);
    // The cofactor matrix keeps normals right under squash and stretch.
    float3x3 cof = float3x3(cross(M3[1], M3[2]), cross(M3[2], M3[0]), cross(M3[0], M3[1]));
    float det = dot(M3[0], cross(M3[1], M3[2]));
    float3 skinned_n = cof * n * (det < 0.0 ? -1.0 : 1.0);

    float4 world = M * float4(p, 1.0);
    float4 window = g.model * world;
    float4 view = g.view * window;
    out.position = g.proj * view;
    out.normal = normalize((g.normal_mat * float4(skinned_n, 0.0)).xyz);
    // The body's front is nearly flat, which lights it flat: its diffuse
    // light also follows a soft ellipsoid around it (a painter's volume),
    // skinned like the real normal so it squashes with it.
    float3 proxy = (p - float3(0.0, 0.40, -0.03)) / float3(0.30 * 0.30, 0.40 * 0.40, 0.26 * 0.26);
    float3 skinned_proxy = cof * proxy * (det < 0.0 ? -1.0 : 1.0);
    out.soft_normal = normalize((g.normal_mat * float4(skinned_proxy, 0.0)).xyz);
    if (info.options.z > 0.5) {
        // A stone's eye lens (docs/caillou.md): the shell's normal under
        // it rides in COLOR_0.ba (x and y, 0.5 + 0.5 n; z toward the
        // viewer), so its lids lie flush with the stone.
        float2 f = float2(v.color.z, v.color.w) * 2.0 - 1.0;
        float3 under = float3(f, sqrt(saturate(1.0 - dot(f, f))));
        float3 skinned_under = cof * under * (det < 0.0 ? -1.0 : 1.0);
        out.soft_normal = normalize((g.normal_mat * float4(skinned_under, 0.0)).xyz);
    }
    out.uv0 = float2(v.uv0);
    out.uv1 = float2(v.uv1);
    out.color = float4(v.color);
    out.obj_view = normalize(transpose(M3) * g.view_obj.xyz);
    out.squash = length(M3 * float3(0.0, 0.0, 1.0));
    out.depth_m = -view.z / max(g.viewport.w, 1e-3);
    return out;
}

// Dual depth (docs/creature.md): the nearest front face in r, the nearest back
// face in g, blended with min.
fragment float2 thickness_fragment(VOut in [[stage_in]], bool front [[front_facing]]) {
    return front ? float2(in.depth_m, 100.0) : float2(100.0, in.depth_m);
}

// ---------------------------------------------------------------- mouth

struct Ink {
    float3 color;
    float alpha;
};

static void ink_over(thread Ink& ink, float3 color, float coverage) {
    coverage = saturate(coverage);
    ink.color = mix(ink.color, color, coverage);
    ink.alpha = max(ink.alpha, coverage);
}

static void filled_ellipse(thread Ink& ink, float2 m, float2 r, float cy, float sw, float aa, float3 tongue) {
    float2 q = m - float2(0.0, cy);
    float sd = ellipse_sd(q, r);
    float inside = cover(sd, aa);
    ink_over(ink, PLUM, inside);
    ink_over(ink, tongue, inside * smoothstep(-0.2, -0.6, q.y / r.y));
    ink_over(ink, INK, cover(abs(sd) - sw, aa));
}

// A furry kind's mouth (docs/tiggy.md): a cat's, its line a dark tone of
// its stripes. At rest the philtrum drops from the nose and parts into two
// little arcs; the roar (8) is wide, two fangs hanging from its top, the
// tongue in it. The other shapes are the jelly's, drawn under the philtrum.
static Ink cat_mouth(float2 m, int shape, float open, float wz, float sw, float aa,
                     float3 tongue, constant Globals& g) {
    Ink ink = {float3(0.0), 0.0};
    float3 line = mix(INK, g.freckle.rgb, 0.35);
    // The philtrum, from under the nose (its tip 0.031 m over the mouth).
    float top = 0.005;
    float philtrum = seg_dist(m, float2(0.0, top), float2(0.0, 0.029));
    if (shape == 0) {
        // Two little arcs from the philtrum, a cat's smile: wider and more
        // turned up with the curve.
        float r = 0.0105 * (1.0 + 0.3 * wz);
        float best = philtrum;
        for (int side = -1; side <= 1; side += 2) {
            float2 c = float2(float(side) * r, top + 0.002 * wz);
            float2 q = m - c;
            // The lower half of a circle, its ends rounded.
            float arc = q.y < 0.0 ? abs(length(q) - r) : min(length(q - float2(-r, 0.0)), length(q - float2(r, 0.0)));
            best = min(best, arc);
        }
        ink_over(ink, line, cover(best - sw, aa));
        return ink;
    }
    if (shape == 8) {
        // The roar: a wide mouth, flat on top, round below, as wide as the
        // muzzle wide open so it reads at the desktop's size.
        float o = max(open, 0.25);
        float hw = 0.030 + 0.020 * o;
        float depth = 0.016 + 0.044 * o;
        float2 q = m - float2(0.0, top);
        float sd = max(q.y, ellipse_sd(q, float2(hw, depth)));
        float inside = cover(sd, aa);
        ink_over(ink, PLUM, inside);
        ink_over(ink, tongue, inside * smoothstep(-0.45, -0.8, q.y / depth));
        // Two little fangs from its top, pointing down.
        float fang = 1e9;
        for (int side = -1; side <= 1; side += 2) {
            float2 f = q - float2(float(side) * hw * 0.55, 0.0);
            float len = 0.009 + 0.006 * o;
            float wide = 0.0048 * (1.0 + f.y / len);
            fang = min(fang, max(abs(f.x) - wide, max(-f.y - len, f.y)));
        }
        ink_over(ink, CREAM, cover(fang, aa) * inside);
        ink_over(ink, line, cover(abs(sd) - sw, aa));
        ink_over(ink, line, cover(philtrum - sw, aa));
        return ink;
    }
    // The others, the jelly's shapes in its line, under the philtrum.
    ink_over(ink, line, cover(philtrum - sw, aa));
    float2 q = m - float2(0.0, top - 0.004);
    if (shape == 1) {
        filled_ellipse(ink, q, float2(0.007 + 0.006 * open, 0.008 + 0.011 * open), -0.006, sw, aa, tongue);
    } else if (shape == 2) {
        float span = 0.016;
        float best = 1e9;
        float2 prev = float2(-span, 0.0);
        for (int i = 0; i <= 12; i++) {
            float x = -span + 2.0 * span * float(i) / 12.0;
            float2 next = float2(x, 0.002 * sin(x / span * 3.0 * PI));
            if (i > 0) best = min(best, seg_dist(q, prev, next));
            prev = next;
        }
        ink_over(ink, line, cover(best - sw, aa));
    } else if (shape == 3) {
        float hw = 0.016 * (1.0 + 0.3 * wz);
        float depth = 0.008 + 0.016 * open;
        float sd = max(q.y, ellipse_sd(q, float2(hw, depth)));
        float inside = cover(sd, aa);
        ink_over(ink, PLUM, inside);
        ink_over(ink, tongue, inside * smoothstep(-0.45, -0.75, q.y / depth));
        ink_over(ink, line, cover(abs(sd) - sw, aa));
    } else if (shape == 4) {
        float o = max(open, 0.15);
        filled_ellipse(ink, q, float2(0.026 * (0.5 + 0.5 * o), 0.036 * o), -0.036 * o * 0.75, sw, aa, tongue);
    } else if (shape == 6) {
        ink_over(ink, line, cover(seg_dist(q, float2(-0.013, 0.0), float2(0.013, 0.0)) - sw, aa));
    } else if (shape == 7) {
        ink_over(ink, line, cover(parabola_dist(q, 0.009, -0.003, 0.006) - sw, aa));
    }
    return ink;
}

// A furry kind's mouth decal (fur.metal): the jelly's measures, a cat's
// shapes.
static Ink cat_mouth_decal(float2 m, float2 aa2, constant Globals& g) {
    Ink ink = {float3(0.0), 0.0};
    if (abs(m.x) > 0.07 || abs(m.y) > 0.08) return ink;
    int shape = int(g.mouth.x + 0.5);
    float open = g.mouth.y;
    float wz = g.mouth.z;
    if (shape == 5) {
        shape = g.mouth.w > 0.5 ? 1 : 0;
        open = max(open, 0.3);
    }
    float aa = max(length(aa2), 1e-5) * 0.85;
    float sw = max(0.003, aa * 1.0);
    if (shape == 0 && open > 0.15) shape = 3;
    return cat_mouth(m, shape, open, wz, sw, aa, g.cheek.rgb * 0.9, g);
}

// docs/creature.md: the mouth decal in TEXCOORD_1 meters, origin at its centre.
static Ink mouth_decal(float2 m, float2 aa2, constant Globals& g) {
    Ink ink = {float3(0.0), 0.0};
    if (abs(m.x) > 0.07 || abs(m.y) > 0.08) return ink;
    int shape = int(g.mouth.x + 0.5);
    float open = g.mouth.y;
    float wz = g.mouth.z;
    if (shape == 5) {
        shape = g.mouth.w > 0.5 ? 1 : 0;
        open = max(open, 0.3);
    }
    float aa = max(length(aa2), 1e-5) * 0.85;
    // Never thinner than about 1 pt (0.006 m), nor than 1.7 px: at 1x and
    // Tiny a thinner line greys into the body.
    float sw = max(0.003, aa * 1.0);
    float w = 0.05 * (1.0 + 0.35 * wz);
    float hw = w * 0.5;
    float3 tongue = g.cheek.rgb * 0.9;
    if (shape == 0 && open > 0.15) shape = 3;
    if (shape == 0) {
        float depth = 0.009 + 0.006 * wz;
        float d = parabola_dist(m, hw, depth * 0.4, -depth);
        ink_over(ink, INK, cover(d - sw, aa));
    } else if (shape == 1) {
        filled_ellipse(ink, m, float2(0.008 + 0.008 * open, 0.009 + 0.014 * open), 0.0, sw, aa, tongue);
    } else if (shape == 2) {
        float best = 1e9;
        float span = hw * 0.8;
        float2 prev = float2(-span, 0.0);
        for (int i = 0; i <= 16; i++) {
            float x = -span + 2.0 * span * float(i) / 16.0;
            float y = 0.0025 * sin(x / span * 3.0 * PI) + 0.006 * wz * (1.0 - (x / hw) * (x / hw));
            float2 next = float2(x, y);
            if (i > 0) best = min(best, seg_dist(m, prev, next));
            prev = next;
        }
        ink_over(ink, INK, cover(best - sw, aa));
    } else if (shape == 3) {
        float depth = 0.008 + 0.018 * open;
        float top = 0.003;
        float2 q = m - float2(0.0, top);
        float sd = max(q.y, ellipse_sd(q, float2(hw, depth)));
        float inside = cover(sd, aa);
        ink_over(ink, PLUM, inside);
        ink_over(ink, tongue, inside * smoothstep(-0.45, -0.75, q.y / depth));
        ink_over(ink, INK, cover(abs(sd) - sw, aa));
    } else if (shape == 4) {
        float o = max(open, 0.15);
        filled_ellipse(ink, m, float2(0.035 * (0.5 + 0.5 * o), 0.045 * o), -0.045 * o * 0.6, sw, aa, tongue);
    } else if (shape == 6) {
        float d = seg_dist(m, float2(-hw * 0.8, 0.0), float2(hw * 0.8, 0.0));
        ink_over(ink, INK, cover(d - sw, aa));
    } else if (shape == 7) {
        float d = parabola_dist(m, 0.011, -0.003, 0.007);
        ink_over(ink, INK, cover(d - sw, aa));
    }
    return ink;
}

// ---------------------------------------------------------------- body

// The freckles: a horseshoe open at the top, freckle 0 at 57 deg round the
// hole, ids clockwise seen from the front every 32.67 deg (jelly_spec.py).
constant float FRECKLES = 10.0;
constant float FRECKLE_PHASE = 57.0;
constant float FRECKLE_STEP = 294.0 / 9.0;

static float freckle_level(float id, constant Globals& g) {
    float idle = g.misc.y > 0.5 ? 0.12 : 0.0;
    float level = g.fx.y;
    if (g.fx.z >= 0.0 && id >= 0.0) {
        // The chase: a bright head running round the ring, a soft tail.
        float along = fract(id / FRECKLES - g.fx.z);
        float head = pow(1.0 - along, 6.0) + 0.5 * pow(1.0 - along, 2.0);
        level = g.fx.y * (0.2 + 0.8 * saturate(head));
    }
    return max(level, idle);
}

fragment float4 body_fragment(VOut in [[stage_in]],
                              bool front [[front_facing]],
                              constant Globals& g [[buffer(0)]],
                              constant DrawInfo& info [[buffer(1)]],
                              texture2d<float> mask [[texture(0)]],
                              texture2d<float> thick [[texture(1)]],
                              sampler smooth [[sampler(0)]],
                              sampler nearest [[sampler(1)]]) {
    int kind = int(info.material.x + 0.5);
    float3 N = normalize(in.normal);
    if (!front) N = -N;
    // Derivatives before any branch.
    float2 mouth_uv = float2(in.uv1.x, 1.0 - in.uv1.y);
    float2 mouth_aa = fwidth(mouth_uv);
    float4 m = mask.sample(smooth, in.uv0);
    float lining_w = 2.0 * fwidth(m.r);

    // A coat change sweeps out from the hole: COLOR_0.A on the body.
    Pal p = palette_at(g, kind == 0 ? in.color.a : hole_distance(in.rest_pos));

    Jelly s;
    s.N = N;
    s.Nd = N;
    // The baked AO is per vertex and blotchy at the lens seams: half of it.
    s.ao = mix(1.0, in.color.r, 0.5);
    s.sheen = 0.0;
    s.trans = 1.0;
    s.clearcoat = 1.0;
    s.rough = 0.5;
    s.spec = 1.0;
    s.albedo = p.body;
    s.trans_tint = p.sss;
    s.sss = p.sss;
    s.rim = p.rim;
    float3 emissive = float3(0.0);

    if (kind == 1) {
        // docs/creature.md: feet and nub tips.
        s.albedo = p.feet;
        s.trans = 0.4;
        s.clearcoat = 0.5;
        if (in.rest_normal.y < -0.5) {
            s.rough = 0.3;
            s.albedo *= 0.9;
        }
    } else if (kind == 3) {
        // docs/creature.md: the antenna loop, the most luminous thing on it.
        s.albedo = p.loop_c;
        // A gummy glows its own colour: the loop's light stays lime.
        s.trans_tint = mix(p.sss, p.loop_c, 0.85) * 0.7;
        s.trans = 1.6;
        // Glossier than the body: a boiled sweet, not flat paint.
        s.clearcoat = 1.3;
        s.rough = 0.35;
    } else if (kind == 2) {
        // The stem is thin all along: its glow is held back so it reads as
        // one soft rod, not blotches where the light lines up.
        s.trans = 0.7;
    } else if (kind == 0) {
        s.sheen = in.color.b;
        // The soft volume, away from the tunnel (COLOR_0.A: 0 on the inner
        // wall, 1 on the outer edge) where the proxy would face the wrong way.
        float3 soft = normalize(in.soft_normal) * (front ? 1.0 : -1.0);
        float away = smoothstep(0.04, 0.3, in.color.a);
        s.Nd = normalize(mix(N, soft, 0.55 * away));
    }

    // Thickness: the dual depth pass where it ran, else the baked one.
    float baked = in.color.g * 0.4 * in.squash;
    s.thickness = baked;
    if (g.flags.x > 0.5 && (kind == 0 || kind == 2)) {
        float2 fb = thick.read(uint2(in.position.xy)).xy;
        if (fb.x < 50.0 && fb.y < 50.0) {
            s.thickness = clamp(fb.y - fb.x, 0.0, 0.6);
        }
    }

    float id_raw = mask.sample(nearest, in.uv0).a;
    // How much of the porthole's warm frame this is (its ring, its glow).
    float frame = 0.0;
    if (info.material.z > 0.5) {
        // The painted ring is soft over a few texels: crisp it to a frame,
        // still a pixel or so of antialiasing.
        float lining = saturate((m.r - 0.5) / max(lining_w, 0.25) + 0.5);
        // The light through the porthole's rim spreads past the painted
        // ring: a blurrier read of the mask tints it warm, peach, not muddy.
        // COLOR_0.A is the distance from the hole, 0 on the inner wall.
        float glow = max(lining, smoothstep(0.15, 0.04, in.color.a));
        frame = max(lining, 0.5 * glow);
        s.albedo = mix(s.albedo, p.lining, lining);
        s.trans *= mix(1.0, 1.3, glow);
        s.trans_tint = mix(s.trans_tint, mix(p.sss, p.lining, 0.8), glow);
        s.sheen *= 1.0 - lining;
        s.albedo = mix(s.albedo, p.cheek, 0.7 * g.fx.x * m.g);
        float freckle = m.b;
        float id = id_raw > 0.02 ? round(id_raw * 13.0) - 1.0 : -1.0;
        if (id < 0.0 && freckle > 0.01) {
            // The antialiased rim of a freckle, outside its id: by angle.
            float2 c = in.rest_pos.xy - float2(0.0, 0.31);
            float deg = atan2(c.y, c.x) * 180.0 / PI;
            float turned = fmod(FRECKLE_PHASE - deg + 720.0, 360.0);
            id = min(round(turned / FRECKLE_STEP), FRECKLES - 1.0);
        }
        s.albedo = mix(s.albedo, p.freckle, freckle);
        emissive = p.glow * freckle_level(id, g) * freckle;
    }

    if (info.material.w > 0.5 && in.rest_normal.z > 0.2) {
        Ink ink = mouth_decal(mouth_uv, mouth_aa, g);
        s.albedo = mix(s.albedo, ink.color, ink.alpha);
        s.sheen *= 1.0 - ink.alpha;
        s.spec *= 1.0 - 0.7 * ink.alpha;
    }

    // The wipe's front: a band 15% lighter.
    s.albedo *= 1.0 + 0.15 * p.band;

    // Wet: sad eyes and a glossier coat.
    if (g.gaze.w > 0.5) s.clearcoat *= 1.15;

    float3 color = shade_jelly(s, g);
    // The frame lit through glows saturated; held back a little so the
    // window, not a rubber ring, is what one sees.
    color = mix(color, float3(luma(color)), 0.25 * frame);

    if (kind == 3) {
        // docs/creature.md: the loop's thin-film iridescence at grazing angles.
        float nv = saturate(dot(N, float3(0.0, 0.0, 1.0)));
        float graze = pow(1.0 - nv, 1.5);
        float t = 280.0 + 120.0 * sin(in.rest_pos.x * 60.0 + in.rest_pos.y * 40.0);
        float3 film = thin_film(t, nv) * max(luma(color), 0.25) * 1.5;
        color = mix(color, film, 0.3 * graze);
    }

    // docs/creature.md: the swallowed light, through the jelly.
    if (g.inner.w > 0.0) {
        float d = distance(in.rest_pos, g.inner.xyz);
        color += p.sss * float3(1.0, 0.85, 0.7) * g.inner.w * 1.6 * exp(-d * d / 0.006)
                 * exp(-s.thickness * 2.0);
    }

    color = tonemap(color);
    color = min(color + emissive, 1.0);
    return float4(color, 1.0);
}

// ---------------------------------------------------------------- eyes

// docs/creature.md: everything inside the lens is drawn here, in lens space p
// (-1..1 over the lens both ways, y up). The documented radii and centres are
// in lens UV (0..1): twice that in p. The lens is 1.25 times taller than
// wide, so the round parts (iris, pupil, highlights) use `ps`, p with y in
// lens widths, where a circle is round on screen.
// `FUR`: a furry kind's eyes (`fur_eye_fragment`, docs/tiggy.md): fur
// lids, a cat's pupils and shine, bigger catchlights. `RIND`: a fruity
// kind's (`rind_eye_fragment`, docs/melow.md): satin rind lids. `CLAY`:
// a potted plant's (`plant_eye_fragment`, docs/sprig.md): clay lids, as
// glossy as its pot's glaze. A template, so the jelly's and the stone's
// eyes compile as they did.
template <bool FUR, bool RIND = false, bool CLAY = false>
static float4 eye_color(VOut in, constant Globals& g, constant DrawInfo& info) {
    float2 p = float2(in.uv0.x * 2.0 - 1.0, 1.0 - 2.0 * in.uv0.y);
    const float aspect = 1.25;
    float2 ps = float2(p.x, p.y * aspect);
    bool right = info.material.y > 0.5;
    float4 lid = right ? g.lid_r : g.lid_l;
    bool stone_lids = info.options.z > 0.5;
    const bool fur_lids = FUR;
    float lens_d = hole_distance(in.rest_pos);
    if (stone_lids || fur_lids || RIND || CLAY) lens_d = geode_distance(in.rest_pos, g);
    Pal pal = palette_at(g, lens_d);
    float3 iris_col = right ? pal.iris_r : pal.iris_l;
    int shape = int(lid.z + 0.5);
    float mirror = g.misc.w;
    float aa = max(max(fwidth(ps.x), fwidth(ps.y)), 1e-4) * 1.1;
    float3 N = normalize(in.normal);
    float nl = dot(N, g.key_dir.xyz);
    float soft = 0.84 + 0.2 * saturate((nl + 0.45) / 1.45);
    // A view-fixed frame: x points to the viewer's right even when mirrored.
    float2 pv = float2(ps.x * mirror, ps.y);

    // The lens rim sits in the body: a soft occlusion ring (fainter in fur,
    // where it would draw a grey outline on a pale coat).
    float rim = length(p);
    float occlusion = mix(FUR ? 0.93 : 0.85, 1.0, smoothstep(1.02, 0.72, rim));

    float3 col = tonemap(CREAM * soft * 0.93 * occlusion);

    // The lid, shaded like the body with the lens normal.
    Jelly lid_s;
    lid_s.albedo = pal.body * (1.0 + 0.15 * pal.band);
    lid_s.N = N;
    lid_s.Nd = N;
    lid_s.ao = 1.0;
    lid_s.thickness = 0.3;
    lid_s.sheen = 0.3;
    lid_s.trans = 1.0;
    lid_s.trans_tint = pal.sss;
    lid_s.sss = pal.sss;
    lid_s.rim = pal.rim;
    lid_s.clearcoat = 1.0;
    lid_s.rough = 0.5;
    lid_s.spec = 1.0;
    float3 lid_col;
    if (stone_lids) {
        // A stone's lids (stone.metal): matte, nothing seen through, and
        // lying with the stone round them (the shell's normal under the
        // lens, not its dome: `soft_normal` for a stone's lens) with hardly
        // a ring, so a shut eye is a line drawn on the
        // stone, not a bump.
        float3 flush = normalize(in.soft_normal);
        Jelly stone = lid_s;
        stone.N = flush;
        stone.Nd = flush;
        stone.thickness = 0.0;
        stone.sheen = 0.0;
        stone.trans = 0.0;
        stone.clearcoat = 0.08;
        stone.rough = 0.62;
        stone.spec = 0.75;
        stone.sss = stone.albedo * float3(1.12, 1.0, 0.86);
        stone.trans_tint = stone.sss;
        // The stone's own extras (stone.metal): the bounce in its shadow
        // side and its broad polish, so the lid is the stone's tone.
        float3 H = normalize(g.key_dir.xyz + float3(0.0, 0.0, 1.0));
        float3 lit = shade_jelly(stone, g) + stone.albedo * g.sky.rgb * 0.12
                     + g.key_col.rgb * 0.09 * pow(saturate(dot(flush, H)), 14.0);
        lid_col = tonemap(lit * mix(0.96, 1.0, smoothstep(1.02, 0.8, rim)));
    } else if (fur_lids) {
        // Fur lids (fur.metal): matte, nothing seen through, a soft sheen,
        // lit mostly with the head's round (`soft_normal`, the body's proxy
        // volume) rather than the lens's dome, so a shut eye lies on the
        // face instead of bulging out of it; a soft crease round it.
        // All of it toward the lens's rim, so the lid's edge meets the fur
        // round it without a dark ring.
        float3 face_n = normalize(mix(N, normalize(in.soft_normal), mix(0.7, 1.0, smoothstep(0.55, 0.95, rim))));
        Jelly fur = lid_s;
        fur.N = face_n;
        fur.Nd = face_n;
        // As the fur round it (fur_fragment), so the lid is of the face.
        fur.thickness = 0.0;
        fur.sheen = 1.2;
        fur.trans = 0.0;
        fur.clearcoat = 0.0;
        fur.rough = 0.85;
        fur.spec = 0.25;
        fur.sss = fur.albedo * float3(1.15, 0.98, 0.85);
        fur.trans_tint = fur.sss;
        float3 lit = shade_jelly(fur, g) + fur.albedo * g.sky.rgb * 0.10;
        float facing = saturate(face_n.z);
        lit *= 1.0 - 0.09 * pow(facing, 3.0) * saturate(dot(face_n, g.key_dir.xyz) + 0.3);
        // The fur's glint (`ctrl_fx.y`) over the lids too.
        float3 sheen_col = mix(fur.albedo * 1.6, SHEEN, 0.08 + 0.7 * saturate(luma(fur.albedo) * 2.0));
        lit += sheen_col * g.crystal.x * 0.12;
        lid_col = tonemap(lit);
    } else if (RIND) {
        // Rind lids (melow.metal): waxy, nothing seen through, lit mostly
        // with the head's round toward the lens's rim, so a shut eye lies
        // on the melon; a satin lobe, no gummy coat.
        float3 face_n = normalize(mix(N, normalize(in.soft_normal), mix(0.5, 1.0, smoothstep(0.55, 0.95, rim))));
        Jelly rind = lid_s;
        rind.N = face_n;
        rind.Nd = face_n;
        rind.thickness = 0.0;
        rind.sheen = 0.0;
        rind.trans = 0.0;
        rind.clearcoat = 0.0;
        rind.rough = 0.5;
        rind.spec = 0.6;
        rind.sss = rind.albedo * float3(1.08, 1.04, 0.86);
        rind.trans_tint = rind.sss;
        lid_col = tonemap(shade_jelly(rind, g) + rind.albedo * g.sky.rgb * 0.08);
    } else if (CLAY) {
        // Clay lids (sprig.metal): the pot's clay, nothing seen through,
        // lit with the pot's round toward the lens's rim so a shut eye
        // lies on the pot; its glaze's sheen, crisper the glossier it is.
        float3 face_n = normalize(mix(N, normalize(in.soft_normal), mix(0.8, 1.0, smoothstep(0.45, 0.9, rim))));
        float glaze = g.plant.y;
        Jelly clay = lid_s;
        clay.N = face_n;
        clay.Nd = face_n;
        clay.thickness = 0.0;
        clay.sheen = 0.0;
        clay.trans = 0.0;
        // (No crisp coat: on a lens's dome it would bead up, a bump.)
        clay.clearcoat = 0.0;
        clay.rough = mix(0.75, 0.45, glaze);
        clay.spec = mix(0.25, 0.6, glaze);
        clay.sss = clay.albedo * float3(1.12, 1.0, 0.86);
        clay.trans_tint = clay.sss;
        lid_col = tonemap(shade_jelly(clay, g) + clay.albedo * g.sky.rgb * 0.10);
    } else {
        lid_col = tonemap(shade_jelly(lid_s, g) * occlusion);
    }
    float3 line_col = tonemap(pal.lid_line * (0.75 + 0.25 * soft));

    float spark = 0.0;
    // How much of this point a lid covers (a furry kind's, for its glint).
    float on_lid = 0.0;
    if (shape == 0 || shape == 4 || shape == 5) {
        // Parallax: iris and pupil sit 0.02 m inside the lens (0.05 m is
        // one unit of ps).
        float3 V = in.obj_view;
        float2 parallax = -V.xy * 0.02 / max(V.z, 0.35) / 0.05;
        // The iris leaves a ring of white round it, so the gaze reads at a
        // glance; it travels a little further for the same reason.
        float2 c = g.gaze.xy * float2(0.46, 0.46 * aspect) + parallax;
        float d = length(ps - c);
        float r_iris = 0.74;
        float rel = saturate(d / r_iris);
        float3 iris = iris_col * (1.0 - 0.30 * rel * rel);
        float lower = smoothstep(0.1, -0.5, ps.y - c.y);
        iris = mix(iris, min(iris_col * 1.25, 1.0), 0.25 * lower);
        // Fine radial streaks, so the iris reads as an iris up close.
        float ang = atan2(ps.y - c.y, ps.x - c.x);
        iris *= 0.94 + 0.06 * sin(ang * 23.0 + sin(ang * 7.0) * 2.0) * smoothstep(0.2, 0.6, rel);
        float3 iris_lit = tonemap(iris * soft * occlusion);
        col = mix(col, iris_lit, cover(d - r_iris, aa));
        // The limbal ring: 0.08 wide (0.04 of UV), darker.
        float ring = smoothstep(r_iris - 0.12, r_iris - 0.04, d) * cover(d - r_iris, aa);
        col = mix(col, col * 0.62, ring * 0.7);
        // The pupil a touch rounder than the face data's at rest: reads
        // softer, younger.
        float rp = shape == 4 ? 0.24 : 2.0 * g.gaze.z * (0.26 / 0.24);
        if (fur_lids) {
            // A cat's pupil: narrowed to a slit as the clip shrinks it
            // (smug, in bright light), a wide round one when it grows
            // (hunting); the eye shine (ctrl_fx.z) lights it the iris's
            // colour, a cat's eyes catching the light.
            float slit = g.fur.y;
            float2 rr = rp * float2(mix(1.0, 0.32, slit), mix(1.0, 2.4, slit));
            rr.y = min(rr.y, 0.66);
            float pd = ellipse_sd(ps - c, rr);
            float pw = max(aa, 1e-4);
            float pupil = cover(pd, pw);
            float shine = g.fx.w;
            float3 glow = tonemap(min(iris_col * 1.6 + 0.08, 1.0));
            float3 dark_pupil = tonemap(INK);
            // The glow rises from the pupil's rim, its middle kept dark so
            // the gaze still reads.
            float depth = saturate(-pd / max(min(rr.x, rr.y), 1e-3));
            float3 pupil_col = mix(dark_pupil, glow, shine * (0.1 + 0.5 * (1.0 - smoothstep(0.05, 0.5, depth))));
            col = mix(col, pupil_col, pupil);
            // Shining, the iris brightens round it too.
            col += 0.18 * shine * iris_col * cover(d - r_iris, aa) * (1.0 - pupil);
        } else {
            col = mix(col, tonemap(INK), cover(d - rp, aa));
        }

        // Highlights in view space, half following the iris so they stay
        // on it: big up-left, small down-right (on the pupil's edge), drawn
        // over the lids below so a lid never wipes the spark out.
        float2 cv = float2(c.x * mirror, c.y) * 0.5;
        float2 h = pv - (cv + float2(-0.28, 0.30));
        if (shape == 5) {
            // Proud: the big one becomes a four-point star.
            float2 sa = abs(h) / 0.36;
            float f = pow(sa.x, 0.55) + pow(sa.y, 0.55) - 1.0;
            float w = max(fwidth(f), 1e-4);
            spark = saturate(0.5 - f / w);
        } else {
            spark = cover(length(h) - (fur_lids ? 0.3 : 0.24), aa);
        }
        if (fur_lids) {
            // A cheeky look: a bigger second catchlight, a third pin point.
            spark = max(spark, cover(length(pv - (cv + float2(0.28, -0.26))) - 0.13, aa));
            spark = max(spark, cover(length(pv - (cv + float2(0.02, 0.40))) - 0.06, aa));
        }
        spark = max(spark, cover(length(pv - (cv + float2(0.26, -0.24))) - 0.09, aa));
        if (shape == 4) {
            spark = max(spark, cover(length(pv - (cv + float2(0.30, 0.34))) - 0.07, aa));
        }
    } else if (shape == 3) {
        // Dizzy: an ink spiral.
        float th = atan2(ps.y, ps.x * mirror);
        float r = length(ps);
        float best = 1e9;
        for (int k = 0; k < 4; k++) {
            float rk = 0.06 + 0.13 * ((th + PI) / (2.0 * PI) + float(k));
            best = min(best, abs(r - rk));
        }
        col = mix(col, tonemap(INK), cover(best - 0.05, aa) * step(r, 0.62));
    }

    if (shape == 1 || shape == 2) {
        // Happy "^" or closed: the lens is all lid, with an ink stroke.
        col = lid_col;
        on_lid = 1.0;
        // A fruity kind's shut eye is a lid line high on the lens: its
        // glasses' brow bar hides the middle of its eyes when they are
        // lowered, and a lid over them with no line reads as an empty one.
        // Its "^" too: high, so it shows over the frame as it peeks over
        // its glasses (its coucou back from hiding, `motion::shades`).
        float d = shape == 1 ? (RIND ? parabola_dist(p, 0.62, 0.26, 0.38)
                                     : parabola_dist(p, 0.6, 0.30 - 0.85 * 0.36, 0.85 * 0.36))
                  : RIND     ? parabola_dist(p, 0.62, 0.44, -0.28)
                             : parabola_dist(p, 0.62, -0.02, -0.32);
        float stroke = 0.045;
        if (fur_lids) {
            // On fur, a little bolder, in a soft crease.
            stroke = 0.062;
            col *= 1.0 - 0.1 * (1.0 - smoothstep(0.0, 0.22, d - stroke));
        }
        if (stone_lids) {
            // On a stone, bolder, in a soft crease, so it reads at desktop
            // size against a matte grey.
            stroke = 0.075;
            col *= 1.0 - 0.14 * (1.0 - smoothstep(0.0, 0.24, d - stroke));
        }
        if (RIND) {
            // On the rind, bold in its lid line's colour, in a soft crease.
            // Its "^" bolder and in its brows' tone: deep on a pale rind,
            // cream on a dark one (melow.metal's `dark_rind`); the lid
            // line's green greys into the melon at desktop size.
            float3 ink = line_col;
            stroke = 0.07;
            if (shape == 1) {
                float pale = smoothstep(0.2, 0.32, luma(pal.body));
                ink = mix(tonemap(CREAM * 0.86), mix(line_col, tonemap(INK), 0.6), pale);
                stroke = 0.1;
            }
            col *= 1.0 - 0.12 * (1.0 - smoothstep(0.0, 0.24, d - stroke));
            col = mix(col, ink, cover(d - stroke, aa));
        } else {
            col = mix(col, tonemap(INK), cover(d - stroke, aa));
        }
    } else {
        float up = lid.x;
        float low = lid.y;
        float ct = cos(lid.w);
        float st = sin(lid.w);
        float yr = -st * p.x + ct * p.y;
        float x2 = p.x * p.x;
        // Lid edges: the upper gently arched like a real lid, the lower
        // bowed up in the middle, a cheek pushing it (content, not bored).
        float yu = 1.0 - 2.0 * up + 0.12 * (1.0 - x2) * smoothstep(0.0, 0.2, up);
        float yl = -1.0 + 2.0 * low + 0.22 * (1.0 - x2) * smoothstep(0.0, 0.2, low);
        if (g.gaze.w > 0.5) {
            // Wet: a row of three bright dots along the lower lid.
            float row = max(yl, -0.72) + 0.16;
            for (int k = -1; k <= 1; k++) {
                float2 dot_c = float2(0.3 * float(k), row - 0.05 * abs(float(k)));
                float2 dd = (p - dot_c) * float2(1.0, aspect);
                col = mix(col, CREAM, cover(length(dd) - 0.07, aa));
            }
        }
        // The soft shadow the upper lid casts.
        col *= 1.0 - 0.08 * smoothstep(yu - 0.25, yu, yr) * step(0.01, up);
        float lower_cover = cover(yr - yl, aa) * step(0.005, low);
        float upper_cover = cover(yu - yr, aa) * step(0.005, up);
        col = mix(col, lid_col, max(upper_cover, lower_cover));
        on_lid = max(upper_cover, lower_cover);
        // Only the upper lid gets a line, fine and half tinted, and only
        // once it is well down: sleepy or sly, never a bored blind.
        // Shut, it is the lash line a closed eye reads by: full and bolder.
        float shut = smoothstep(0.7, 0.95, up);
        float3 lid_ink = mix(lid_col, line_col, mix(0.5, 1.0, shut));
        float lash = mix(0.018, 0.035, shut);
        if (stone_lids) {
            // A stone's lash line shuts to the same bold ink as its ^^.
            lid_ink = mix(lid_ink, tonemap(INK), shut);
            lash = mix(0.022, 0.075, shut);
        }
        col = mix(col, lid_ink, cover(abs(yr - yu) - lash, aa) * smoothstep(0.35, 0.5, up));
        if (RIND) {
            // Shut, a fruity kind's lid shows its line high on the lens,
            // where it shows over its glasses' brow bar (a shut eye's own
            // line, as for shape 2), not a bare lid like an empty eye.
            float crease = parabola_dist(float2(p.x, yr), 0.62, 0.44, -0.28);
            col *= 1.0 - 0.12 * shut * (1.0 - smoothstep(0.0, 0.24, crease - 0.07));
            col = mix(col, line_col, cover(crease - 0.07, aa) * shut);
        }
        // The sparks stay in the open part of the eye.
        spark *= cover(yr - (yu - 0.05), aa) * cover((yl + 0.05) - yr, aa);
    }
    col = mix(col, CREAM, spark);

    // A faint wet glint where the lens dome catches the key light.
    float3 H = normalize(g.key_dir.xyz + float3(0.0, 0.0, 1.0));
    float glint = smoothstep(0.6, 0.75, ggx_shape(saturate(dot(N, H)), 0.12)) * 0.35;
    if (fur_lids) {
        // Fur never shines: no glint where a lid covers the lens.
        glint *= 1.0 - on_lid;
    }
    if (RIND) {
        // A shut rind eye is waxy: no wet glint on its lid.
        float covered = (shape == 1 || shape == 2) ? 1.0 : smoothstep(0.6, 0.95, lid.x);
        glint *= 1.0 - covered;
    }
    if (stone_lids) {
        // A shut stone eye is dry: no glint on its lid.
        float covered = (shape == 1 || shape == 2) ? 1.0 : smoothstep(0.6, 0.95, lid.x);
        glint *= 1.0 - covered;
    }
    col = min(col + glint * (g.gaze.w > 0.5 ? 1.5 : 1.0), 1.0);
    return float4(col, 1.0);
}

fragment float4 eye_fragment(VOut in [[stage_in]],
                             constant Globals& g [[buffer(0)]],
                             constant DrawInfo& info [[buffer(1)]]) {
    return eye_color<false>(in, g, info);
}

fragment float4 fur_eye_fragment(VOut in [[stage_in]],
                                 constant Globals& g [[buffer(0)]],
                                 constant DrawInfo& info [[buffer(1)]]) {
    return eye_color<true>(in, g, info);
}

fragment float4 rind_eye_fragment(VOut in [[stage_in]],
                                  constant Globals& g [[buffer(0)]],
                                  constant DrawInfo& info [[buffer(1)]]) {
    return eye_color<false, true>(in, g, info);
}

fragment float4 plant_eye_fragment(VOut in [[stage_in]],
                                   constant Globals& g [[buffer(0)]],
                                   constant DrawInfo& info [[buffer(1)]]) {
    return eye_color<false, false, true>(in, g, info);
}
