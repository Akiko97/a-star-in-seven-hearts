struct Facet {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(perspective, centroid) world: vec3f,
    @location(1) @interpolate(flat) normal: vec4f,
    @location(2) @interpolate(perspective, center) bary: vec3f,
    @location(3) @interpolate(perspective, centroid) material: vec4f,
}

@vertex fn project(@location(0) p: vec4f, @location(1) normal: vec4f,
    @location(2) material: vec4f, @builtin(vertex_index) index: u32) -> Facet {
    let pixel = frame.center + p.xy * vec2f(1.,-1.) * frame.radius / p.w;
    let clip = vec4f(to_clip(pixel)*p.w,0.5*p.w-p.z*0.36,p.w);
    var bary = vec3f(0.);
    bary[index%3u] = p.w;
    return Facet(clip, p.xyz, normal, bary, material);
}

// Reduce detail on facets that turn edge-on. All interior markings use
// material coordinates so they stay attached to the same part of the crystal.
fn grain_at(uv: vec2f) -> f32 {
    let footprint = max(length(dpdx(uv)),length(dpdy(uv)));
    return (noise(uv)-0.5)*(1.-smoothstep(0.25,1.25,footprint));
}

@fragment fn crystal(in: Facet) -> @location(0) vec4f {
    // Cancel perspective with reciprocal clip w for screen-linear edge
    // distances, including on WebGL2 which lacks noperspective.
    let bary = in.bary * in.clip.w;
    let p = in.world;
    let flags = u32(in.normal.w);
    let screen = (in.clip.xy-frame.center) / frame.radius;
    let r = length(screen);
    let v = normalize(vec3f(0.,0.,15.47)-p);
    let n = in.normal.xyz;
    let reflected = reflect(-v,n);
    let grazing = 1. - clamp(abs(dot(n,v)),0.,1.);
    let tip = select(0.,clamp(bary.x,0.,1.),(flags & 0x10000u)==0u);
    let depth = clamp(0.50 + 0.7*p.z,0.,1.);
    let rest = in.material.xyz / max(in.material.w,0.001);
    let q = rest.xy + vec2f(0.66,-0.37)*rest.z;
    let s = rest.zy + vec2f(-0.34,0.84)*rest.x;
    let inclusions = grain_at(q*12.)*0.35 + grain_at(s*20.)*0.31
                   + grain_at(q*42.)*0.18 + grain_at(s*92.)*0.11 + grain_at(q*181.)*0.05;

    // Reflections are broad gradients. Narrow white strokes across a facet
    // read as extra edges and pop in and out as its reflected direction changes.
    let env = reflected + 1.32*p;
    let hue = clamp(0.52 + reflected.x*0.4 + 0.24*reflected.z + 0.16*p.y,0.,1.);
    let value = smoothstep(-0.58,1.02,-reflected.y + reflected.z*0.26 - 0.13);
    let velvet = mix(vec3f(0.028,0.041,0.13),vec3f(0.018,0.089,0.133),hue);
    let ice = mix(vec3f(0.20,0.41,1.08),vec3f(0.51,1.04,1.22),hue);
    var col = mix(velvet,ice,0.014 + 1.04*value*value);
    col += vec3f(0.13,0.18,0.28)*grazing*grazing;
    col += vec3f(0.083,0.038,0.15)*pow(max(0.,1.-abs(reflected.y)),3.);
    col *= (0.70+0.49*depth)*(1.-0.17*tip);
    let sheen = dot(env,vec3f(0.71,0.3,-0.54));
    let sky = dot(env,vec3f(0.21,0.88,-0.43)) + 0.4;
    let caustic = exp(-8.*(sheen+0.22)*(sheen+0.22));
    let frost = exp(-12.*(sky-0.71)*(sky-0.71));
    col *= 0.66 + 0.37*smoothstep(-0.51,0.59,sky) + 0.16*caustic;
    col += vec3f(0.09,0.18,0.29)*caustic*(0.5+0.5*depth);
    col += mix(vec3f(0.12,0.11,0.24),vec3f(0.24,0.22,0.21),hue)*frost;
    col *= 1. - 0.70 * smoothstep(0.77,1.,reflected.z);
    col += vec3f(0.26,0.37,0.48)*inclusions;
    let glitter = pow(max(0.,dot(reflected,normalize(vec3f(-0.51,0.81,0.32)))),19.);
    col += vec3f(0.56,0.82,0.94)*glitter;
    col += vec3f(0.35,0.23,0.5)*pow(max(0.,dot(reflected,normalize(vec3f(-0.7,0.5,-0.6)))),22.);

    // Iridescent reflections from the crystal, strongest as it folds.
    let cloud = 0.6*grain_at(q*4.1) + 0.4*grain_at(s*6.9);
    let pearl = smoothstep(-0.15,0.36,cloud + 0.12*reflected.z + 0.22*inclusions);
    let tint = mix(vec3f(0.01,0.31,0.39),vec3f(0.59,0.25,0.43),
                   smoothstep(-0.16,0.20,cloud - 0.24*reflected.x));
    col += (tint + vec3f(0.23,0.27,0.31)*pearl)*(0.22 + 0.78*pearl)
           * (0.17 + 0.40*frame.fold);

    // Only the two ridges leading to a tip catch the fine edge light.
    // The third edge borders the core and is not a separate luminous seam.
    // Linear barycentrics at pixel centers give a constant gradient even
    // where a silhouette covers just one of the four MSAA samples.
    let dx = dpdx(bary.yz);
    let dy = dpdy(bary.yz);
    let dist = bary.yz / max(sqrt(dx*dx+dy*dy),vec2f(0.000001));
    let strength = unpack4x8unorm(flags).xy;
    let ridge = strength * (1. - smoothstep(vec2f(0.18),vec2f(max(1.14,1.24*frame.scale)),dist));
    let glint = max(ridge.x,ridge.y);
    let rim = vec3f(0.53,0.83,1.0)*(0.57+depth*0.42);
    col = mix(col,max(col,rim),glint*0.68);
    var light = max(col,vec3f(0.0));
    light *= light;

    // Scatter light coherently from the center along the root of each spike.
    let beam = pow(1.-tip,2.2)*(0.14 + 1.63*value)*(0.71+0.54*inclusions);
    let faceting = 0.20 + value*0.63 + 0.18*reflected.x + 0.22*caustic + 0.15*frost;
    let hot = exp(-r*r*(12.+4.*frame.fold))*max(0.11,faceting);
    let caustic_uv = screen + 0.051*reflected.xy;
    let center = exp(-dot(caustic_uv,caustic_uv)*49.);
    light += vec3f(0.015,0.42,1.17)*(beam*0.87 + hot);
    light += vec3f(0.04,1.12,1.92)*hot*hot*2.2;
    light += vec3f(0.26,1.8,2.41)*center*(0.29 + 2.4*faceting);
    light += vec3f(0.9,1.82,2.62)*center*center*(0.86+0.56*faceting);
    return vec4f(light,1.);
}
