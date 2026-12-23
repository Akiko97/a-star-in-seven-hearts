@group(0) @binding(3) var glow1: texture_2d<f32>;
@group(0) @binding(4) var glow2: texture_2d<f32>;
@group(0) @binding(5) var glow3: texture_2d<f32>;
@group(0) @binding(6) var glow4: texture_2d<f32>;
@group(0) @binding(7) var glow5: texture_2d<f32>;

@fragment fn downsample(in: Screen) -> @location(0) vec4f {
    let d = 1. / vec2f(textureDimensions(source));
    let uv = in.uv;
    var v = textureSample(source,linear_sampler,uv).rgb*0.25;
    for (var i=0u; i<4u; i++) {
        let dir = vec2f(f32(i&1u),f32(i>>1u))*2.-1.;
        v += textureSample(source,linear_sampler,uv + d*dir).rgb*0.125;
        v += textureSample(source,linear_sampler,uv + 2.0*d*dir).rgb*0.0625;
    }
    return vec4f(v,1.);
}
@fragment fn composite(in: Screen) -> @location(0) vec4f {
    let uv = in.uv;
    let a = textureSample(source,linear_sampler,uv).rgb;
    let b = 0.09 * textureSample(glow1,linear_sampler,uv).rgb +
            0.10 * textureSample(glow2,linear_sampler,uv).rgb +
            0.12 * textureSample(glow3,linear_sampler,uv).rgb +
            0.16 * textureSample(glow4,linear_sampler,uv).rgb +
            0.22 * textureSample(glow5,linear_sampler,uv).rgb;
    let offset = in.pos.xy-frame.center;
    let p = offset/frame.radius;
    let r = length(p);
    let core = exp(-r*r*169.)*vec3f(0.6,1.17,1.45)
             + exp(-r*r*10.) * vec3f(0.003,0.012,0.024);
    let halo = frame.halo * core;
    var c = (a + b*0.61 + halo) * 0.85;
    // Gentle shoulder with white specular highlights, followed by dithering.
    c = 1. - exp(-max(vec3f(0.), c));
    let white = smoothstep(0.88,1.,c.g) * 0.18;
    c += vec3f(white*0.66,white,white);
    let dither = (hash(in.pos.xy)-0.5)/255.;
    let result = select(sqrt(max(c,vec3f(0.))),c,frame.srgb>0.5);
    return vec4f(result+dither,1.);
}
