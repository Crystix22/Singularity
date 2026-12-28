package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.v2.WrapWithCondition;
import io.github.crystix22.singularity.fabric.BlackHole;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.client.renderer.Panorama;
import net.minecraft.resources.Identifier;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(Panorama.class)
abstract class PanoramaMixin {
    /** The shade over Minecraft's pictures is not needed over the black hole. */
    @WrapWithCondition(method = "extractRenderState", at = @At(value = "INVOKE", target =
        "Lnet/minecraft/client/gui/GuiGraphicsExtractor;blit(Lnet/minecraft/client/gui/GuiPipeline;Lnet/minecraft/resources/Identifier;IIFFIIIIII)V"))
    private boolean singularity$shade(GuiGraphicsExtractor graphics, GuiPipeline pipeline, Identifier texture, int x, int y, float u, float v,
                                      int width, int height, int regionWidth, int regionHeight, int textureWidth, int textureHeight) {
        return !BlackHole.on();
    }
}
