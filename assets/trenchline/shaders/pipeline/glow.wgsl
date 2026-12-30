// Light that src/client/glow.rs adds to the frame. The whole part of u over 2 says what it is:
// 0 a round glow, 1 a streak that is brightest at v = 1, 2 a beam that fades towards v = 1.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let kind = floor(input.uv.x * 0.5);
    let p = vec2(input.uv.x - kind * 2.0, input.uv.y) * 2.0 - 1.0;
    let side = max(1.0 - abs(p.x), 0.0);
    var halo = 0.0;
    var core = 0.0;
    if (kind < 0.5) {
        let near = max(1.0 - length(p), 0.0);
        halo = near * near * near * 0.75;
        core = smoothstep(0.80, 0.93, near);
    } else if (kind < 1.5) {
        let along = clamp(input.uv.y, 0.0, 1.0);
        halo = side * side * side * along * along * 0.8;
        core = smoothstep(0.72, 0.92, side) * smoothstep(0.1, 0.9, along);
    } else {
        let left = clamp(1.0 - input.uv.y, 0.0, 1.0);
        halo = side * side * (0.12 + 0.88 * left * left);
    }
    let light = input.color.rgb * halo + mix(input.color.rgb, vec3(1.0), 0.75) * core;
    return vec4(light, input.color.a);
}
