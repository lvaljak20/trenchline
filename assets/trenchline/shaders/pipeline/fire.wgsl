// The burning fuel of a flamethrower (src/client/flame.rs), in pixels as the game's own fire is.
// v holds a number of the puff's own in its whole part. The alpha is how much of it is left.
fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.547);
}

fn cloud(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let low = mix(hash(cell), hash(cell + vec2(1.0, 0.0)), s.x);
    let high = mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), s.x);
    return mix(low, high, s.y);
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let own = floor(input.uv.y * 0.5);
    let uv = vec2(input.uv.x, input.uv.y - own * 2.0);
    let p = (floor(uv * 14.0) + 0.5) / 14.0;
    let near = max(1.0 - length(p * 2.0 - 1.0), 0.0);
    let billows = cloud(p * 3.5 + own * 7.31) * 0.65 + cloud(p * 8.0 + own * 3.17) * 0.35;
    let left = input.color.a;
    let heat = near * 1.25 + billows * 0.85 - (1.15 - left * 0.75);
    if (heat <= 0.0) {
        discard;
    }
    // From dark red at the edge to nearly white in the middle, in steps.
    let step = floor(clamp(heat * 2.2, 0.0, 1.0) * 4.0) / 4.0;
    let hot = mix(input.color.rgb * vec3(0.75, 0.38, 0.25), input.color.rgb, step);
    let light = mix(hot, vec3(1.0, 0.93, 0.62), step * step * left);
    return vec4(light, clamp(0.35 + heat * 2.4, 0.0, 0.95) * min(left * 2.5, 1.0));
}
