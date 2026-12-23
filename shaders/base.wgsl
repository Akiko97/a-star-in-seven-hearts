struct Frame {
    size: vec2f,
    time: f32,
    scale: f32,
    center: vec2f,
    radius: f32,
    fold: f32,
    halo: f32,
    srgb: f32,
    padding: vec2f,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var source: texture_2d<f32>;

struct Screen {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}

@vertex fn fullscreen(@builtin(vertex_index) id: u32) -> Screen {
    let uv = vec2f(f32((id << 1u) & 2u), f32(id & 2u));
    return Screen(vec4f(uv * vec2f(2.,-2.) + vec2f(-1.,1.), 0., 1.),uv);
}

fn hash(p: vec2f) -> f32 {
    var p3 = fract(p.xyx * vec3f(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f*f*(3.-2.*f);
    return mix(mix(hash(i),hash(i+vec2f(1,0)),u.x),
               mix(hash(i+vec2f(0,1)),hash(i+vec2f(1,1)),u.x),u.y);
}

fn to_clip(p: vec2f) -> vec2f {
    return (p / frame.size * 2. - 1.) * vec2f(1.,-1.);
}
