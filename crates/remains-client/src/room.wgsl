struct Params {
    viewport: vec2f,
    marker: vec2f,
    time: f32,
    paused: f32,
    srgb: f32,
    height: f32,
    options: vec4f,
    camera: vec4f,
    platform: vec4f,
}
@group(0) @binding(0) var<uniform> u: Params;
@group(0) @binding(1) var<storage, read> data: array<u32>;
@group(0) @binding(2) var materials: texture_2d<f32>;
@group(0) @binding(3) var bilinear: sampler;

@group(0) @binding(4) var player: texture_2d<f32>;

@group(0) @binding(5) var water: texture_2d<f32>;

@group(0) @binding(6) var boxes: texture_2d<f32>;

fn room_objects(p:vec2f,base:vec3f,debug:bool)->vec3f {
    var rgb=base;
    let count=u32(bitcast<f32>(data[3504u]));
    for(var i=0u;i<count;i++){
        let k=3505u+i*4u;
        let delta=p-bitcast<vec2f>(vec2u(data[k],data[k+1u]));
        if debug {
            let size=bitcast<vec2f>(vec2u(data[k+2u],data[k+3u]));
            let d=abs(delta+vec2f(0.,size.y*0.5))-size*0.5;
            if all(d<vec2f(0.)){rgb=select(mix(rgb,amber,0.28),amber,any(d>vec2f(-2.)));}
        }else{
            let local=delta+vec2f(64.,112.);
            if all(local>=vec2f(0.5)) && all(local<vec2f(127.5)){
                let cell=vec2f(f32(i%8u),f32(i/8u));
                let texel=textureSampleLevel(boxes,bilinear,(cell*128.+local)/vec2f(1024.,512.),0.);
                rgb=texel.rgb+rgb*(1.-texel.a);
            }
        }
    }
    return rgb;
}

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
    if (tile & 4u) != 0u && q.y < 3.0 {col = mix(col,amber,select(1.0,0.55,u.options.x>0.0));}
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

fn player_sample(p:vec2f) -> vec4f {
    let local = (p - u.marker) * vec2f(u.options.y, 1.0) + u.options.zw;
    let uv = local / vec2f(textureDimensions(player));
    if all(uv >= vec2f(0.0)) && all(uv < vec2f(1.0)) {
        return textureSampleLevel(player,bilinear,uv,0.0);
    }
    return vec4f(0.0);
}

fn scene(p:vec2f) -> vec3f {
    let cell=vec2i(floor(p/40.0));
    let index=cell.y*48+cell.x;
    let tile=data[index];
    let q=p-vec2f(cell)*40.0;
    let top=f32((tile>>4u)&3u)*10.0;
    let opaque=solid(index) && q.y>=top;
    let tex=textureSampleLevel(materials,bilinear,p/vec2f(1920.0,1000.0),0.0);
    var color=tex.rgb+night*(1.0-tex.a);
    if !opaque {
        var edge=32.0;
        if cell.y>0 && solid(index-48) {edge=min(edge,q.y*0.78);}
        if cell.y<24 && solid(index+48) {edge=min(edge,40.0-q.y);}
        if cell.x>0 && solid(index-1) {edge=min(edge,q.x);}
        if cell.x<47 && solid(index+1) {edge=min(edge,40.0-q.x);}
        color*=0.62+0.38*smoothstep(0.0,27.0,edge);
    } else if cell.y>0 && (!solid(index-48) || top>0.0) {
        color+=vec3f(0.11,0.105,0.08)*(1.0-smoothstep(0.0,2.5,q.y-top));
    }

    color=room_objects(p,color,false);
    let light=(p-u.marker+vec2f(0.0,42.0))/vec2f(315.0,245.0);
    color*=vec3f(0.85,0.90,0.95)+vec3f(0.38,0.33,0.25)*exp(-dot(light,light));
    let deck=p-u.platform.xy;
    if u.platform.w>0.0 && all(deck>=vec2f(0.0)) && deck.x<u.platform.z && deck.y<13.0 {
        let stripe=fract((deck.x+deck.y)/18.0)<0.5;
        color=select(vec3f(0.12,0.15,0.16),vec3f(0.82,0.54,0.16),stripe);
        if deck.y<2.0 {color=paper;}
        if deck.y>9.0 {color=night;}
    }
    if all(abs(p-u.marker)<vec2f(96.0,145.0)) {
        let shadow=player_sample(p-vec2f(5.0,6.0));
        if !opaque {color*=1.0-0.36*shadow.a;}
        let sprite=player_sample(p);
        color=sprite.rgb+color*(1.0-sprite.a);
    }
    if !opaque && (tile&256u)!=0u {
        let surface=cell.y==0 || (data[max(0,index-48)]&259u)==0u;
        let wave=sin(p.x*0.072-u.time*2.7)+0.45*sin(p.x*0.15+u.time*3.1);
        let y=select(q.y,40.0+clamp(q.y-wave,0.5,39.5),surface);
        let fluid=textureSampleLevel(water,bilinear,vec2f(q.x/40.0,y/80.0),0.0);
        let depth=select(1.0,smoothstep(0.0,22.0,q.y),surface);
        color=color*(1.0-fluid.a*0.49)+fluid.rgb*(0.44-depth*0.15);
        if surface {color+=vec3f(0.24,0.36,0.38)*(1.0-smoothstep(0.0,1.7,abs(q.y-1.5-wave)));}
    }
    return color;
}

fn play_view(pos:vec2f) -> vec3f {
    let world=pos/u.camera.z+u.camera.xy;
    var color=night;
    if all(world>=vec2f(0.0)) && all(world<vec2f(1920.0,1000.0)){
        color=scene(world);
        let radial=pos/u.viewport-0.5;
        color*=1.0-0.48*dot(radial,radial);
    }
    let scale=min(u.viewport.x/1280.0,u.viewport.y/800.0);
    let ui=(pos-0.5*u.viewport)/scale;
    if u.paused>0.0 {
        color*=0.43;
        if text_pixel(ui+vec2f(70.0,65.0),4u,4.0){color=paper;}
        if text_pixel(ui+vec2f(150.0,10.0),1u,2.0){color=mint;}
        if text_pixel(ui+vec2f(365.0,-32.0),2u,2.0){color=paper;}
        if text_pixel(ui+vec2f(145.0,-68.0),5u,2.0){color=amber;}
    }
    return color;
}

@fragment fn fragment(@builtin(position) pos:vec4f) -> @location(0) vec4f {
    if u.options.x>0.0 {
        var rgb=play_view(pos.xy);
        if u.srgb>0.0 {rgb=pow(rgb,vec3f(2.2));}
        return vec4f(rgb,1.0);
    }
    let scale = min(u.viewport.x/1280.0,u.viewport.y/800.0);
    let p = (pos.xy - u.viewport*0.5)/scale + vec2f(640.0,400.0);
    let m = p-vec2f(64.0,100.0);
    var col = night;
    let border = abs(m-vec2f(576.0,300.0))-vec2f(576.0,300.0);
    if all(border<vec2f(2.0)) {col=vec3f(0.22,0.38,0.4);}
    if all(m>=vec2f(0.0)) && all(m<vec2f(1152.0,600.0)) {col=room_objects(m/0.6,map_color(m),true);}
    let deck=m/0.6-u.platform.xy;
    if u.platform.w>0.0 && all(deck>=vec2f(0.0)) && deck.x<u.platform.z && deck.y<10.0 {col=amber;}
    if all(border>vec2f(-12.0)) && all(border<vec2f(3.0)) && any(border>=vec2f(0.0)) {col=mint;}
    if text_pixel(p-vec2f(64.0,40.0),0u,4.0) {col=paper;}
    if text_pixel(p-vec2f(268.0,50.0),1u,2.0) {col=mint;}
    if text_pixel(p-vec2f(64.0,740.0),2u,2.0) {col=paper;}
    if text_pixel(p-vec2f(1072.0,48.0),select(3u,4u,u.paused>0.0),2.0) {
        col=select(mint,amber,u.paused>0.0);
    }
    if text_pixel(p-vec2f(884.0,740.0),5u,2.0) {col=amber;}
    if u.srgb>0.0 {col=pow(col,vec3f(2.2));}
    return vec4f(col,1.0);
}
