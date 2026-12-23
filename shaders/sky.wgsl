// Painted once at start-up. Multiple turbulent layers break up the stellar veil.
fn cloud(p: vec2f) -> f32 {
    var total = 0.;
    var weight = 0.47;
    var q = p;
    for (var i=0; i<8; i++) {
        total += (noise(q)-0.5)*weight;
        q = mat2x2f(1.61,1.23,-1.23,1.61)*q + vec2f(2.3,-9.4);
        weight *= 0.572;
    }
    return total;
}

fn dust(p: vec2f, n: f32) -> vec3f {
    let cell = floor(p*n);
    let point = fract(p*n)-0.13-0.74*vec2f(hash(cell+3.),hash(cell-22.));
    let brightness = pow(hash(cell + 110.), 9.);
    let d = length(point)*n;
    let halo = exp(-d*0.28)*0.24 + exp(-d*d*0.094);
    return mix(vec3f(0.41,0.78,1.),vec3f(1.,0.88,0.63),hash(cell-51.)) * halo * brightness;
}

@fragment fn paint(in: Screen) -> @location(0) vec4f {
    let p = (in.uv - 0.5)*vec2f(1.8,1.);
    let q = p*vec2f(3.5,4.9)+vec2f(34.4,9.6);
    let warp = vec2f(cloud(q*0.66),cloud(q*0.81+19.3));
    let a = cloud(q + warp * 1.55);
    let b = cloud(q*2.5 - warp*0.84);
    let base = 0.56 + a + 0.57*b;
    let ridge = pow(clamp(0.6 + warp.x + 0.8*a - abs(b)*0.8,0.,1.2), 2.);
    let d = length( (p+vec2f(0.11,0.)) * vec2f(0.85,1.12) );
    let along = p.y + 0.52*p.x + warp.y*0.81;
    let band = exp(-12.*along*along) * exp(-1.75*d*d);
    let amplitude = (0.11 + 0.75*band + 0.6*exp(-7.0*d*d));
    let hue = smoothstep(-0.32,0.48,p.x - p.y*0.45 + warp.x);
    let hue2 = mix(vec3f(0.036,0.24,0.41),vec3f(0.15,0.117,0.31),hue);
    var color = vec3f(0.012,0.032,0.064) + amplitude * (base*0.58 + ridge*0.49) * hue2;
    color += vec3f(0.01,0.115,0.156) * ridge * band * (0.88-hue);
    color *= 1. - smoothstep(0.5,1.18,d)*0.53;
    color += (0.38*dust(p, 54.) + 0.31*dust(p+30.,124.) + 0.25*dust(p,211.))*(0.54+0.86*band);
    return vec4f(color,1.);
}

@fragment fn sky(in: Screen) -> @location(0) vec4f {
    let aspect = frame.size.x / frame.size.y;
    let uv = (in.uv-0.5)*min(vec2f(1.),vec2f(aspect/1.8,1.8/aspect)) + 0.5;
    let color = textureSample(source,linear_sampler,uv).rgb;
    let p = (in.pos.xy-frame.center)/(0.4*min(frame.size.x,frame.size.y));
    let light = vec3f(0.016,0.097,0.205)*exp(-dot(p,p)*1.75);
    let c = color + light;
    return vec4f(c*c, 1.);
}
