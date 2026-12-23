struct Ice {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(perspective, centroid) point: vec3f,
    @location(1) @interpolate(flat) normal: vec4f,
    @location(2) @interpolate(perspective, center) bary: vec3f,
    @location(3) @interpolate(perspective, centroid) mineral: vec4f,
}

@vertex fn project(@location(0) p: vec4f, @location(1) n: vec4f,
    @location(2) local: vec4f, @builtin(vertex_index) index: u32) -> Ice {
    let pixel = frame.center + p.xy*vec2f(1.,-1.)*frame.radius/p.w;
    let clip = vec4f(to_clip(pixel)*p.w,0.5*p.w-p.z*0.16,p.w);
    var bary = vec3f(0.);
    bary[index%3u] = p.w;
    return Ice(clip,p.xyz,n,bary,local);
}

// A drifting caustic inside the polished facets. The texture follows
// coordinates of the solid. Only refraction changes with the view vector.
fn marble(p:vec2f) -> f32 {
    let a = mat2x2f(1.68,1.27,-1.27,1.68);
    let q = a*p;
    let r = a*q;
    return 0.55*noise(p)+0.26*noise(q)+0.13*noise(r)+0.06*noise(a*r);
}

@fragment fn crystal(in: Ice) -> @location(0) vec4f {
    // Cancel perspective with reciprocal clip w for screen-linear edge
    // distances, including on WebGL2 which lacks noperspective.
    let bary = in.bary * in.clip.w;
    let kind = in.mineral.w;
    let is_opal = kind < 0.5;
    let is_rose = kind > 1.5 && kind < 2.5;
    let is_silver = kind > 2.5;
    let t = frame.time;
    let split = smoothstep(4.,4.29,t);
    let seed = in.normal.w * select(1.,split,kind>0.5 && kind<1.5);
    let p = in.point;
    let view = normalize(vec3f(0.,0.,10.526)-p);
    let n = select(-in.normal.xyz,in.normal.xyz,dot(in.normal.xyz,view)>0.);
    let r = reflect(-view,n);
    let grazing = 1.-clamp(dot(n,view),0.,1.);
    let edge_dist = bary / max(fwidth(bary),vec3f(0.0001));
    let d = min(edge_dist.x,min(edge_dist.y,edge_dist.z));
    let edge = exp(-d/(0.8+0.85*frame.scale));
    let uv = in.mineral.xy+vec2f(-0.58,0.81)*in.mineral.z;
    let footprint = length(fwidth(uv));
    let horizon = r.y+0.39*r.x+0.24*r.z+0.19*sin(9.*seed);
    let light = smoothstep(-0.43,0.75,horizon);
    let flash = pow(max(0.,dot(r,normalize(vec3f(-0.6,0.58,0.52)))),12.);
    let ribbon = exp(-abs(horizon-0.4)*10.);
    var color = mix(vec3f(0.035,0.102,0.202), vec3f(0.55,1.11,1.42),light);
    if is_opal {
        let q = (uv+0.52*r.xy+seed*19.5)*2.4 + vec2f(t*0.11,0.);
        let warp = vec2f(marble(q),marble(q+23.6));
        let swirl = marble(q * 1.67 + (warp-0.5)*4.8);
        let vein = smoothstep(0.45,0.70,swirl);
        let depth = clamp(0.49+0.52*r.y+0.23*r.x+(warp.x-0.5)*1.13,0.,1.);
        let sapphire = mix(vec3f(0.011,0.019,0.089),vec3f(0.092,0.224,0.66),depth);
        let opal = mix(vec3f(0.025,0.61,0.86),vec3f(1.63,0.58,0.78),vein);
        let body = mix(sapphire,opal,smoothstep(0.41,0.65,warp.y));
        let glint = smoothstep(0.88,0.985,noise(q*23.))*0.76;
        color = body*(0.38+0.90*depth) + (0.02+0.63*pow(light,3.8))*vec3f(0.63,0.68,0.93);
        color += vec3f(0.9,0.72,0.87)*glint*(1.-smoothstep(0.006,0.018,footprint));
        color += vec3f(0.43,0.68,0.83)*exp(-abs(swirl-0.48)*72.)*warp.y*0.47;
        color += vec3f(0.76,0.85,1.)*exp(-d/(4.5*frame.scale))*0.45;
        color = mix(color,vec3f(0.11,0.56,0.85)*(0.48+1.21*light),smoothstep(3.13,4.,t));
    } else if is_rose {
        let fold = smoothstep(8.20,8.42,t);
        let heat = smoothstep(8.70,9.45,t);
        let last = smoothstep(10.64,11.7,t);
        let cloud = marble(uv*3.5+r.xy*0.8);
        color = mix(vec3f(0.046,0.083,0.19),vec3f(0.54,0.42,0.55),0.62*cloud+0.38*light);
        color *= 0.44+0.86*light+0.15*cloud;
        color += vec3f(0.72,0.85,0.99)*pow(light,16.)*smoothstep(0.39,0.63,cloud);
        color += vec3f(0.11,0.17,0.24)*ribbon*2.6;
        color = mix(color,vec3f(0.065,0.134,0.275)+vec3f(0.12,0.055,0.021)*cloud,fold*heat*0.67);
        color = mix(color,vec3f(0.98,0.285,0.31)*(0.76+0.42*light),last*0.8);
        let distance = length(in.mineral.xy);
        let flame = smoothstep(0.27,0.73,cloud);
        color+=vec3f(1.10,0.228,0.108)*exp(-distance*distance*4.73)*(0.18+0.92*flame)*heat;
    } else {
        let silver = select(smoothstep(5.9,7.26,t),1.,is_silver);
        let frost = mix(vec3f(0.015,0.28,0.53),vec3f(0.168,0.234,0.365),silver);
        let sky = mix(vec3f(0.011,0.066,0.154),vec3f(0.022,0.043,0.12),silver);
        let refraction = clamp(0.53+0.32*r.z+0.19*cos(37.*seed+1.8*r.x),0.,1.);
        color = mix(sky,frost,refraction)*(0.36+0.73*light)
              + pow(light,4.1)*mix(vec3f(0.65,1.12,1.21),vec3f(1.23,1.17,1.24),silver);
        color += vec3f(0.021,0.21,0.36)*smoothstep(-0.27,0.25,p.z)*(1.-silver)*light;
        if is_silver {
            color += vec3f(0.29,0.18,0.124)*max(0.,-r.y*0.8-r.x*0.28);
        }
        color = mix(vec3f(0.11,0.56,0.85)*(0.48+1.21*light),color,split);
    }
    let faceted = select(0.76,0.52-0.42*smoothstep(10.5,11.55,t),is_rose);
    let spec = 1.68*flash + 0.14*ribbon + 0.80*pow(grazing,3.1);
    let seams = select(split,1.,is_rose || is_opal);
    color += vec3f(0.75,0.89,1.0)*faceted*(spec+edge*seams*select(0.079,0.435*(1.-smoothstep(3.8,4.,t)),is_opal));
    return vec4f(color,1.);
}
