#version 330
#extension GL_ARB_separate_shader_objects : require

#include <singularity:soften.glsl>

layout(location = 0) in vec2 texCoord;
layout(location = 0) out vec4 fragColor;

void main() {
    vec2 px = 1.0 / vec2(textureSize(InSampler, 0));
    vec2 a = px * vec2(1.0, 0.0);
    vec2 b = px * vec2(0.0, 1.0);
    vec3 c = pick(texCoord) * 4.0;
    c += (pick(texCoord + a) + pick(texCoord - a) + pick(texCoord + b) + pick(texCoord - b)) * 2.0;
    c += pick(texCoord + a + b) + pick(texCoord - a - b) + pick(texCoord + a - b) + pick(texCoord - a + b);
    fragColor = vec4(c / 16.0 * 0.95, 1.0);
}
