package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.ModifyExpressionValue;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.renderpearl.api.textures.FilterMode;
import com.mojang.renderpearl.api.textures.GpuSampler;
import io.github.crystix22.singularity.fabric.TitleLook;
import net.minecraft.client.renderer.state.gui.GlyphRenderState;
import org.joml.Matrix3x2fc;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(GlyphRenderState.class)
abstract class GlyphRenderStateMixin {
    @Shadow
    @Final
    private Matrix3x2fc pose;

    /** Letters at an angle, like the yellow text, have rough edges without this. */
    @ModifyExpressionValue(method = "textureSetup", at = @At(value = "INVOKE", target =
        "Lcom/mojang/blaze3d/systems/SamplerCache;getClampToEdge(Lcom/mojang/renderpearl/api/textures/FilterMode;)Lcom/mojang/renderpearl/api/textures/GpuSampler;"))
    private GpuSampler singularity$smooth(GpuSampler sampler) {
        return pose.m01() != 0 && TitleLook.ours() ? RenderSystem.getSamplerCache().getClampToEdge(FilterMode.LINEAR) : sampler;
    }
}
