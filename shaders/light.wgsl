struct Sprite {
    @builtin(position) clip: vec4f,
    @location(0) c: vec4f,
    @location(1) data: vec4f,
}
@vertex fn sprite(@location(0) xy: vec4f, @location(1) color: vec4f,
    @location(2) data: vec4f) -> Sprite {
    return Sprite(vec4f(to_clip(xy.xy),xy.z,1.),color,data);
}
@fragment fn shine(in: Sprite) -> @location(0) vec4f {
    let p = abs(in.data.xy);
    if in.data.w < 0.5 {
        return in.c * exp(-p.y*p.y*in.data.z);
    }
    let r = length(p);
    let v = max(p.x,p.y);
    let d = min(p.x,p.y);
    let spikes = exp(-v*3.1-d*95.)*(1.-v)*in.data.z;
    let glow = exp(-r*r*160.)*0.92 + 0.32*exp(-r*5.9) + spikes;
    // Fade the tail before the edge of its quad, most visible on a dark sky.
    return vec4f(in.c.rgb*glow*(1.-smoothstep(0.67,1.,r)),1.);
}
