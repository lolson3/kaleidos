struct Output {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
}
@vertex fn vertex(@location(0) position: vec3f, @location(1) color: vec3f) -> Output {
    return Output(vec4f(position, 1.), color);
}
@fragment fn fragment(in: Output) -> @location(0) vec4f {
    return vec4f(in.color, 1.);
}
