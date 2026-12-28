#version 330
#extension GL_ARB_separate_shader_objects : require

#include <singularity:hole.glsl>
#include <singularity:soften.glsl>

// Only what is bright enough to glow
layout(location = 0) in vec2 texCoord;
layout(location = 0) out vec4 fragColor;

void main() {
    vec3 c = soften(texCoord);
    float l = max(c.r, max(c.g, c.b));
    fragColor = vec4(c * ss(0.45, 1.8, l) * min(1.0, 14.0 / max(l, 0.01)), 1.0);
}
