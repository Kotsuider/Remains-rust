struct Params {
    viewport: vec2f,
    marker: vec2f,
    time: f32,
    paused: f32,
    srgb: f32,
    height: f32,
}
@group(0) @binding(0) var<uniform> u: Params;
@group(0) @binding(1) var<storage, read> data: array<u32>;

@vertex fn vertex(@builtin(vertex_index) id: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((id << 1u) & 2u), f32(id & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

const mint = vec3f(0.40, 0.95, 0.79);
const amber = vec3f(1.0, 0.74, 0.33);
const paper = vec3f(0.82,0.90,0.89);
const night = vec3f(0.043,0.073,0.094);

fn solid(i: i32) -> bool {
    return (data[max(0,i)] & 3u) != 0u;
}

fn map_color(p: vec2f) -> vec3f {
    let cell = vec2i(floor(p / 24.0));
    let index = cell.y * 48 + cell.x;
    let tile = data[index];
    let top = f32((tile >> 4u) & 3u)*6.0;
    let base = select(0u,tile & 3u,p.y-f32(cell.y)*24.0>=top);
    let q = p - vec2f(cell) * 24.0;
    var col = vec3f(0.073,0.14,0.17);
    if base == 1u {
        col = vec3f(0.10,0.19,0.22);
        if (i32(p.x + p.y) % 10) < 2 {col += vec3f(0.026);}
    } else if base != 0u {
        col = select(vec3f(0.26,0.46,0.48), vec3f(0.43,0.54,0.52),base==3u);
        if q.y < top+2.0 {col += vec3f(0.08);}
    }
    if min(q.x,q.y) < 1.0 {col *= 0.72;}
    if base != 0u {
        if (q.y < top+2.0 && cell.y>0 && !solid(index-48)) ||
           (q.y >= 22.0 && cell.y<24 && !solid(index+48)) ||
           (q.x < 2.0 && cell.x>0 && !solid(index-1)) ||
           (q.x >= 22.0 && cell.x<47 && !solid(index+1)) {col = mint*0.85;}
    }
    if (tile & 256u)!=0u && base==0u {
        let wave = sin(p.x*0.12-u.time*3.0);
        col=mix(col,vec3f(0.05,0.43,0.68),0.65+0.035*wave);
        if (index<48 || (data[index-48]&256u)==0u) && q.y<2.0+wave {col=vec3f(0.39,0.85,1.0);}
    }
    if (tile & 192u)!=0u {
        let fraction=select(q.x/24.0,1.0-q.x/24.0,(tile&64u)!=0u);
        let ramp=mix(top,24.0,fraction);
        if abs(q.y-ramp)<1.9 {col=amber;}
    }
    if (tile & 8u) != 0u && abs(q.x-12.0)<7.0 {
        if abs(q.x-12.0)>5.0 || (i32(q.y)%8)<2 {col = amber*0.85;}
    }
    if (tile & 4u) != 0u && q.y < 3.0 {col = amber;}
    let half = vec2f(15.0,u.height*0.3);
    let delta = p - u.marker*0.6 + vec2f(0.0,half.y);
    let d = abs(delta)-half;
    let edge = max(d.x,d.y);
    col += amber * (0.24 * exp(-0.11*abs(edge)));
    if edge <= 0.0 {
        col = mix(col,amber,0.4);
        if edge > -2.0 || length(delta)<2.5 {col=amber;}
    }
    if d.y > 0.0 && delta.y<0.0 && d.y<4.0 && abs(delta.x)<3.0 {
        col=amber;
    }
    return col;
}

// The HUD uses five columns per glyph, plus one blank column.
fn text_pixel(p:vec2f, row:u32, scale:f32) -> bool {
    let v = floor(p/scale);
    if any(v<vec2f(0.0)) || v.x>=384.0 || v.y>=7.0 {return false;}
    return (data[1200u + row*384u + u32(v.x)] & (1u << u32(v.y))) != 0u;
}

@fragment fn fragment(@builtin(position) pos:vec4f) -> @location(0) vec4f {
    let scale = min(u.viewport.x/1280.0,u.viewport.y/800.0);
    let p = (pos.xy - u.viewport*0.5)/scale + vec2f(640.0,400.0);
    let m = p-vec2f(64.0,100.0);
    var col = night;
    let border = abs(m-vec2f(576.0,300.0))-vec2f(576.0,300.0);
    if all(border<vec2f(2.0)) {col=vec3f(0.22,0.38,0.4);}
    if all(m>=vec2f(0.0)) && all(m<vec2f(1152.0,600.0)) {col=map_color(m);}
    if all(border>vec2f(-12.0)) && all(border<vec2f(3.0)) && any(border>=vec2f(0.0)) {col=mint;}
    if text_pixel(p-vec2f(64.0,40.0),0u,4.0) {col=paper;}
    if text_pixel(p-vec2f(268.0,50.0),1u,2.0) {col=mint;}
    if text_pixel(p-vec2f(64.0,740.0),2u,2.0) {col=paper;}
    if text_pixel(p-vec2f(1072.0,48.0),select(3u,4u,u.paused>0.0),2.0) {
        col=select(mint,amber,u.paused>0.0);
    }
    if text_pixel(p-vec2f(1000.0,740.0),5u,2.0) {col=amber;}
    if u.srgb>0.0 {col=pow(col,vec3f(2.2));}
    return vec4f(col,1.0);
}
