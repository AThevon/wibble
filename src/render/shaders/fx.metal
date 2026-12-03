// What is not the creature's body: the contact shadow (docs/creature.md), the
// particles (docs/creature.md), and the last pass that encodes the linear image
// to sRGB, premultiplied, into the window's target.

struct Flat {
    float4 position [[position]];
    float2 q;          // shape space
    float2 win;        // window points
};

// ---------------------------------------------------------------- shadow

vertex Flat shadow_vertex(uint vid [[vertex_id]], constant Globals& g [[buffer(1)]]) {
    float2 corner = float2(float(vid & 1u), float((vid >> 1) & 1u)) * 2.0 - 1.0;
    float scale = g.shadow.z;
    float hw = g.shadow2.y * scale * 1.1;
    float hh = g.shadow2.z * scale * 1.6;
    // Kept above the window's bottom: its centre is raised by its half height.
    float2 centre = float2(g.shadow.x, g.shadow.y + g.shadow2.z * scale);
    float2 win = centre + corner * float2(hw, hh);
    Flat out;
    out.win = win;
    out.q = win - centre;
    float2 window_size = g.viewport.xy / g.viewport.z;
    out.position = float4(win / window_size * 2.0 - 1.0, 0.5, 1.0);
    return out;
}

fragment float4 shadow_fragment(Flat in [[stage_in]], constant Globals& g [[buffer(0)]]) {
    float scale = g.shadow.z;
    float2 radii = float2(g.shadow2.y, g.shadow2.z) * scale;
    float2 e = in.q / radii;
    float r2 = dot(e, e);
    float a = r2 < 1.0 ? (1.0 - r2) * (1.0 - r2) : 0.0;
    a *= g.shadow.w;
    // The two foot spots while planted.
    if (g.shadow2.x > 0.0) {
        for (int side = -1; side <= 1; side += 2) {
            // Just behind the soles, on the ground line.
            float2 c = float2(float(side) * g.shadow2.w * scale, -radii.y + 0.022 * g.viewport.w);
            float2 f = (in.q - c) / (float2(0.07, 0.022) * g.viewport.w);
            float fr = dot(f, f);
            float spot = fr < 1.0 ? (1.0 - fr) * (1.0 - fr) * g.shadow2.x : 0.0;
            a = 1.0 - (1.0 - a) * (1.0 - spot);
        }
    }
    if (in.win.y < 0.0 || a <= 0.0) discard_fragment();
    return float4(SHADOW * a, a);
}

// ---------------------------------------------------------------- particles

struct GpuParticle {
    float4 position_size;  // window points (before the offset), diameter m
    float4 kind_age;       // kind, progress, age, seed
    float4 extra;          // glyph, points per meter
};

struct Sprite {
    float4 position [[position]];
    float2 q;
    float kind;
    float progress;
    float age;
    float seed;
    float glyph;
    float radius_px;
};

// How big each kind is over its life.
static float sprite_scale(int kind, float k, float age) {
    if (kind == 2) {
        // Sparkle: 0, 1.2, 1, 0.
        if (k < 0.3) return 1.2 * smoothstep(0.0, 0.3, k);
        if (k < 0.55) return mix(1.2, 1.0, (k - 0.3) / 0.25);
        return mix(1.0, 0.0, smoothstep(0.55, 1.0, k));
    }
    if (kind == 4 || kind == 9) return 1.0;
    if (kind == 3 || kind == 7) return 1.0;
    // Dust: swells as it thins out.
    if (kind == 8) return 0.7 + 1.9 * sqrt(k);
    // Bubbles blow up quickly, then hold.
    return smoothstep(0.0, 0.12, age) * 0.85 + 0.15;
}

vertex Sprite particle_vertex(uint vid [[vertex_id]],
                              uint iid [[instance_id]],
                              constant GpuParticle* particles [[buffer(0)]],
                              constant Globals& g [[buffer(1)]]) {
    GpuParticle p = particles[iid];
    int kind = int(p.kind_age.x + 0.5);
    float2 corner = float2(float(vid & 1u), float((vid >> 1) & 1u)) * 2.0 - 1.0;
    // Particles live in the window (particles.rs), shifted with the creature.
    float4 centre = g.view * float4(p.position_size.xyz + float3(g.flags.zw, 0.0), 1.0);
    float radius = 0.5 * p.position_size.w * p.extra.y * sprite_scale(kind, p.kind_age.y, p.kind_age.z);
    // A mineral's or a furry kind's hearts (particle_fragment) want more
    // room than a bubble.
    if (kind == 0 && (g.look.x > 0.5 || g.fur.x > 0.5 || g.fruit.x > 0.5 || g.plant.x > 0.5)) radius *= 1.5;
    if (kind == 2 && p.extra.x > 7.5) {
        // A note pops in a little, then holds its size as it floats up.
        radius = 0.5 * p.position_size.w * p.extra.y * (0.6 + 0.4 * smoothstep(0.0, 0.12, p.kind_age.y));
    }
    // A fruity or a potted kind's z is a letter, bolder than a bubble's.
    if (kind == 1 && (g.fruit.x > 0.5 || g.plant.x > 0.5)) radius *= 1.5;
    if (kind == 8 && g.plant.x > 0.5 && p.extra.x > 10.5) {
        // A potted plant's bits (plant_particle): pollen swells a little
        // as it thins; a crumb, a seed and a petal keep their size.
        float k = p.kind_age.y;
        float grow = p.extra.x < 11.5 ? 0.8 + 0.7 * sqrt(k) : 1.0;
        radius = 0.5 * p.position_size.w * p.extra.y * grow;
    }
    if (g.fur.x > 0.5) {
        // A furry kind's z is a letter, bolder than a bubble's; its tufts
        // do not swell as dust does: they turn as they flutter down.
        if (kind == 1) radius *= 1.5;
        if (kind == 8 && p.extra.x < 9.5) {
            float k = p.kind_age.y;
            radius = 0.5 * p.position_size.w * p.extra.y * (0.75 + 0.25 * smoothstep(0.0, 0.15, k));
        }
    }
    float margin = 1.25;
    float4 view = centre + float4(corner * radius * margin, 0.0, 0.0);
    Sprite out;
    out.position = g.proj * view;
    out.q = corner * margin;
    out.kind = float(kind);
    out.progress = p.kind_age.y;
    out.age = p.kind_age.z;
    out.seed = p.kind_age.w;
    out.glyph = p.extra.x;
    out.radius_px = radius * g.viewport.z;
    return out;
}

static float heart_sd(float2 p) {
    p.x = abs(p.x);
    p.y += 0.6;
    if (p.y + p.x > 1.0) return length(p - float2(0.25, 0.75)) - sqrt(2.0) / 4.0;
    float a = dot(p - float2(0.0, 1.0), p - float2(0.0, 1.0));
    float2 b = p - 0.5 * max(p.x + p.y, 0.0);
    return sqrt(min(a, dot(b, b))) * sign(p.x - p.y);
}

// The glyphs a proud bubble holds (uniforms::glyph numbers them), as signed
// distances in the bubble's -1..1 space.
static float glyph_sd(float2 q, int glyph) {
    if (glyph == 1) {
        // "!"
        return min(seg_dist(q, float2(0.0, 0.42), float2(0.0, -0.08)) - 0.09,
                   length(q - float2(0.0, -0.36)) - 0.1);
    }
    if (glyph == 2) {
        // "?": a hook (an arc from the upper left round to the bottom,
        // round capped) over a dot.
        float2 h = q - float2(0.0, 0.18);
        float a = atan2(h.y, h.x);
        float r = 0.22;
        float arc = (a > -PI * 0.5 && a < 2.7) ? abs(length(h) - r) : 1e3;
        arc = min(arc, length(h - r * float2(cos(2.7), sin(2.7))));
        float stem = seg_dist(q, float2(0.0, 0.18 - r), float2(0.0, -0.1));
        float hook = min(arc, stem) - 0.075;
        return min(hook, length(q - float2(0.0, -0.38)) - 0.095);
    }
    if (glyph == 3) {
        return heart_sd((q - float2(0.0, 0.05)) / 0.5) * 0.5;
    }
    if (glyph == 4) {
        // A check mark.
        return min(seg_dist(q, float2(-0.36, 0.02), float2(-0.1, -0.26)),
                   seg_dist(q, float2(-0.1, -0.26), float2(0.38, 0.3))) - 0.085;
    }
    if (glyph == 5) {
        // A round five-point star.
        float a = atan2(q.x, q.y);
        float k = 2.0 * PI / 5.0;
        float m = fmod(a + PI + k * 0.5, k) - k * 0.5;
        float r = mix(0.22, 0.5, pow(cos(m * 2.5), 3.0));
        return (length(q) - r) * 0.8;
    }
    if (glyph == 6) {
        return min(seg_dist(q, float2(-0.34, 0.0), float2(0.34, 0.0)),
                   seg_dist(q, float2(0.0, -0.34), float2(0.0, 0.34))) - 0.09;
    }
    if (glyph == 7) {
        // Three dots.
        float2 d = float2(abs(q.x), q.y);
        return min(length(d) - 0.1, length(d - float2(0.32, 0.0)) - 0.1);
    }
    return 1e3;
}

// A soap bubble: clear in the middle, iridescent toward its rim.
static float4 bubble(float2 q, float aa, float seed, float time, float strength, constant Globals& g) {
    float r = length(q);
    float inside = cover(r - 1.0, aa);
    if (inside <= 0.0) return float4(0.0);
    float z = sqrt(max(1.0 - r * r, 0.0));
    float nv = z;
    float t = 380.0 + 220.0 * fbm(q * 1.3 + seed * 17.0 + float2(time * 0.2, 0.0), 3);
    float3 refl = thin_film(t, nv);
    refl = saturate((refl - 0.5) * 1.6 + 0.5);
    float3 color = mix(SOAP, refl, 0.75);
    if (g.look.x > 0.5) {
        // A stone blows no soap: a bubble of its crystals' light.
        color = mix(CREAM, g.loop_c.rgb, 0.55 + 0.25 * (1.0 - nv));
    }
    float alpha = (0.08 + mix(0.0, 0.75, pow(1.0 - nv, 1.8))) * strength;
    alpha += 0.3 * strength * cover(abs(r - 0.93) - max(0.04, aa), aa);
    return float4(color, saturate(alpha) * inside);
}

static float4 over(float4 under, float3 color, float alpha) {
    alpha = saturate(alpha);
    return float4(mix(under.rgb, color, alpha / max(1.0 - (1.0 - alpha) * (1.0 - under.a), 1e-4)),
                  1.0 - (1.0 - alpha) * (1.0 - under.a));
}

// A furry kind's particles (docs/tiggy.md): its z a bold cream letter
// edged in its stripes' colour; a sparkle a warm gold star with a cream
// heart; its chat and proud bubbles cream comic bubbles, their glyphs in
// its stripes' colour; its dust tufts of its fur. Each reads on a light
// and a dark desktop alike.
static float4 fur_particle(Sprite in, int kind, float2 q, float aa, constant Globals& g) {
    float3 ink = mix(g.freckle.rgb, INK, 0.35);
    float fade = 1.0 - smoothstep(0.8, 1.0, in.progress);
    if (kind == 1) {
        // "z", a little tilted, swaying in as it rises.
        float t = 0.18 * sin(in.age * 2.4 + in.seed * 6.0);
        float2 r = float2(cos(t) * q.x - sin(t) * q.y, sin(t) * q.x + cos(t) * q.y);
        float zd = min(min(seg_dist(r, float2(-0.42, 0.40), float2(0.40, 0.40)),
                           seg_dist(r, float2(0.40, 0.40), float2(-0.40, -0.40))),
                       seg_dist(r, float2(-0.40, -0.40), float2(0.44, -0.40)));
        float stroke = max(0.13, 1.2 / max(in.radius_px, 0.5));
        float body = cover(zd - stroke, aa);
        float rim = cover(zd - stroke - max(0.09, 1.3 / max(in.radius_px, 0.5)), aa);
        if (rim <= 0.0) discard_fragment();
        float alpha = rim * fade * smoothstep(0.0, 0.08, in.progress);
        float3 color = mix(ink, CREAM, body);
        return float4(tonemap(color) * alpha, alpha);
    }
    if (kind == 2) {
        // A gold star, its heart cream, a deeper edge.
        float2 a = abs(q / 0.95);
        float f = pow(a.x, 0.6) + pow(a.y, 0.6) - 1.0;
        float w = max(fwidth(f), 1e-4);
        float alpha = saturate(0.5 - f / w);
        if (alpha <= 0.0) discard_fragment();
        float3 gold = float3(1.0, 0.62, 0.16);
        float3 color = mix(gold * 0.8, CREAM, smoothstep(0.55, 0.05, length(q)));
        return float4(tonemap(color) * alpha, alpha);
    }
    if (kind == 5 || kind == 6) {
        // A comic bubble: cream, an edge of its stripes' colour.
        float r = length(q);
        float edge_w = max(0.07, 1.4 / max(in.radius_px, 0.5));
        float inside = cover(r - 1.0, aa);
        if (inside <= 0.0) discard_fragment();
        float3 color = mix(ink, CREAM, cover(r - (1.0 - edge_w), aa));
        // A small highlight up left.
        color = mix(color, float3(1.0), cover(length(q - float2(-0.42, 0.42)) - 0.12, aa) * 0.7);
        if (kind == 6 && in.glyph > 0.5) {
            color = mix(color, ink, cover(glyph_sd(q, int(in.glyph + 0.5)), aa));
        }
        float grow = smoothstep(0.0, 0.12, in.age);
        float alpha = inside * 0.96 * fade * grow;
        return float4(tonemap(color) * alpha, alpha);
    }
    // A tuft of fur: a little fluffy clump, three soft lobes and a wisp
    // trailing off it, turning as it flutters, lit from above, thinning
    // out at the end.
    float spin = in.seed * 6.2832 + in.age * (1.5 + 2.5 * in.seed) * (in.seed > 0.5 ? 1.0 : -1.0);
    float2 r = float2(cos(spin) * q.x - sin(spin) * q.y, sin(spin) * q.x + cos(spin) * q.y);
    float soft = max(aa * 1.5, 0.1);
    float d = 1e3;
    for (int i = 0; i < 3; i++) {
        float a = in.seed * 11.0 + float(i) * 2.2;
        float2 c = float2(0.2 * cos(a), 0.16 * sin(a));
        d = min(d, length(r - c) - (0.36 - 0.06 * float(i)));
    }
    // The wisp: a tapering curl off one side.
    float along = saturate((r.x - 0.2) / 0.6);
    float wisp = max(abs(r.y - 0.18 * along * along) - mix(0.16, 0.02, along), abs(r.x - 0.5) - 0.3);
    d = min(d, wisp);
    float alpha = cover(d, soft);
    // A fluffy edge: the outline breaks up a little.
    float ang = atan2(r.y, r.x);
    alpha *= 1.0 - 0.35 * smoothstep(-0.12, 0.0, d) * (0.5 + 0.5 * sin(ang * 9.0 + in.seed * 20.0));
    alpha *= smoothstep(0.0, 0.05, in.progress) * (1.0 - smoothstep(0.55, 1.0, in.progress));
    if (alpha <= 0.0) discard_fragment();
    // Mostly its fur, now and then a tuft of its cream.
    float3 fur = in.seed > 0.7 ? g.lining.rgb : g.body.rgb;
    float lit = 0.7 + 0.4 * smoothstep(-0.7, 0.6, q.y);
    float3 color = fur * lit * (g.misc.y > 0.5 ? 0.9 : 1.0);
    alpha *= 0.95;
    return float4(tonemap(color) * alpha, alpha);
}

// A note's signed distance (q in the sprite, about -1..1): `two` a pair
// beamed (glyph 9), else one with a flag (8).
static float note_sd(float2 q, bool two) {
    float2 tilt = float2(cos(-0.35), sin(-0.35));
    float2x2 rot = float2x2(tilt.x, tilt.y, -tilt.y, tilt.x);
    if (two) {
        float h1 = ellipse_sd(rot * (q - float2(-0.42, -0.52)), float2(0.27, 0.19));
        float h2 = ellipse_sd(rot * (q - float2(0.38, -0.36)), float2(0.27, 0.19));
        float s1 = seg_dist(q, float2(-0.18, -0.48), float2(-0.18, 0.56)) - 0.075;
        float s2 = seg_dist(q, float2(0.62, -0.32), float2(0.62, 0.72)) - 0.075;
        float beam = seg_dist(q, float2(-0.18, 0.56), float2(0.62, 0.72)) - 0.12;
        return min(min(min(h1, h2), min(s1, s2)), beam);
    }
    float head = ellipse_sd(rot * (q - float2(-0.16, -0.50)), float2(0.31, 0.22));
    float stem = seg_dist(q, float2(0.12, -0.44), float2(0.12, 0.78)) - 0.08;
    float flag = min(seg_dist(q, float2(0.12, 0.78), float2(0.44, 0.48)),
                     seg_dist(q, float2(0.44, 0.48), float2(0.40, 0.16))) - 0.075;
    return min(min(head, stem), flag);
}

// A fruity kind's particles (docs/melow.md): its notes a dark tone of its
// stem edged in cream, its drops juice of its blush's colour, its z a
// bold cream letter edged in that dark tone. Each reads on a light and a
// dark desktop alike.
static float4 fruit_particle(Sprite in, int kind, float2 q, float aa, constant Globals& g) {
    float3 ink = mix(g.loop_c.rgb, INK, 0.45);
    if (kind == 2) {
        float sway = 0.15 * sin(in.age * 4.0 + in.seed * 6.0);
        float2 r = float2(cos(sway) * q.x - sin(sway) * q.y, sin(sway) * q.x + cos(sway) * q.y);
        float d = note_sd(r, in.glyph > 8.5);
        float edge = max(0.1, 1.4 / max(in.radius_px, 0.5));
        float body = cover(d, aa);
        float rim = cover(d - edge, aa);
        float alpha = rim * smoothstep(0.0, 0.08, in.progress) * (1.0 - smoothstep(0.65, 1.0, in.progress));
        if (alpha <= 0.0) discard_fragment();
        float3 color = mix(CREAM, ink, body);
        return float4(tonemap(color) * alpha, alpha);
    }
    if (kind == 1) {
        float t = 0.18 * sin(in.age * 2.4 + in.seed * 6.0);
        float2 r = float2(cos(t) * q.x - sin(t) * q.y, sin(t) * q.x + cos(t) * q.y);
        float zd = min(min(seg_dist(r, float2(-0.42, 0.40), float2(0.40, 0.40)),
                           seg_dist(r, float2(0.40, 0.40), float2(-0.40, -0.40))),
                       seg_dist(r, float2(-0.40, -0.40), float2(0.44, -0.40)));
        float stroke = max(0.13, 1.2 / max(in.radius_px, 0.5));
        float body = cover(zd - stroke, aa);
        float rim = cover(zd - stroke - max(0.09, 1.3 / max(in.radius_px, 0.5)), aa);
        if (rim <= 0.0) discard_fragment();
        float fade = 1.0 - smoothstep(0.8, 1.0, in.progress);
        float alpha = rim * fade * smoothstep(0.0, 0.08, in.progress);
        float3 color = mix(ink, CREAM, body);
        return float4(tonemap(color) * alpha, alpha);
    }
    // A drop of juice: its blush's colour made juicier (richer, deeper),
    // see-through in its middle and darker at its rim, glossy.
    float r = length(q * float2(1.0, 0.92));
    float inside = cover(r - 1.0, aa);
    if (inside <= 0.0) discard_fragment();
    float z = sqrt(max(1.0 - r * r, 0.0));
    float3 c = g.cheek.rgb;
    float l = dot(c, float3(0.3, 0.59, 0.11));
    c = max(float3(0.0), l + (c - l) * 2.2) * 0.8;
    float3 juice = c * (0.55 + 0.45 * z) * (0.8 + 0.3 * smoothstep(-0.8, 0.6, -q.y));
    float hl = cover(length(q - float2(-0.32, 0.36)) - 0.24, aa);
    float3 color = mix(juice, float3(1.0), 0.9 * hl);
    float body = mix(0.95, 0.6, z);
    float alpha = max(body, hl) * inside * (1.0 - smoothstep(0.7, 1.0, in.progress));
    return float4(tonemap(color) * alpha, alpha);
}

// A potted plant's particles (docs/sprig.md): its z a bold cream letter
// edged in a deep tone of its leaves; a sparkle a cream star with a heart
// of pollen; its drops water, clear in their middle; its dust (by glyph,
// `render::particles`) a puff of pollen motes, a crumb of soil, a
// dandelion seed, a petal tumbling. Each reads on a light and a dark
// desktop alike.
static float4 plant_particle(Sprite in, int kind, float2 q, float aa, constant Globals& g) {
    float3 ink = mix(g.agate.rgb, INK, 0.55);
    if (kind == 1) {
        float t = 0.18 * sin(in.age * 2.4 + in.seed * 6.0);
        float2 r = float2(cos(t) * q.x - sin(t) * q.y, sin(t) * q.x + cos(t) * q.y);
        float zd = min(min(seg_dist(r, float2(-0.42, 0.40), float2(0.40, 0.40)),
                           seg_dist(r, float2(0.40, 0.40), float2(-0.40, -0.40))),
                       seg_dist(r, float2(-0.40, -0.40), float2(0.44, -0.40)));
        float stroke = max(0.13, 1.2 / max(in.radius_px, 0.5));
        float body = cover(zd - stroke, aa);
        float rim = cover(zd - stroke - max(0.09, 1.3 / max(in.radius_px, 0.5)), aa);
        if (rim <= 0.0) discard_fragment();
        float fade = 1.0 - smoothstep(0.8, 1.0, in.progress);
        float alpha = rim * fade * smoothstep(0.0, 0.08, in.progress);
        float3 color = mix(ink, CREAM, body);
        return float4(tonemap(color) * alpha, alpha);
    }
    if (kind == 2) {
        // A cream star, its heart a touch of pollen.
        float2 a = abs(q / 0.95);
        float f = pow(a.x, 0.6) + pow(a.y, 0.6) - 1.0;
        float w = max(fwidth(f), 1e-4);
        float alpha = saturate(0.5 - f / w);
        if (alpha <= 0.0) discard_fragment();
        float3 color = mix(CREAM, mix(g.pollen.rgb, CREAM, 0.3), smoothstep(0.5, 0.05, length(q)));
        return float4(tonemap(color) * alpha, alpha);
    }
    if (kind == 3) {
        // A drop of water: clear in its middle, its edge a deeper tone of
        // the water, a bright glint up left.
        float r = length(q * float2(1.0, 0.9));
        float inside = cover(r - 1.0, aa);
        if (inside <= 0.0) discard_fragment();
        float z = sqrt(max(1.0 - r * r, 0.0));
        float3 water = g.water.rgb;
        float3 edge = water * 0.45;
        float3 color = mix(edge, mix(water, CREAM, 0.12), smoothstep(0.1, 0.8, z));
        color *= 0.85 + 0.25 * smoothstep(-0.8, 0.6, -q.y);
        float hl = cover(length(q - float2(-0.3, 0.34)) - 0.24, aa);
        color = mix(color, float3(1.0), 0.95 * hl);
        float alpha = max(mix(0.95, 0.7, z), hl) * inside * (1.0 - smoothstep(0.7, 1.0, in.progress));
        return float4(tonemap(color) * alpha, alpha);
    }
    int bit = int(in.glyph + 0.5);
    bool dark = g.misc.y > 0.5;
    if (bit == 11) {
        // Pollen: a little cloud of golden dust, motes of a few sizes with
        // soft edges, a deeper gold on a light desktop so it reads there,
        // thinning out as it floats.
        float alpha = 0.0;
        float inner = 0.0;
        for (int i = 0; i < 8; i++) {
            float a = in.seed * 37.0 + float(i) * 2.4;
            float rr = 0.08 + 0.62 * fract(in.seed * 13.0 + float(i) * 0.37);
            float2 c = float2(cos(a), sin(a)) * rr;
            float rad = 0.08 + 0.12 * fract(in.seed * 7.0 + float(i) * 0.61);
            float dd = length(q - c);
            alpha = max(alpha, smoothstep(rad, rad * 0.35, dd));
            inner = max(inner, smoothstep(rad * 0.75, rad * 0.2, dd));
        }
        alpha *= smoothstep(0.0, 0.06, in.progress) * (1.0 - smoothstep(0.45, 1.0, in.progress));
        if (alpha <= 0.0) discard_fragment();
        // Bright gold at their hearts, a deeper gold round them.
        float3 deep = g.pollen.rgb * float3(0.92, 0.62, 0.16);
        float3 color = mix(dark ? g.pollen.rgb : deep, min(g.pollen.rgb * 1.08, 1.0), inner);
        return float4(tonemap(color) * alpha, alpha);
    }
    if (bit == 12) {
        // A crumb of soil: a little lumpy clod, lit from above.
        float d = 1e3;
        for (int i = 0; i < 3; i++) {
            float a = in.seed * 19.0 + float(i) * 2.1;
            float2 c = float2(cos(a) * 0.2, sin(a) * 0.15);
            d = min(d, length(q - c) - (0.5 - 0.08 * float(i)));
        }
        float alpha = cover(d, aa) * (1.0 - smoothstep(0.75, 1.0, in.progress));
        if (alpha <= 0.0) discard_fragment();
        float lit = 0.7 + 0.5 * smoothstep(-0.6, 0.6, q.y - 0.3 * q.x);
        float3 color = g.crumb.rgb * lit * (0.9 + 0.2 * value_noise(q * 4.0 + in.seed * 9.0));
        // A lighter rim on the dark desktop, so it reads there too.
        if (dark) color = mix(color, g.crumb.rgb * 2.0 + 0.03, 0.5 * smoothstep(-0.12, 0.0, d));
        return float4(tonemap(color) * alpha, alpha);
    }
    if (bit == 13) {
        // A dandelion seed: a fan of fine white hairs over a thin stalk
        // and its little seed, swaying as it drifts.
        float sw = 0.25 * sin(in.age * 3.0 + in.seed * 6.0);
        float2 r = float2(cos(sw) * q.x - sin(sw) * q.y, sin(sw) * q.x + cos(sw) * q.y);
        float2 top = float2(0.0, 0.2);
        float lw = max(0.035, 0.8 / max(in.radius_px, 0.5));
        float hairs = 1e3;
        for (int i = 0; i < 7; i++) {
            float a = mix(0.35, PI - 0.35, float(i) / 6.0);
            hairs = min(hairs, seg_dist(r, top, top + float2(cos(a), sin(a)) * 0.62));
        }
        float stalk = seg_dist(r, top, float2(0.0, -0.55));
        float seed = ellipse_sd(r - float2(0.0, -0.68), float2(0.07, 0.14));
        float d = min(min(hairs, stalk) - lw, seed);
        float alpha = cover(d, aa) * smoothstep(0.0, 0.05, in.progress) * (1.0 - smoothstep(0.7, 1.0, in.progress));
        if (alpha <= 0.0) discard_fragment();
        float3 color = mix(CREAM, float3(0.55, 0.48, 0.38), smoothstep(0.1, -0.2, r.y));
        if (!dark) color *= 0.88;
        return float4(tonemap(color) * alpha, alpha);
    }
    // A petal tumbling down: an oval of its petals' colour, deeper at its
    // base, turning and flipping.
    float spin = in.seed * 6.2832 + in.age * (2.0 + 2.0 * in.seed) * (in.seed > 0.5 ? 1.0 : -1.0);
    float2 r = float2(cos(spin) * q.x - sin(spin) * q.y, sin(spin) * q.x + cos(spin) * q.y);
    float flip = 0.45 + 0.55 * abs(cos(in.age * 3.2 + in.seed * 5.0));
    float d = ellipse_sd(r, float2(0.42 * flip, 0.8));
    float alpha = cover(d, aa * 1.2) * smoothstep(0.0, 0.05, in.progress) * (1.0 - smoothstep(0.6, 1.0, in.progress));
    if (alpha <= 0.0) discard_fragment();
    float3 petal = g.bowl.rgb;
    float3 color = mix(mix(petal, g.heart.rgb, 0.4) * 0.85, petal, smoothstep(-0.7, 0.3, r.y));
    color *= mix(0.82, 1.0, flip);
    // A deeper rim, so a pale petal reads on a light desktop.
    color = mix(color, petal * 0.7, (1.0 - cover(d + 0.12, aa)) * (dark ? 0.1 : 0.45));
    return float4(tonemap(color) * alpha, alpha);
}

fragment float4 particle_fragment(Sprite in [[stage_in]], constant Globals& g [[buffer(0)]]) {
    int kind = int(in.kind + 0.5);
    float2 q = in.q;
    float aa = 1.5 / max(in.radius_px, 0.5);
    float r = length(q);
    float time = g.misc.x;
    float mirror = 1.0;
    float4 c = float4(0.0);
    bool mineral = g.look.x > 0.5;
    bool furry = g.fur.x > 0.5;

    // Its dust is tufts of its fur, but for the floor's own (glyph 10: a skid).
    bool ground = kind == 8 && in.glyph > 9.5;
    if (furry && !ground && (kind == 1 || kind == 2 || kind == 5 || kind == 6 || kind == 8)) {
        return fur_particle(in, kind, q, aa, g);
    }
    bool potted = g.plant.x > 0.5;
    if (potted && (kind == 1 || kind == 2 || kind == 3 || (kind == 8 && in.glyph > 10.5))) {
        return plant_particle(in, kind, q, aa, g);
    }
    bool fruity = g.fruit.x > 0.5;
    if (fruity && ((kind == 2 && in.glyph > 7.5) || kind == 1 || kind == 3)) {
        return fruit_particle(in, kind, q, aa, g);
    }
    if ((mineral || furry || fruity || potted) && kind == 0) {
        // A stone has no soap: petted, little hearts rise, its blush's
        // colour, a light edge so they read on any desktop.
        float h = heart_sd((q - float2(0.0, 0.08)) / 0.78) * 0.78;
        float inside = cover(h, aa);
        if (inside <= 0.0) discard_fragment();
        float fade = smoothstep(0.0, 0.1, in.progress) * (1.0 - smoothstep(0.7, 1.0, in.progress));
        float3 color = mix(g.cheek.rgb, CREAM, 0.15 + 0.35 * smoothstep(-0.3, 0.5, q.y - q.x * 0.3));
        // A deeper rim, so a pale heart reads on a light desktop.
        color = mix(color, g.cheek.rgb * 0.7, (1.0 - cover(h + 0.09, aa)) * 0.6);
        float alpha = inside * 0.92 * fade;
        return float4(tonemap(color) * alpha, alpha);
    }
    if (mineral && kind == 3) {
        // A chip of light off the crystals, not a drop.
        float2 a = abs(q);
        float d = (a.x + a.y) - 0.8;
        float alpha = cover(d, aa) * (1.0 - smoothstep(0.6, 1.0, in.progress));
        if (alpha <= 0.0) discard_fragment();
        float3 color = mix(g.loop_c.rgb, CREAM, 0.5 * smoothstep(0.2, -0.4, q.x + q.y));
        return float4(tonemap(color) * alpha, alpha);
    }

    if (kind == 0 || kind == 1 || kind == 5 || kind == 6) {
        // Petting bubbles a little denser: over a light desktop they vanished.
        float strength = kind == 0 ? 1.45 : 1.0;
        c = bubble(q, aa, in.seed, time + in.seed * 10.0, strength, g);
        if (c.a <= 0.0) discard_fragment();
        float fade = 1.0 - smoothstep(0.85, 1.0, in.progress);
        float2 hl = q * float2(mirror, 1.0) - float2(-0.38, 0.40);
        if (kind == 0) {
            // Petting: a heart-shaped highlight, cheek pink.
            float h = heart_sd(hl / 0.26 * float2(1.0, 1.0)) * 0.26;
            c = over(c, mix(CREAM, g.cheek.rgb, 0.55), cover(h, aa) * 0.95);
        } else {
            c = over(c, CREAM, cover(length(hl * float2(1.0, 0.8)) - 0.2, aa) * 0.9);
        }
        c = over(c, CREAM, cover(length(q - float2(0.38, -0.40)) - 0.07, aa) * 0.8);
        if (kind == 1) {
            // A soft Night Violet "z" inside.
            float zd = min(min(seg_dist(q, float2(-0.32, 0.30), float2(0.30, 0.30)),
                               seg_dist(q, float2(0.30, 0.30), float2(-0.30, -0.30))),
                           seg_dist(q, float2(-0.30, -0.30), float2(0.32, -0.30)));
            // A bold stroke, never under 1.5 px: readable at 1x.
            float zw = max(0.17, 1.5 / max(in.radius_px, 0.5));
            float3 ink = mineral ? g.lining.rgb * 0.5 : g.freckle.rgb * 0.8;
            c = over(c, ink, cover(zd - zw, aa) * 0.92);
        }
        if (kind == 6 && in.glyph > 0.5) {
            float3 ink = mineral ? g.lining.rgb * 0.5 : g.freckle.rgb;
            c = over(c, ink, cover(glyph_sd(q, int(in.glyph + 0.5)), aa) * 0.9);
        }
        c.a *= fade;
        float3 color = tonemap(c.rgb);
        return float4(color * c.a, c.a);
    }
    if (kind == 2) {
        // Sparkle: a flat 4-point star, cream, opaque.
        float2 a = abs(q / 0.95);
        float f = pow(a.x, 0.6) + pow(a.y, 0.6) - 1.0;
        float w = max(fwidth(f), 1e-4);
        float alpha = saturate(0.5 - f / w);
        if (alpha <= 0.0) discard_fragment();
        if (mineral) {
            // Off the crystals: their light, a white heart.
            float3 color = mix(g.loop_c.rgb, CREAM, smoothstep(0.55, 0.0, length(q)));
            return float4(tonemap(color) * alpha, alpha);
        }
        return float4(CREAM * alpha, alpha);
    }
    if (kind == 3) {
        // Droplet: a small film-coloured drop.
        float inside = cover(r - 1.0, aa);
        if (inside <= 0.0) discard_fragment();
        float z = sqrt(max(1.0 - r * r, 0.0));
        float3 refl = thin_film(420.0 + 120.0 * in.seed, z);
        float3 color = mix(SOAP, refl, 0.5) * (0.75 + 0.25 * z);
        float alpha = 0.75 * inside * (1.0 - smoothstep(0.7, 1.0, in.progress));
        float hl = cover(length(q - float2(-0.3, 0.35)) - 0.28, aa);
        color = mix(color, float3(1.0), hl);
        color = tonemap(color);
        return float4(color * alpha, alpha);
    }
    if (kind == 4) {
        // Pop ring: a thin ring opening out, white at 60%.
        float k = in.progress;
        float ring_r = mix(0.15, 1.0, sqrt(k));
        float width = max(0.06, aa);
        float alpha = cover(abs(r - ring_r) - width, aa) * 0.6 * (1.0 - k);
        if (alpha <= 0.0) discard_fragment();
        return float4(float3(1.0) * alpha, alpha);
    }
    if (kind == 8) {
        // Dust: a lumpy puff of the stone's dust, lit from above, thinning
        // as it swells and settles. A light dust on a light desktop shows
        // by its shaded underside, so it is denser there.
        // Three soft blobs, a little cumulus, flatter than tall.
        float2 qa = q * float2(0.85, 1.15);
        float s1 = in.seed * 6.2832;
        float edge = 0.0;
        for (int i = 0; i < 3; i++) {
            float a = s1 + float(i) * 2.1;
            float2 c = float2(cos(a) * 0.32, sin(a) * 0.18 - 0.05);
            float rb = 0.62 - 0.08 * float(i);
            edge = max(edge, smoothstep(rb, rb * 0.35, length(qa - c)));
        }
        float grain = value_noise(q * 3.5 + in.seed * 31.0);
        bool dark = g.misc.y > 0.5;
        // Dense as it bursts out, thinning as it swells.
        float dense = (dark ? 0.5 : 0.58) * (1.0 - 0.45 * in.progress);
        float alpha = edge * dense * (0.75 + 0.25 * grain) * smoothstep(0.0, 0.06, in.progress)
            * (1.0 - smoothstep(0.35, 1.0, in.progress));
        if (alpha <= 0.0) discard_fragment();
        float lit = 0.7 + 0.3 * smoothstep(-0.8, 0.7, q.y - 0.3 * q.x);
        float3 dust = g.dust.rgb * (dark ? lit : lit * 0.95);
        return float4(tonemap(dust) * alpha, alpha);
    }
    if (kind == 9) {
        // A mineral's halo: its crystals' light on the air round them,
        // soft, never a disc; `progress` is its strength. The gaussian is
        // eased to exactly nothing at the sprite's edge (no circle where a
        // threshold would cut it); the encode dithers what is left.
        float fall = exp(-r * r * 3.2) * smoothstep(1.25, 0.9, r);
        float alpha = fall * in.progress * (g.misc.y > 0.5 ? 0.5 : 0.38);
        if (alpha <= 0.0) discard_fragment();
        float3 glow = tonemap(mix(g.lining.rgb, g.loop_c.rgb, 0.6));
        return float4(glow * alpha, alpha);
    }
    // Foam: an opaque soft clump with a film shell.
    float inside = cover(r - 1.0, aa);
    if (inside <= 0.0) discard_fragment();
    float z = sqrt(max(1.0 - r * r, 0.0));
    float3 n = float3(q, z);
    float lit = 0.62 + 0.38 * saturate((dot(n, g.key_dir.xyz) + 0.45) / 1.45);
    float3 foam = float3(0.905, 0.930, 1.0) * lit;
    float shell = pow(1.0 - z, 3.0);
    foam = mix(foam, thin_film(400.0 + 150.0 * in.seed, z), 0.35 * shell);
    foam = tonemap(foam);
    return float4(foam * inside, inside);
}

// ---------------------------------------------------------------- encode

vertex Flat composite_vertex(uint vid [[vertex_id]]) {
    float2 corner = float2(float((vid << 1) & 2u), float(vid & 2u));
    Flat out;
    out.position = float4(corner * 2.0 - 1.0, 0.0, 1.0);
    out.q = corner;
    out.win = corner;
    return out;
}

// Linear premultiplied in, sRGB premultiplied out (straight colour encoded,
// then multiplied by alpha: what the window server blends). Fully empty
// pixels stay exactly zero. Light added without covering (the soap film's
// reflections: colour above alpha) becomes a cover of that brightness, the
// one way a window can show it.
fragment float4 composite_fragment(Flat in [[stage_in]], texture2d<float> image [[texture(0)]]) {
    float4 c = image.read(uint2(in.position.xy));
    float3 rgb = max(c.rgb, 0.0);
    float a = max(saturate(c.a), saturate(max(rgb.r, max(rgb.g, rgb.b))));
    if (a <= 1.0 / 1024.0) return float4(0.0);
    float3 straight = saturate(rgb / a);
    float3 encoded = linear_to_srgb(straight);
    // A touch of dither against banding in the soft shadow and film, and
    // in the cover of what is see-through (a halo's falloff over a light
    // desktop steps in 8-bit alpha otherwise); what is opaque stays so.
    float noise = hash12(in.position.xy) - 0.5;
    encoded += noise / 255.0;
    if (a < 254.0 / 255.0) {
        float n2 = hash12(in.position.xy + float2(17.31, 5.17)) - 0.5;
        a = clamp(a + n2 / 255.0, 1.0 / 1024.0, 1.0);
    }
    return float4(saturate(encoded) * a, a);
}
