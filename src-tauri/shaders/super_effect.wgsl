struct Uniforms {
    window_size: vec2<f32>,
    time: f32,
    _pad0: f32,

    brightness: f32,
    contrast: f32,
    saturation: f32,
    hue_shift: f32,

    gamma: f32,
    exposure: f32,
    tonemap: u32,
    pixelate: f32,

    posterize: f32,
    vignette: f32,
    grain: f32,
    chromatic: f32,

    scanline: f32,
    blur: f32,
    sharpen: f32,
    opacity: f32,

    tint: vec4<f32>,

    window_pos: vec2<f32>,
    capture_size: vec2<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

@group(1) @binding(0) var capture_tex: texture_2d<f32>;
@group(1) @binding(1) var capture_sampler: sampler;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn rgb2hsv(c: vec3<f32>) -> vec3<f32> {
    let K = vec4<f32>(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);
    let p = mix(vec4<f32>(c.bg, K.wz), vec4<f32>(c.gb, K.xy), step(c.b, c.g));
    let q = mix(vec4<f32>(p.xyw, c.r), vec4<f32>(c.r, p.yzx), step(p.x, c.r));
    let d = q.x - min(q.w, q.y);
    let e = 1.0e-10;
    return vec3<f32>(abs(q.z + (q.w - q.y) / (6.0 * d + e)), d / (q.x + e), q.x);
}

fn hsv2rgb(c: vec3<f32>) -> vec3<f32> {
    let K = vec4<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0, 3.0);
    let p = abs(fract(c.xxx + K.xyz) * 6.0 - K.www);
    return c.z * mix(K.xxx, clamp(p - K.xxx, vec3<f32>(0.0), vec3<f32>(1.0)), c.y);
}

fn aces(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51; let b = 0.03; let cc = 2.43; let d = 0.59; let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (cc * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn capture_uv(uv: vec2<f32>) -> vec2<f32> {
    return (u.window_pos + uv * u.window_size) / u.capture_size;
}

fn source_color(uv: vec2<f32>) -> vec3<f32> {
    return textureSample(capture_tex, capture_sampler, capture_uv(uv)).rgb;
}

@fragment
fn fs_main(@location(0) uv_in: vec2<f32>) -> @location(0) vec4<f32> {
    var uv = uv_in;

    if (u.pixelate > 1.0) {
        let blocks = u.window_size / u.pixelate;
        uv = floor(uv * blocks) / blocks + (0.5 / blocks);
    }

    var col = vec3<f32>(0.0);
    let ca = u.chromatic;
    if (u.blur > 0.0) {
        let px = u.blur / u.window_size;
        var acc = vec3<f32>(0.0);
        var wsum = 0.0;
        for (var i = -2; i <= 2; i = i + 1) {
            for (var j = -2; j <= 2; j = j + 1) {
                let o = vec2<f32>(f32(i), f32(j)) * px;
                let w = 1.0;
                acc += source_color(uv + o) * w;
                wsum += w;
            }
        }
        col = acc / wsum;
    } else {
        col.r = source_color(uv + vec2<f32>(ca, 0.0)).r;
        col.g = source_color(uv).g;
        col.b = source_color(uv - vec2<f32>(ca, 0.0)).b;
    }

    col *= pow(2.0, u.exposure);

    if (u.tonemap == 1u) {
        col = col / (col + vec3<f32>(1.0));
    } else if (u.tonemap == 2u) {
        col = aces(col);
    }

    col = (col - 0.5) * u.contrast + 0.5;
    col *= u.brightness;

    var hsv = rgb2hsv(clamp(col, vec3<f32>(0.0), vec3<f32>(4.0)));
    hsv.y *= u.saturation;
    hsv.x = fract(hsv.x + u.hue_shift / 6.2831853);
    col = hsv2rgb(hsv);

    col = mix(col, col * u.tint.rgb, u.tint.w);

    if (u.posterize > 0.0) {
        col = floor(col * u.posterize) / u.posterize;
    }

    col = pow(max(col, vec3<f32>(0.0)), vec3<f32>(1.0 / u.gamma));

    if (u.scanline > 0.0) {
        let s = 0.5 + 0.5 * sin(uv_in.y * u.window_size.y * 3.14159);
        col *= mix(1.0, s, u.scanline);
    }

    if (u.vignette > 0.0) {
        let d = distance(uv_in, vec2<f32>(0.5));
        col *= mix(1.0, smoothstep(0.8, 0.2, d), u.vignette);
    }

    if (u.grain > 0.0) {
        let n = hash21(uv_in * u.window_size + u.time * 60.0) - 0.5;
        col += n * u.grain;
    }

    col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));

    let a = u.opacity;
    return vec4<f32>(col * a, a);
}
