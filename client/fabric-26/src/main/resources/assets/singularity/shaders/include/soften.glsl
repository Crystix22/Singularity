uniform sampler2D InSampler;

vec3 pick(vec2 uv) {
    return textureLod(InSampler, uv, 0.0).rgb;
}

// Halves a picture without flickering
vec3 soften(vec2 uv) {
    vec2 px = 0.5 / vec2(textureSize(InSampler, 0));
    return (pick(uv - px) + pick(uv + px * vec2(1.0, -1.0)) + pick(uv + px * vec2(-1.0, 1.0)) + pick(uv + px)) * 0.25;
}
