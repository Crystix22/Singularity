package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.v2.WrapWithCondition;
import io.github.crystix22.singularity.fabric.BlackHole;
import net.minecraft.client.gui.render.GuiRenderer;
import net.minecraft.client.renderer.CubeMap;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(GuiRenderer.class)
abstract class GuiRendererMixin {
    @WrapWithCondition(method = "render", at = @At(value = "INVOKE", target =
        "Lnet/minecraft/client/renderer/CubeMap;render(FF)V"))
    private boolean singularity$panorama(CubeMap panorama, float tilt, float turn) {
        return !BlackHole.draw();
    }
}
