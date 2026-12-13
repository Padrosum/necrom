//! PS2 son işlemi: düşük çözünürlüklü tuvalde 15 bit renk, 4×4 Bayer dither,
//! film tanesi, vinyet, ışık sönmesi ve kan kırmızısı parlama.
//! Adrian Padros, Ablası için canını bile verir.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Ps2Fx {
    time: f32,
    flash: f32,
    dark: f32,
    grain: f32,
    glitch: f32,
    chroma: f32,
    invert: f32,
    tunnel: f32,
}

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
@group(0) @binding(2) var<uniform> fx: Ps2Fx;

fn bayer4(p: vec2<u32>) -> f32 {
    let m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return m[(p.y % 4u) * 4u + (p.x % 4u)] / 16.0 - 0.5;
}

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let tick = floor(fx.time * 30.0);
    var uv = in.uv;

    // CRT yatay yırtılma: korkuda tarama şeritleri sağa sola kayar (yüz okunur kalır)
    if fx.glitch > 0.001 {
        let band = floor(uv.y * 34.0);
        let h = hash(vec2<f32>(band, tick * 1.37));
        if h > (0.78 - fx.glitch * 0.36) {
            let shift = (hash(vec2<f32>(band + 7.1, tick * 2.91)) - 0.5) * 0.055 * fx.glitch;
            uv.x = clamp(uv.x + shift, 0.0, 1.0);
        }
    }

    // Kromatik sapma: kırmızı ve mavi kanallar merkezden dışa ayrılır
    var lin = textureSample(screen_texture, texture_sampler, uv).rgb;
    if fx.chroma > 0.001 {
        let dir = (uv - 0.5) * (0.022 * fx.chroma);
        let r = textureSample(screen_texture, texture_sampler, clamp(uv + dir, vec2<f32>(0.0), vec2<f32>(1.0))).r;
        let b = textureSample(screen_texture, texture_sampler, clamp(uv - dir, vec2<f32>(0.0), vec2<f32>(1.0))).b;
        lin = vec3<f32>(r, lin.g, b);
    }

    var c = pow(max(lin, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));

    // vinyet + korkuda sıkışan kan tüneli
    let d = length((in.uv - 0.5) * vec2<f32>(1.15, 1.0));
    let vig_inner = mix(0.32, 0.14, fx.tunnel);
    let vig_outer = mix(0.78, 0.52, fx.tunnel);
    let vig_floor = mix(0.18, 0.01, fx.tunnel);
    c *= mix(1.0, vig_floor, smoothstep(vig_inner, vig_outer, d));
    c *= fx.dark;

    // ölüm ve yenilgi: kırmızıya çeken parlama + yüksek kontrast
    let lum = dot(c, vec3<f32>(0.3, 0.59, 0.11));
    let blood_wash = vec3<f32>(lum * 1.65 + 0.09, lum * 0.11, lum * 0.08);
    c = mix(c, blood_wash, fx.flash);

    // bıçak gibi kısa negatif/kemik flaş (sakin modda kapalı)
    if fx.invert > 0.001 {
        let inv = vec3<f32>(1.0, 0.94, 0.88) - c * 0.95;
        c = mix(c, inv, fx.invert);
    }

    // film tanesi + hafif tarama çizgisi
    let px = in.position.xy;
    c += (hash(px + floor(fx.time * 24.0) * 7.31) - 0.5) * fx.grain;
    if fx.glitch > 0.05 {
        let scan = select(1.0, 0.86, (u32(px.y) % 2u) == 0u);
        c *= mix(1.0, scan, fx.glitch);
    }

    // 15 bit renk (kanal başına 5 bit) + sıralı dither
    let b = bayer4(vec2<u32>(px));
    c = floor(c * 31.0 + 0.5 + b) / 31.0;

    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(pow(c, vec3<f32>(2.2)), 1.0);
}
