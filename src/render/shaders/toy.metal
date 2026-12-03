// The toys (docs/creature.md, "Toys"), lit by the creature's rig so they belong to it.
// The jelly's: the cream saucer with its indigo rim, the jelly bubbleberries
// (the body's gummy shading, high transmission), the marble (glass that
// looks solid: a fresnel edge, two fixed highlights, the loop-coloured
// swirl seen through it), the suds (opaque foam, violet where bubbles
// touch, a thin iridescent shell). Caillou's, in its variant's stone and
// crystal: a slate, crystal shards lit from inside, a river pebble with a
// quartz band. Tiggy's, in its variant's cream and eye colour: a ball of
// yarn, a feather. Melow's: a woven beach tray of three juice boxes, a
// vinyl beach ball. Sprig's, in its pot's clay: a plant saucer with a
// puddle, three little enamel watering cans, a dandelion puff (fine seeds
// under a faint shell of fluff). And their contact shadows.

struct ToyDraw {
    float4x4 model;    // toy space -> window points
    float4x4 normal;   // toy space normals -> view space
    float4 color;      // linear albedo, alpha
    float4 kind;       // material, seed, size (pt per toy unit), unused
};

struct ToyOut {
    float4 position [[position]];
    float3 normal;     // view space
    float3 local;      // toy space
    float3 local_n;    // toy space
    float2 uv0;
    float4 color;      // COLOR_0 (white where the prop has none)
};

vertex ToyOut toy_vertex(uint vid [[vertex_id]],
                         const device Vertex* vertices [[buffer(0)]],
                         constant Globals& g [[buffer(1)]],
                         constant ToyDraw& d [[buffer(3)]]) {
    Vertex v = vertices[vid];
    float3 p = float3(v.position);
    float3 n = float3(v.normal);
    ToyOut out;
    float4 window = d.model * float4(p, 1.0);
    out.position = g.proj * (g.view * window);
    out.normal = normalize((d.normal * float4(n, 0.0)).xyz);
    out.local = p;
    out.local_n = n;
    out.uv0 = float2(v.uv0);
    out.color = float4(v.color);
    return out;
}

static Jelly toy_jelly(float3 N, float3 albedo, constant Globals& g) {
    Jelly s;
    s.albedo = albedo;
    s.N = N;
    s.Nd = N;
    s.ao = 1.0;
    s.thickness = 0.3;
    s.sheen = 0.0;
    s.trans = 0.2;
    s.trans_tint = g.sss.rgb;
    s.sss = g.sss.rgb;
    s.rim = g.rim.rgb;
    s.clearcoat = 1.0;
    s.rough = 0.4;
    s.spec = 1.0;
    return s;
}

fragment float4 toy_fragment(ToyOut in [[stage_in]],
                             bool front [[front_facing]],
                             constant Globals& g [[buffer(0)]],
                             constant ToyDraw& d [[buffer(1)]]) {
    int kind = int(d.kind.x + 0.5);
    float3 N = normalize(in.normal);
    if (!front) N = -N;
    const float3 V = float3(0.0, 0.0, 1.0);
    float nv = saturate(dot(N, V));

    if (kind == 4) {
        // The marble: glass that reads solid at 12 pt. Clear in the middle
        // so the swirl shows, milky toward the edge, the studio in it.
        float fres = pow(1.0 - nv, 2.2);
        float wrap = saturate((dot(N, g.key_dir.xyz) + 0.5) / 1.5);
        float3 glass = SOAP * (0.5 + 0.45 * wrap);
        // A cool edge so it holds its round on a light desktop too.
        glass = mix(glass, g.freckle.rgb * 0.3 + SOAP * 0.08, 0.6 * smoothstep(0.45, 0.95, fres));
        float alpha = mix(0.22, 0.95, fres);
        float3 color = glass * alpha;
        color += studio(reflect(-V, N), g) * (0.1 + 0.6 * fres);
        // Light gathered through the ball, low on the far side, in the
        // swirl's colour: a marble's caustic.
        float glow = smoothstep(0.35, 0.95, dot(N, normalize(float3(0.45, -0.55, 0.7))));
        color += g.loop_c.rgb * glow * 0.35;
        alpha = max(alpha, 0.35 * glow);
        // Two fixed highlights (view space): a big soft window, a pin.
        float aa = max(fwidth(N.x) + fwidth(N.y), 1e-3);
        float big = cover(length(N.xy - float2(-0.38, 0.44)) - 0.24, aa);
        float pin = cover(length(N.xy - float2(0.34, -0.36)) - 0.08, aa);
        float h = max(big * 0.95, pin * 0.8);
        color = mix(color, float3(1.0), h);
        alpha = max(alpha, h);
        color = tonemap(color);
        return float4(color, alpha);
    }

    if (kind == 6) {
        // Foam film: a thin soap shell, mostly its rim, iridescent.
        float t = 330.0 + 180.0 * fbm(in.local.xy * 3.0 + d.kind.y * 11.0 + g.misc.x * 0.15, 2);
        float3 film = thin_film(t, nv);
        float edge = pow(1.0 - nv, 2.0);
        float alpha = 0.25 * (0.35 + 0.65 * edge);
        float3 color = mix(SOAP, film, 0.7) * alpha * 1.2;
        float3 H = normalize(g.key_dir.xyz + V);
        float hl = smoothstep(0.7, 0.85, ggx_shape(saturate(dot(N, H)), 0.18));
        color += hl * 0.6;
        alpha = max(alpha, hl * 0.6);
        return float4(tonemap(color), alpha);
    }

    if (kind == 20) {
        // Sprig's dandelion: the faint shell of fluff over its seeds, white
        // and soft, thickest toward its edge, broken up a little, lit from
        // the key's side.
        float fluff = value_noise(in.local.xy * 420.0 + in.local.z * 260.0);
        bool dark = g.misc.y > 0.5;
        float edge = pow(1.0 - nv, 1.6);
        // On a light desktop denser and its shaded side greyer, so the
        // ball of fluff holds its round there too.
        float alpha = (dark ? 0.10 + 0.55 * edge : 0.3 + 0.6 * edge) * (0.7 + 0.5 * fluff);
        // Its tufts (COLOR_0.g 0) a little denser than the shell: a seed head, not a pompom.
        if (in.color.g < 0.5) alpha = (dark ? 0.35 : 0.5) * (0.7 + 0.5 * fluff);
        float lit = saturate(dot(N, g.key_dir.xyz) * 0.5 + 0.5);
        float3 white = mix(CREAM, float3(1.0), 0.5) * (dark ? 0.75 + 0.3 * lit : 0.34 + 0.38 * lit);
        return float4(tonemap(white) * alpha, alpha);
    }

    float3 color;
    if (kind == 5) {
        // Foam: opaque, soft, cool white; Night Violet where the bubbles
        // press together and under the pile.
        float wrap = saturate((dot(N, g.key_dir.xyz) + 0.6) / 1.6);
        float ramp = mix(wrap, smoothstep(0.1, 0.9, wrap), 0.5);
        float under = smoothstep(0.3, -0.7, in.local_n.y);
        float3 base = float3(0.905, 0.930, 1.0);
        float3 shade = mix(base * 0.8, g.freckle.rgb, 0.22);
        color = mix(shade, base, ramp) * (1.0 - 0.2 * under);
        color += g.sky.rgb * g.sky.w * 0.2 * (N.y * 0.5 + 0.5);
        float3 H = normalize(g.key_dir.xyz + V);
        color += 0.25 * smoothstep(0.55, 0.75, ggx_shape(saturate(dot(N, H)), 0.3));
        return float4(tonemap(color), 1.0);
    }

    Jelly s = toy_jelly(N, d.color.rgb, g);
    if (kind >= 7) {
        // A kind's own: matte unless said otherwise, nothing seen through.
        s.trans = 0.0;
        s.thickness = 0.0;
        s.clearcoat = 0.0;
        s.rough = 0.7;
        s.spec = 0.4;
        s.sss = s.albedo;
        float3 p = in.local;
        float mottle = value_noise(p.xy * 160.0 + p.z * 90.0 + d.kind.y * 7.0);
        if (kind == 7) {
            // Caillou's slate: its stone's darker tone, the top a touch
            // lighter and worn, mottled.
            s.albedo = mix(g.freckle.rgb, g.body.rgb, 0.25) * 0.78 * (0.9 + 0.2 * mottle);
            s.albedo *= mix(1.0, 1.12, smoothstep(0.5, 0.9, in.local_n.y));
            s.clearcoat = 0.15;
            s.rough = 0.6;
        } else if (kind == 8) {
            // A crystal shard: its crystal's colour, glossy facets, lit from
            // inside, lighter toward its point.
            float up = saturate(p.y / 0.02 * 0.5 + 0.5);
            s.albedo = mix(g.lining.rgb, g.loop_c.rgb, 0.35 * up);
            s.trans = 0.9;
            s.trans_tint = g.loop_c.rgb;
            s.sss = g.lining.rgb;
            s.thickness = 0.02;
            s.clearcoat = 1.2;
            s.rough = 0.25;
            s.spec = 1.0;
        } else if (kind == 9) {
            // The pebble: between its stone and its speckle, mottled, a
            // satin polish, a pale quartz band right round it.
            s.albedo = mix(g.body.rgb, g.freckle.rgb, 0.45) * (0.88 + 0.22 * mottle);
            float band = abs(dot(p, normalize(float3(0.82, 0.3, 0.48))) - 0.004);
            float aa = max(fwidth(band), 1e-4);
            float quartz = 1.0 - smoothstep(0.0045 - aa, 0.0045 + aa, band);
            s.albedo = mix(s.albedo, CREAM * 0.94, quartz);
            s.clearcoat = 0.35;
            s.rough = 0.45;
        } else if (kind == 10) {
            // The yarn: wool of its eyes' colour, wound round three ways,
            // each thread rounded (lighter on its crest, deeper between).
            float3 a = normalize(float3(0.9, 0.3, 0.3));
            float3 b = normalize(float3(-0.3, 0.85, 0.42));
            float3 c = normalize(float3(0.25, -0.35, 0.9));
            float k = 6.2831853 / 0.0085;
            float wa = 0.5 + 0.5 * sin(dot(p, a) * k);
            float wb = 0.5 + 0.5 * sin(dot(p, b) * k + 1.3);
            float wc = 0.5 + 0.5 * sin(dot(p, c) * k + 2.1);
            // Which way the top layer winds, patch by patch.
            float pick = value_noise(p.xy * 60.0 + p.z * 40.0 + 2.0);
            float strand = pick < 0.36 ? wa : (pick < 0.68 ? wb : wc);
            float aa = saturate(length(fwidth(p)) * k * 0.3);
            strand = mix(strand, 0.5, aa);
            // The grooves between threads, deeper where two layers cross.
            float groove = smoothstep(0.0, 0.35, strand);
            s.albedo = g.iris_l.rgb * mix(0.42, 1.12, strand) * mix(0.75, 1.0, groove);
            s.rough = 0.85;
            s.spec = 0.2;
        } else if (kind == 11) {
            // The feather: its cream turning to its eyes' colour toward the
            // tip, a thin band of its stripes there, soft barbs, light
            // through it.
            float u = in.uv0.x;
            float v = abs(in.uv0.y - 0.5) * 2.0;
            float3 base = mix(CREAM, g.lining.rgb, 0.5);
            float3 tipc = mix(g.iris_l.rgb, CREAM, 0.15);
            s.albedo = mix(base, tipc, smoothstep(0.5, 0.92, u));
            float band = 1.0 - smoothstep(0.008, 0.02, abs(u - 0.7));
            s.albedo = mix(s.albedo, g.freckle.rgb, 0.45 * band * (1.0 - 0.6 * v));
            float barbs = 0.5 + 0.5 * sin((u * 46.0 - v * 7.0) * 6.2831853);
            float aa = saturate(fwidth(u) * 46.0);
            s.albedo *= mix(mix(0.9, 1.04, barbs), 0.97, aa);
            s.albedo *= mix(1.0, 0.86, smoothstep(0.75, 1.0, v));
            s.trans = 0.35;
            s.trans_tint = s.albedo;
            s.thickness = 0.01;
            s.rough = 0.8;
        } else if (kind == 13) {
            // Melow's tray: sun-bleached rattan, woven in rings across
            // spokes, matte.
            float r = length(p.xz);
            float a = atan2(p.z, p.x);
            float rings = 0.5 + 0.5 * sin(r * 6.2831853 / 0.007);
            float spokes = 0.5 + 0.5 * sin(a * 24.0);
            float over = step(0.5, fract(r / 0.014 + step(0.5, fract(a * 24.0 / 6.2831853 + 0.25)) * 0.5));
            float weave = mix(rings, spokes, over);
            float aa = saturate(length(fwidth(p.xz)) / 0.004);
            weave = mix(weave, 0.5, aa);
            float3 rattan = float3(0.69, 0.47, 0.21);
            s.albedo = rattan * mix(0.78, 1.08, weave) * (0.94 + 0.12 * mottle);
            s.rough = 0.8;
            s.spec = 0.25;
        } else if (kind == 14) {
            // A juice box: its flavour's carton, a pale label band round
            // its middle with a darker stripe, its sealed top a touch
            // lighter, the straw (above the carton) pink and glossy.
            float3 carton = d.color.rgb;
            float y = p.y;
            float aa = max(fwidth(y), 1e-4);
            float label = 1.0 - smoothstep(0.0055 - aa, 0.0055 + aa, abs(y + 0.001));
            float stripe = 1.0 - smoothstep(0.0012 - aa, 0.0012 + aa, abs(y + 0.001));
            s.albedo = mix(carton, float3(1.0, 0.905, 0.79), label);
            s.albedo = mix(s.albedo, carton * 0.7, stripe);
            s.albedo *= mix(1.0, 1.08, smoothstep(0.6, 0.95, in.local_n.y));
            s.clearcoat = 0.45;
            s.rough = 0.5;
            if (y > 0.0176) {
                s.albedo = float3(1.0, 0.10, 0.14);
                s.clearcoat = 1.0;
                s.rough = 0.3;
                s.spec = 0.9;
            }
        } else if (kind == 16) {
            // Sprig's saucer: its pot's clay, matte and grained, as glossy
            // as its glaze; the inside of its bowl a touch shaded.
            float grain = value_noise(p.xz * 900.0 + p.y * 500.0) - 0.5;
            s.albedo = g.body.rgb * 0.92 * (1.0 + 0.08 * grain) * (0.94 + 0.12 * mottle);
            s.Nd = normalize(N + float3(0.0, 0.8, 0.4));
            float glaze = g.plant.y;
            s.clearcoat = 0.9 * smoothstep(0.4, 0.9, glaze);
            s.rough = mix(0.75, 0.3, glaze);
            s.spec = mix(0.3, 0.9, glaze);
            float hollow = smoothstep(0.03, 0.0, length(p.xz) - 0.065) * step(0.3, in.local_n.y);
            s.ao = 1.0 - 0.2 * hollow;
        } else if (kind == 17) {
            // The puddle: its water, deep in the middle, the sky and the
            // window mirrored on it, a glint.
            float r = length(p.xz) / 0.055;
            s.albedo = mix(g.water.rgb * 0.45, g.water.rgb * 0.8, smoothstep(0.2, 1.0, r));
            s.clearcoat = 1.4;
            s.rough = 0.15;
            s.spec = 1.0;
        } else if (kind == 18) {
            // A little watering can: its enamel's colour, its rose and its
            // handle a darker tone (COLOR_0.r), glossy, a pale rim of wear.
            float dark = 1.0 - in.color.r;
            s.albedo = d.color.rgb * mix(1.0, 0.62, dark / 0.4);
            s.clearcoat = 0.9;
            s.rough = 0.35;
            s.spec = 0.9;
        } else if (kind == 19) {
            // The dandelion's seeds: a little olive core, pale fine stalks,
            // white tufts at their ends.
            float r = length(p);
            // A bigger, darker seed head and greyer stalks on a light
            // desktop, so the puff holds its shape there.
            float3 core = float3(0.22, 0.18, 0.08);
            s.albedo = mix(core, mix(CREAM, float3(1.0), 0.4), smoothstep(0.012, 0.021, r));
            if (g.misc.y < 0.5) s.albedo *= mix(1.0, 0.56, smoothstep(0.016, 0.028, r));
            s.trans = 0.4;
            s.trans_tint = s.albedo;
            s.thickness = 0.01;
            s.rough = 0.85;
            s.spec = 0.2;
        } else if (kind == 15) {
            // The beach ball: six vinyl gores round its axis (red, white,
            // yellow, white, blue, white) and a white cap at each pole, in
            // its own space so they roll with it; glossy.
            float3 n = normalize(p);
            float lon = atan2(n.z, n.x) / 6.2831853 + 0.5;
            float gore = floor(lon * 6.0);
            float edge = abs(fract(lon * 6.0) - 0.5) * 2.0;
            float aa = saturate(fwidth(lon) * 6.0 * 1.5);
            float3 red = float3(0.80, 0.07, 0.05);
            float3 yellow = float3(0.92, 0.60, 0.06);
            float3 blue = float3(0.05, 0.27, 0.75);
            float3 white = float3(0.92, 0.91, 0.87);
            float3 c = gore == 0.0 ? red : (gore == 2.0 ? yellow : (gore == 4.0 ? blue : white));
            // Soft seams between the gores, a hair darker.
            c *= mix(1.0, 0.86, smoothstep(0.86 - aa, 1.0, edge));
            float cap = smoothstep(0.86 - aa, 0.86 + aa, abs(n.y));
            s.albedo = mix(c, white, cap);
            float ring = 1.0 - smoothstep(0.004 + aa, 0.012 + aa, abs(abs(n.y) - 0.86));
            s.albedo *= mix(1.0, 0.82, ring * (1.0 - cap * 0.5));
            s.clearcoat = 1.1;
            s.rough = 0.3;
            s.spec = 0.9;
        } else {
            // The quill: pale, a little glossy.
            s.albedo = CREAM * 0.96;
            s.clearcoat = 0.7;
            s.rough = 0.35;
            s.spec = 0.8;
        }
        color = shade_jelly(s, g);
        if (kind == 8) {
            // The crystal's light inside.
            color += g.loop_c.rgb * 0.22 * pow(nv, 1.5);
        }
        if (kind == 10 || kind == 11 || kind == 19) {
            // Fluff catching the light at its edge.
            color += s.albedo * 0.22 * pow(1.0 - nv, 2.0);
        }
        return float4(tonemap(color), 1.0);
    }
    if (kind == 0) {
        // The saucer's cream glaze: a glossy ceramic, a little warm light
        // through its thin lip, the bowl's hollow a touch shaded.
        s.albedo = CREAM * 0.92;
        // Lit as the soft round thing it is: its steep outer wall would
        // face away from the key and go muddy.
        s.Nd = normalize(N + float3(0.0, 0.9, 0.4));
        s.trans = 0.25;
        s.trans_tint = mix(g.lining.rgb, CREAM, 0.5);
        s.clearcoat = 1.3;
        s.rough = 0.3;
        s.thickness = 0.2;
        float hollow = smoothstep(0.03, 0.0, length(in.local.xz) - 0.07) * step(0.3, in.local_n.y);
        s.ao = 1.0 - 0.18 * hollow;
    } else if (kind == 1) {
        // The rim in the feet's colour.
        s.albedo = g.feet.rgb;
        s.Nd = normalize(N + float3(0.0, 0.5, 0.3));
        s.trans = 0.35;
        s.trans_tint = mix(g.sss.rgb, g.feet.rgb, 0.5);
        s.clearcoat = 1.1;
        s.rough = 0.3;
    } else if (kind == 2) {
        // A bubbleberry: glossy jelly, lit through, its own colour inside.
        s.trans = 1.7;
        s.trans_tint = d.color.rgb * 0.85 + 0.05;
        s.sss = d.color.rgb;
        s.rim = mix(d.color.rgb, float3(1.0), 0.4);
        s.thickness = 0.045 * nv + 0.01;
        s.clearcoat = 1.35;
        s.rough = 0.3;
    } else if (kind == 3) {
        // The marble's swirl ribbon, in a deeper shade of the loop's colour
        // (the loop's own pastel vanished on a cream desktop), glowing.
        float3 deep = pow(g.loop_c.rgb, float3(1.6)) * 0.55;
        s.albedo = deep;
        s.trans = 1.2;
        s.trans_tint = deep;
        s.thickness = 0.02;
        s.clearcoat = 0.6;
    }
    color = shade_jelly(s, g);
    if (kind == 2) {
        // A brighter heart, as if lit from inside.
        color += d.color.rgb * 0.18 * pow(nv, 2.0);
    }
    return float4(tonemap(color), 1.0);
}

// ---------------------------------------------------------------- shadows

struct ToyShadow {
    float4 ellipse;    // centre x, ground y (window points), half width, half depth
    float4 alpha;
};

vertex Flat toy_shadow_vertex(uint vid [[vertex_id]],
                              constant Globals& g [[buffer(1)]],
                              constant ToyShadow& s [[buffer(3)]]) {
    float2 corner = float2(float(vid & 1u), float((vid >> 1) & 1u)) * 2.0 - 1.0;
    float2 radii = s.ellipse.zw;
    // Kept above the ground line, as the creature's: behind the toy.
    float2 centre = float2(s.ellipse.x, s.ellipse.y + radii.y * 0.6);
    float2 win = centre + corner * radii * float2(1.15, 1.6);
    Flat out;
    out.win = win;
    out.q = (win - centre) / radii;
    float2 window_size = g.viewport.xy / g.viewport.z;
    out.position = float4(win / window_size * 2.0 - 1.0, 0.5, 1.0);
    return out;
}

fragment float4 toy_shadow_fragment(Flat in [[stage_in]],
                                    constant Globals& g [[buffer(0)]],
                                    constant ToyShadow& s [[buffer(1)]]) {
    float r2 = dot(in.q, in.q);
    float a = r2 < 1.0 ? (1.0 - r2) * (1.0 - r2) : 0.0;
    // A tight dark core right under it, the soft spread around.
    float core = r2 < 0.25 ? (1.0 - 4.0 * r2) : 0.0;
    a = 1.0 - (1.0 - a * 0.85) * (1.0 - core * 0.35);
    a *= s.alpha.x * (g.misc.y > 0.5 ? 0.5 : 0.36);
    if (a <= 0.0) discard_fragment();
    return float4(SHADOW * a, a);
}
