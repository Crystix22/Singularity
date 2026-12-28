#version 330
#extension GL_ARB_separate_shader_objects : require

#include <singularity:hole.glsl>
#include <singularity:soften.glsl>

// Shafts of light, made by smearing the glow away from the hole
layout(location = 0) in vec2 texCoord;
layout(location = 0) out vec4 fragColor;

void main() {
    vec2 stride = (Centre / Size - texCoord) / 44.0;
    vec2 p = texCoord + stride * fract(sin(dot(gl_FragCoord.xy, vec2(12.9, 78.2))) * 43758.5);
    vec3 c = vec3(0.0);
    float w = 1.0;
    for (int i = 0; i < 40; i++) {
        c += min(pick(p), vec3(2.6)) * w;
        w *= 0.952;
        p += stride;
    }
    fragColor = vec4(c / 40.0, 1.0);
}
