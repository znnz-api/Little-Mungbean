@group(0) @binding(0) var backdrop: texture_2d<f32>;
@group(0) @binding(1) var backdrop_sampler: sampler;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    var out: VertexOut;
    out.position = vec4(p[index], 0.0, 1.0);
    out.uv = p[index] * vec2(0.5, -0.5) + vec2(0.5);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let color = textureSample(backdrop, backdrop_sampler, in.uv);
    // CSS saturate(140%) uses sRGB coefficients, after blur and before the tint.
    let luminance = dot(color.rgb, vec3(0.213, 0.715, 0.072));
    return vec4(clamp(mix(vec3(luminance), color.rgb, 1.4), vec3(0.0), vec3(1.0)), color.a);
}