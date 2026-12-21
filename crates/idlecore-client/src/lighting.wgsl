const MAX_LIGHTS: u32 = 48u;

struct LightMap {
    ambient: vec4<f32>,
    view: vec4<f32>,
    params: vec4<f32>,
    haze: vec4<f32>,
    lights: array<vec4<f32>, 48>,
    colors: array<vec4<f32>, 48>,
};

@group(2) @binding(0) var<uniform> lm: LightMap;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec2<f32>,
};

@vertex
fn vertex(@location(0) position: vec3<f32>) -> VOut {
    var out: VOut;
    let ndc = clamp(position.xy, vec2(-1.0), vec2(1.0));
    out.clip = vec4(ndc, 0.0, 1.0);
    out.world = lm.view.xy + ndc * lm.view.zw;
    return out;
}

fn lights_at(world: vec2<f32>) -> vec3<f32> {
    let texel = lm.params.y;
    let p = (floor(world / texel) + 0.5) * texel;
    var acc = vec3(0.0);
    let count = min(u32(lm.params.x), MAX_LIGHTS);
    for (var i = 0u; i < count; i = i + 1u) {
        let l = lm.lights[i];
        let d = distance(p, l.xy);
        if (d < l.z) {
            let f = 1.0 - d / l.z;
            acc = acc + lm.colors[i].rgb * (l.w * f * f);
        }
    }
    return acc;
}

@fragment
fn fragment(in: VOut) -> @location(0) vec4<f32> {
    let acc = lm.ambient.rgb + lights_at(in.world);
    let peak = lm.params.z;
    let soft = peak - (peak - 1.0) * exp(-(max(acc, vec3(1.0)) - 1.0) / max(peak - 1.0, 0.001));
    let lit = select(acc, soft, acc > vec3(1.0));
    return vec4(lit * 0.5, 1.0);
}

@fragment
fn haze(in: VOut) -> @location(0) vec4<f32> {
    let glow = lights_at(in.world);
    let cover = clamp(max(glow.r, max(glow.g, glow.b)) * 1.6, 0.0, 1.0);
    return vec4(lm.haze.rgb, lm.haze.a * (1.0 - cover));
}
