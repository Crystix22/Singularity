package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Drawing;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractSelectionList;
import net.minecraft.client.gui.layouts.LayoutElement;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Coerce;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(AbstractSelectionList.class)
abstract class SelectionListMixin {
    @Inject(method = "extractSelection", at = @At("HEAD"), cancellable = true)
    private void singularity$row(GuiGraphicsExtractor graphics, @Coerce LayoutElement entry, int outline, CallbackInfo info) {
        if (Drawing.row(graphics, entry.getX(), entry.getY(), entry.getWidth(), entry.getHeight(), outline == -1)) {
            info.cancel();
        }
    }
}
