struct Camera { right: vec4f, up: vec4f, depth: vec4f }
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var pages: texture_2d_array<f32>;
@group(0) @binding(2) var filtering: sampler;
struct Output {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) params: vec4f,
    @location(3) edge: vec4f,
}
@vertex fn vertex(@location(0) p:vec3f,@location(1) uv:vec2f,@location(2) color:vec4f,
                  @location(3) params:vec4f,@location(4) edge:vec4f)->Output{
    let q=vec4f(p,1.);
    return Output(vec4f(dot(q,camera.right),dot(q,camera.up),dot(q,camera.depth),1.),uv,color,params,edge);
}
@fragment fn fragment(i:Output)->@location(0) vec4f{
    let dx=dpdx(i.uv);
    let dy=dpdy(i.uv);
    let distance_px=min(i.uv,1.-i.uv)/max(fwidth(i.uv),vec2f(0.00001));
    if i.params.x==0. {return i.color;}
    if i.params.x==1. {
        // Proposed addition, edit or removal. Reserve the top right margin.
        let d=(i.uv-vec2f(.90,.101))*768.;
        let code=i.params.w;
        let opacity=i.params.z;
        let h=abs(d.y)<3. && abs(d.x)<17.;
        let v=abs(d.x)<3. && abs(d.y)<17.;
        if code==1. && (h || v){return vec4f(.01,.32,.22,opacity);}
        if code==2. && abs(d.x+d.y)<4. && abs(d.x)<13.{return vec4f(.54,.23,.01,opacity);}
        if code==3. && h{return vec4f(.62,.09,.06,opacity);}
        let glyph=textureSampleGrad(pages,filtering,i.uv,i32(i.params.y),dx,dy);
        if glyph.a==0. {discard;}
        return vec4f(glyph.rgb/glyph.a,opacity*(1.-pow(1.-glyph.a,1.8)));
    }
    let stroke=1.-smoothstep(i.params.z-.55,i.params.z+.55,min(distance_px.x,distance_px.y));
    let ink=stroke*i.edge.a;
    let a=ink+i.color.a*(1.-ink);
    return vec4f(mix(i.color.rgb,i.edge.rgb,ink/max(.00001,a)),a);
}
