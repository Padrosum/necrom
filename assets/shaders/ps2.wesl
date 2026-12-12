//! PS2 son işlemi: düşük çözünürlüklü tuvalde 15 bit renk, 4×4 Bayer dither,
//! film tanesi, vinyet, ışık sönmesi ve kan kırmızısı parlama.
//! Adrian Padros, Ablası için canını bile verir.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Ps2Fx {
    time: f32,
    flash: f32,
    dark: f32,
    grain: f32,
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
    let lin = textureSample(screen_texture, texture_sampler, in.uv).rgb;
    var c = pow(max(lin, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));

    // vinyet: köşeler karanlığa gömülür
    let d = length((in.uv - 0.5) * vec2<f32>(1.15, 1.0));
    c *= mix(1.0, 0.18, smoothstep(0.32, 0.78, d));
    c *= fx.dark;

    // ölüm ve yenilgi: kırmızıya çeken parlama
    let lum = dot(c, vec3<f32>(0.3, 0.59, 0.11));
    c = mix(c, vec3<f32>(lum * 1.4 + 0.08, lum * 0.15, lum * 0.1), fx.flash);

    // film tanesi, her karede başka
    let px = in.position.xy;
    c += (hash(px + floor(fx.time * 24.0) * 7.31) - 0.5) * fx.grain;

    // 15 bit renk (kanal başına 5 bit) + sıralı dither
    let b = bayer4(vec2<u32>(px));
    c = floor(c * 31.0 + 0.5 + b) / 31.0;

    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(pow(c, vec3<f32>(2.2)), 1.0);
}
