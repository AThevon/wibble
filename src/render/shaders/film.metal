// The soap film in the porthole (docs/creature.md): thin-film interference over a
// moving thickness field, seen almost clear face on and brighter toward its
// rim, with two soft window reflections fixed in view, its modes and its pop.

static float film_thickness(float2 q, float r, int mode, float time, int octaves) {
    float ang = atan2(q.y, q.x);
    if (mode == 1) {
        // Think: two broad spiral arms turning at 0.1 rev/s.
        float bands = sin(r * 7.0 + ang * 2.0 - time * 2.0 * PI * 0.1 * 2.0);
        return 300.0 + 520.0 * (0.5 + 0.5 * bands) * (0.75 + 0.25 * fbm(q * 1.2, 2));
    }
    if (mode == 3) {
        // Muted: still.
        return 200.0 + 250.0 * fbm(q * 1.5 + 3.0, octaves);
    }
    if (mode == 4) {
        // Glassy: thin and even, close to clear.
        return 130.0 + 30.0 * fbm(q * 2.0, 2);
    }
    // Calm: a few broad pools of thickness turning slowly, gently domain
    // warped so they flow, the film thicker low down as gravity drains it.
    // Low frequencies only: wide sheets of one hue, as on a soap bubble,
    // not veins.
    float swirl = time * 0.10;
    float2 rq = float2x2(cos(swirl), sin(swirl), -sin(swirl), cos(swirl)) * q;
    float2 warp = float2(fbm(rq * 0.55 + float2(0.0, time * 0.035), 2),
                         fbm(rq * 0.55 + float2(5.2, 1.3 - time * 0.03), 2));
    float pools = fbm(rq * 0.6 + warp * 0.9, min(octaves, 3));
    // 200 to 900 nm: thick enough for the second order's real magenta,
    // green and gold bands, not only first-order pastels.
    float spread = saturate((pools - 0.25) / 0.5);
    float t = 200.0 + 600.0 * spread + 100.0 * (0.5 - 0.5 * q.y);
    if (mode == 2) {
        // Sad: gravity drains it toward the bottom.
        t += 200.0 * pow(saturate(0.5 - 0.5 * q.y), 2.0);
    } else if (mode == 6) {
        // Beat: it pulses.
        t *= 1.0 + 0.22 * pow(0.5 + 0.5 * cos(time * 2.0 * PI * 2.0), 4.0);
    }
    return t;
}

fragment float4 film_fragment(VOut in [[stage_in]],
                              bool front [[front_facing]],
                              constant Globals& g [[buffer(0)]]) {
    float coverage = g.film.x;
    if (coverage <= 0.001) discard_fragment();
    float2 uv = in.uv0;
    float2 q = float2(uv.x * 2.0 - 1.0, 1.0 - 2.0 * uv.y);
    float r = length(q);
    float time = g.misc.x;
    int mode = int(g.film.z + 0.5);
    float mirror = g.misc.w;
    float aa = max(length(fwidth(q)), 1e-4);
    int octaves = g.misc.z > 1.5 ? 5 : (g.misc.z > 0.5 ? 4 : 2);

    // It grows from the rim inward.
    float edge = 1.0 - coverage;
    float grown = smoothstep(edge - aa, edge + aa * 2.0, r);
    if (grown <= 0.0) discard_fragment();

    // The pop: a ragged hole opening from its origin over 4 frames.
    float pop_age = g.film.w;
    float pop_line = 0.0;
    if (pop_age >= 0.0) {
        float2 o = g.film2.xy * 2.0 - 1.0;
        o.y = -o.y;
        float2 dq = q - o;
        float ragged = 0.18 * (value_noise(float2(atan2(dq.y, dq.x) * 3.0, 1.7)) - 0.5);
        float reach = pop_age / 0.133 * 2.3;
        float d = length(dq) + ragged - reach;
        if (d < 0.0) discard_fragment();
        pop_line = cover(d - aa * 1.2, aa);
    }

    // The film's shape: the bulge along the hole axis, and a meniscus where
    // it meets the wall.
    float bulge = g.film.y;
    float2 dir = r > 1e-4 ? q / r : float2(0.0);
    float slope = -2.0 * bulge * 0.035 * (1.0 - min(r, 1.0)) / 0.128;
    slope += 0.9 * smoothstep(0.78, 1.0, r);
    float3 n = normalize(float3(-dir * slope, 1.0));
    float3 N = normalize((g.normal_mat * float4(n, 0.0)).xyz);
    float nv = saturate(abs(N.z));

    float t = film_thickness(q, r, mode, time, octaves);
    bool dark = g.misc.y > 0.5;
    // Black film: the top of a draining film thins under 120 nm and stops
    // reflecting at all, a clear cap with a soft, wandering edge.
    float black = 0.0;
    if (mode == 0 || mode == 1 || mode == 6) {
        float wander = 0.07 * sin(time * 0.4 + q.x * 2.7);
        black = smoothstep(0.52, 0.86, q.y + wander);
    }
    float3 refl = thin_film(t, nv);
    refl = saturate((refl - 0.5) * 1.3 + 0.5);
    if (mode == 3) refl = mix(refl, float3(luma(refl)), 0.7);
    float strength = mode == 3 ? 0.55 : (mode == 4 ? 0.15 : 1.0);
    float grazing = pow(1.0 - nv, 2.0);

    // docs/creature.md: almost clear face on, denser toward the rim. Over a light
    // desktop the colour is a light veil of wide clear hues; over a dark one
    // it is light the film reflects, added, never a grey sheet over the
    // window (the review's "washing machine door").
    float3 color;
    float alpha;
    float3 shine;
    if (dark) {
        // Pastel: over black the strong second-order greens and magentas
        // read as oil, a bubble's reflections as light.
        color = mix(SOAP, refl, 0.5);
        alpha = mix(0.03, 0.2, grazing);
        float3 hue = mix(float3(luma(refl)), refl, 0.9) * 0.75 + 0.25;
        shine = hue * (0.16 + 0.34 * grazing) * strength;
    } else {
        // Over a light desktop a film only shows by what it takes away: its
        // bands a little darker than the desk behind, nearly clear face on
        // (docs/creature.md: 0.06), never a milky disc.
        float3 vivid = saturate((refl - luma(refl)) * 1.6 + luma(refl));
        float3 bands = vivid * 0.72;
        color = mix(bands, SOAP, 1.0 - 0.85 * strength);
        alpha = mix(0.12, 0.42, grazing) + 0.08 * strength;
        shine = float3(0.0);
    }
    alpha *= mix(1.0, 0.12, black);
    shine *= 1.0 - black;

    if (mode == 4) {
        alpha *= 0.5;
    }
    if (mode == 5 && g.film2.z > 0.5) {
        color = mix(color, g.flash.rgb, 0.75);
        alpha = max(alpha, 0.5);
    }
    if (mode == 2) {
        // The drip gathering at the bottom.
        float drip = cover(ellipse_sd(q - float2(0.0, -0.9), float2(0.12, 0.16)), aa);
        alpha = mix(alpha, 0.45, drip * 0.7);
    }

    // The growing edge catches light.
    float rim_band = smoothstep(edge + 0.12, edge, r) * step(0.002, edge) * grown;
    alpha += 0.25 * rim_band;
    color = mix(color, float3(1.0), 0.3 * rim_band);
    // A fine bright line where the film meets the wall: it reads as a
    // surface stretched across the hole.
    float lip = cover(abs(r - 0.965) - 0.012, aa) * (dark ? 0.35 : 0.55);

    // The reflections a bubble shows, fixed in view: a crescent of sky
    // along its upper left and a small bright dot low on the right, crisp,
    // purely added light (rectangles read as a rendering bug).
    float2 qv = float2(q.x * mirror, q.y);
    float rv = length(qv);
    float av = atan2(qv.y, qv.x);
    float span = saturate((av - 1.85) / 1.0);
    float taper = sin(span * PI);
    float wa = aa * 1.5;
    float windows = cover(abs(rv - 0.80) - 0.045 * taper, wa) * step(0.001, taper)
        * mix(0.5, 1.0, span);
    windows = max(windows, cover(length(qv - float2(0.50, -0.52)) - 0.05, wa) * 0.8);
    if (mode == 4) windows = max(windows, cover(length(qv - float2(-0.35, 0.35)) - 0.07, wa));
    windows *= (dark ? 0.32 : 0.6) * (mode == 3 ? 0.5 : 1.0);
    windows = max(windows, lip);
    color = mix(color, float3(1.0), pop_line);
    alpha = max(alpha, pop_line * 0.9);
    float fade = grown * smoothstep(0.0, 0.15, coverage);
    alpha = saturate(alpha) * fade;

    // The light it reflects without covering (dark desktops), and the
    // window reflections.
    float3 added = tonemap(shine) * fade;
    added += float3(windows) * fade;
    color = tonemap(color);
    // Over a light desktop added light alone would vanish: a little cover.
    float cover_w = dark ? 0.0 : 0.5 * windows * fade;
    return float4(color * alpha + added, saturate(alpha + cover_w));
}
