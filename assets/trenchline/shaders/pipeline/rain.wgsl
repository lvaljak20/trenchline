// Rain and snow that src/client/rain.rs draws where the mod's blocks are a roof.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let drop = pipeline_texture(input.uv);
    return vec4(drop.rgb * input.color.rgb, drop.a * input.color.a);
}
