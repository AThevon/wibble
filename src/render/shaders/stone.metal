// A mineral kind's materials (docs/caillou.md, src/render/look.rs): the
// stone shell and its clay limbs, and the faceted crystals. The same light
// rig, ramp, edge and tonemap as the jelly (`shade_jelly`, with nothing to
// see through), so both belong to the same app.

// The colours a mineral point wears, and its agate and bowl, the recolor
// sweeping out from the geode.
struct Mineral {
    Pal p;
    float3 agate;
    float3 bowl;
};

static Mineral mineral_at(constant Globals& g, float d) {
    Mineral m;
    m.p = palette_at(g, d);
    m.agate = g.agate.rgb;
    m.bowl = g.bowl.rgb;
    if (g.recolor.y > 0.5) {
        float w = 1.0 - smoothstep(g.recolor.x - 0.08, g.recolor.x, d);
        m.agate = mix(g.old_agate.rgb, m.agate, w);
        m.bowl = mix(g.old_bowl.rgb, m.bowl, w);
    }
    return m;
}

// How lit crystal `id` is (-1: all of them, as the stone sees their light);
// `seed` puts each out of step with the others.
static float crystal_level(float id, float seed, constant Globals& g) {
    float t = g.misc.x;
    float level = g.crystal.x;
    if (g.fx.z >= 0.0 && id >= 0.0) {
        // The chase (ctrl_fx.y 1.x): a bright head running round the ids.
        float along = fract(id / 12.0 - g.fx.z);
        float head = pow(1.0 - along, 6.0) + 0.5 * pow(1.0 - along, 2.0);
        level = g.fx.y * (0.25 + 0.75 * saturate(head));
    }
    // Asleep: a slow swell, each crystal a little out of step.
    level *= 1.0 + 0.3 * g.look.y * sin(t * 1.25 + seed * 2.3);
    // Panic: a nervous jitter, smooth noise at about 9 Hz, never quite off.
    float n = value_noise(float2(t * 10.0, seed * 17.0 + 3.0));
    level *= 1.0 - 0.8 * g.crystal.y * smoothstep(0.2, 0.85, n);
    level = max(level, g.crystal.w);
    return level * (1.0 - 0.6 * g.geode.w);
}

fragment float4 stone_fragment(VOut in [[stage_in]],
                               bool front [[front_facing]],
                               constant Globals& g [[buffer(0)]],
                               constant DrawInfo& info [[buffer(1)]],
                               texture2d<float> mask [[texture(0)]],
                               sampler smooth [[sampler(0)]]) {
    int kind = int(info.material.x + 0.5);
    float3 N = normalize(in.normal);
    if (!front) N = -N;
    // Derivatives before any branch.
    float2 mouth_uv = float2(in.uv1.x, 1.0 - in.uv1.y);
    float2 mouth_aa = fwidth(mouth_uv);
    float4 m = mask.sample(smooth, in.uv0);
    float band_w = 2.0 * fwidth(m.r);
    float3 q = in.rest_pos * 11.0;
    float mottle = 0.6 * value_noise(q.xy + q.z * 0.7) + 0.4 * value_noise(q.zy * 2.3 + 5.1);
    // The agate's fine bands round the geode.
    float rd = distance(in.rest_pos, g.geode.xyz) * 380.0 + 2.5 * mottle;
    float fine = saturate(1.6 - 1.2 * fwidth(rd));

    Mineral mn = mineral_at(g, geode_distance(in.rest_pos, g));
    Pal p = mn.p;

    Jelly s;
    s.N = N;
    s.Nd = N;
    // Creases and the joints keep their shade: a stone is lit, not glowing.
    s.ao = mix(1.0, in.color.r, 0.75);
    s.thickness = 0.0;
    s.sheen = 0.0;
    s.trans = 0.0;
    // A river pebble: matte, faintly polished (its sheen is added below,
    // broad and soft: the jelly's crisp coat would read as candy).
    s.clearcoat = 0.08;
    s.rough = 0.62;
    s.spec = 0.75;
    float polish = 1.0;
    s.albedo = p.body;
    s.rim = p.rim;
    float3 emissive = float3(0.0);

    if (kind == 1) {
        // The arms and legs, a matte clay.
        s.albedo = p.feet * (0.96 + 0.08 * mottle);
        // Their own soft edge: the clay darkens where it turns away, so a
        // mitten over the stone of the same family still reads by its
        // outline at desktop size.
        float facing = saturate(N.z);
        s.albedo *= mix(0.6, 1.0, smoothstep(0.08, 0.62, facing));
        s.clearcoat = 0.04;
        s.rough = 0.75;
        polish = 0.5;
    } else if (info.material.z > 0.5) {
        float level = crystal_level(-1.0, 0.0, g);
        // Faint mottling, and the ridges rubbed a touch lighter than the creases.
        s.albedo *= 0.94 + 0.12 * mottle;
        s.albedo *= mix(0.93, 1.05, smoothstep(0.3, 0.85, in.color.g));
        // The speckles (mask B, their strength baked in).
        s.albedo = mix(s.albedo, p.freckle, 0.7 * m.b);
        // The geode's bowl (mask A): dark, lit from inside and by its crystals.
        float bowl = m.a;
        s.albedo = mix(s.albedo, mn.bowl, bowl);
        s.clearcoat *= 1.0 - bowl;
        polish *= 1.0 - bowl;
        // The agate band round the cut (mask R), fine bands round the geode.
        float band = saturate((m.r - 0.5) / max(band_w, 0.25) + 0.5);
        // A little wavy, faded out where they would be finer than a pixel.
        float rings = 0.5 + (smoothstep(-0.35, 0.35, sin(rd)) - 0.5) * fine;
        float3 agate = mix(mn.agate, mix(mn.agate, p.lining, 0.35), rings);
        s.albedo = mix(s.albedo, agate, band);
        s.clearcoat = mix(s.clearcoat, 0.5, band);
        // The blush (mask G).
        s.albedo = mix(s.albedo, p.cheek, 0.7 * g.fx.x * m.g);
        // The crystals' light spills on the stone round the opening.
        float near = in.color.a;
        emissive = p.loop_c * (level * (0.16 * near * near + 0.5 * bowl) + 0.9 * g.fx.w * bowl);
    }
    // A warm stone: its terminator a touch warmer, never coloured.
    s.sss = s.albedo * float3(1.12, 1.0, 0.86);
    s.trans_tint = s.sss;

    if (info.material.w > 0.5 && in.rest_normal.z > 0.2) {
        Ink ink = mouth_decal(mouth_uv, mouth_aa, g);
        s.albedo = mix(s.albedo, ink.color, ink.alpha);
        s.spec *= 1.0 - 0.7 * ink.alpha;
    }

    // The wipe's front: a band 15% lighter.
    s.albedo *= 1.0 + 0.15 * p.band;
    if (g.gaze.w > 0.5) s.clearcoat *= 1.15;

    float3 color = shade_jelly(s, g);
    // The light a stone bounces into its shadow side (no light goes through).
    color += s.albedo * g.sky.rgb * 0.12 * s.ao;
    // Its polish: a broad soft sheen toward the key.
    float3 H = normalize(g.key_dir.xyz + float3(0.0, 0.0, 1.0));
    float nh = saturate(dot(N, H));
    color += g.key_col.rgb * 0.09 * polish * pow(nh, 14.0) * s.ao;
    color = tonemap(color);
    color = min(color + emissive, 1.0);
    return float4(color, 1.0);
}

fragment float4 crystal_fragment(VOut in [[stage_in]],
                                 bool front [[front_facing]],
                                 constant Globals& g [[buffer(0)]]) {
    const float3 V = float3(0.0, 0.0, 1.0);
    float3 N = normalize(in.normal);
    if (!front) N = -N;
    float shade = in.color.r;
    float id = floor(in.color.g * 12.0);
    float along = in.color.b;
    Pal p = mineral_at(g, geode_distance(in.rest_pos, g)).p;
    float t = g.misc.x;
    float dull = g.geode.w;
    bool dark = g.misc.y > 0.5;
    float level = crystal_level(id, id * 0.37 + 0.1, g);

    // Deeper at the foot, clearer toward the point, each facet its own shade.
    float3 body = p.lining * mix(0.4, 1.0, smoothstep(0.0, 0.85, along)) * (0.6 + 0.7 * shade);
    body = mix(body, float3(luma(body)), 0.4 * dull);
    float3 L = g.key_dir.xyz;
    float wrap = saturate((dot(N, L) + 0.6) / 1.6);
    float3 color = body * g.key_col.rgb * g.key_dir.w * wrap * 0.7;
    float up = N.y * 0.5 + 0.5;
    color += body * mix(g.ground.rgb * g.ground.w, g.sky.rgb * g.sky.w, up) * 0.8;
    // Light through it, as through a gem: some of its own colour everywhere,
    // more against the back light.
    float through = saturate(dot(-N, g.back_dir.xyz) * 0.5 + 0.5);
    color += body * (0.22 + 0.3 * through * g.back_dir.w);

    // The studio in each facet, mostly at grazing angles, and a crisp
    // highlight on the facets that face the key's mirror direction.
    float nv = saturate(dot(N, V));
    float fres = 0.06 + 0.94 * pow(1.0 - nv, 4.0);
    color += studio(reflect(-V, N), g) * fres * 0.45;
    float nh = saturate(dot(N, normalize(L + V)));
    color += g.key_col.rgb * smoothstep(0.86, 0.93, nh) * (0.7 + 0.6 * shade) * 1.3;
    float nb = saturate(dot(N, normalize(g.back_dir.xyz + V)));
    color += g.back_col.rgb * smoothstep(0.90, 0.96, nb) * 0.5 * g.back_dir.w;

    // The edge, by theme, as the body's.
    float f = pow(1.0 - nv, 3.0);
    if (dark) {
        color += 0.35 * p.loop_c * f;
    } else {
        color += 0.12 * p.rim * f;
    }
    color = tonemap(color);

    // Its own light, from inside, strongest toward the point: lit, the
    // facets even out into one luminous colour (a light desktop cannot go
    // brighter than white); a flash whitens it.
    float3 glow = mix(mix(p.lining * 1.4, p.loop_c, 0.2), CREAM, 0.3 * g.crystal.w);
    float inner = level * (0.55 + 0.45 * along);
    // The facets keep their play of light: lit, not flattened.
    float3 lit = tonemap(glow * (0.65 + 0.6 * shade) * mix(0.8, 1.15, along));
    color = mix(color, max(color, lit), saturate(0.85 * inner));
    float3 emissive = glow * inner * (dark ? 0.35 : 0.12);
    // Twinkle: points of light that come and go over the facets.
    float twinkle = pow(saturate(sin(t * 2.7 + shade * 41.0 + id * 1.7)), 24.0);
    emissive += CREAM * twinkle * g.crystal.z * (0.35 + 0.65 * level) * 0.9;
    color = min(color + emissive * (1.0 - 0.7 * dull), 1.0);
    return float4(color, 1.0);
}
