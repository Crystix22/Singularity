package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import io.github.crystix22.singularity.fabric.Drawing;
import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.client.gui.Hud;
import net.minecraft.resources.Identifier;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(Hud.class)
abstract class HudMixin {
    /** Only the crosshair itself. When it shows, and the attack indicator, stay Minecraft's business. */
    @WrapOperation(method = "extractCrosshair", at = @At(value = "INVOKE", ordinal = 0, target =
        "Lnet/minecraft/client/gui/GuiGraphicsExtractor;blitSprite(Lnet/minecraft/client/gui/GuiPipeline;Lnet/minecraft/resources/Identifier;IIII)V"))
    private void singularity$crosshair(GuiGraphicsExtractor graphics, GuiPipeline pipeline, Identifier sprite, int x, int y,
                                       int width, int height, Operation<Void> original) {
        if (Singularity.CLIENT.crosshair.on) {
            Drawing.crosshair(graphics);
        } else {
            original.call(graphics, pipeline, sprite, x, y, width, height);
        }
    }
}
