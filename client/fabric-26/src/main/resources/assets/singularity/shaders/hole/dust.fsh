#version 330
#extension GL_ARB_separate_shader_objects : require

layout(location = 0) in vec2 at;
layout(location = 1) in vec4 tint;
layout(location = 0) out vec4 fragColor;

void main() {
    float r = length(at);
    if (r > 1.0) {
        discard;
    }
    fragColor = vec4(tint.rgb * tint.a * pow(1.0 - r, 2.2), 0.0);
}
