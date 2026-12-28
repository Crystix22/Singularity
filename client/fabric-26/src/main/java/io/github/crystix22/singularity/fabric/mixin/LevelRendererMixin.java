package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.renderer.LevelRenderer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArg;

@Mixin(LevelRenderer.class)
abstract class LevelRendererMixin {
    private static final String LINES = "Lnet/minecraft/client/renderer/LevelRenderer;submitHitOutline("
        + "Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/SubmitNodeCollector;"
        + "Lnet/minecraft/client/renderer/rendertype/RenderType;"
        + "Lnet/minecraft/client/renderer/state/level/BlockOutlineRenderState;IFZ)V";

    @ModifyArg(method = "submitBlockOutline", index = 4, at = @At(value = "INVOKE", ordinal = 1, target = LINES))
    private int singularity$colour(int colour) {
        return Singularity.CLIENT.outline.on ? Singularity.CLIENT.outline.argb() : colour;
    }

    @ModifyArg(method = "submitBlockOutline", index = 5, at = @At(value = "INVOKE", ordinal = 1, target = LINES))
    private float singularity$width(float width) {
        return Singularity.CLIENT.outline.on ? Singularity.CLIENT.outline.width() : width;
    }
}
