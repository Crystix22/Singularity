package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Drawing;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.resources.Identifier;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Every button and bar is a picture drawn from here, also those of other mods. */
@Mixin(GuiGraphicsExtractor.class)
abstract class GuiGraphicsMixin {
    @Inject(method = "blitSprite(Lnet/minecraft/client/gui/GuiPipeline;Lnet/minecraft/resources/Identifier;IIIII)V", at = @At("HEAD"), cancellable = true)
    private void singularity$sprite(GuiPipeline pipeline, Identifier sprite, int x, int y, int width, int height, int colour, CallbackInfo info) {
        if (Drawing.sprite((GuiGraphicsExtractor) (Object) this, sprite, x, y, width, height, colour)) {
            info.cancel();
        }
    }

    @Inject(method = "innerBlit(Lnet/minecraft/client/gui/GuiPipeline;Lnet/minecraft/resources/Identifier;IIIIFFFFI)V", at = @At("HEAD"), cancellable = true)
    private void singularity$picture(GuiPipeline pipeline, Identifier texture, int x0, int x1, int y0, int y1,
                                     float u0, float u1, float v0, float v1, int colour, CallbackInfo info) {
        if (Drawing.picture((GuiGraphicsExtractor) (Object) this, texture, x0, x1, y0, y1)) {
            info.cancel();
        }
    }
}
