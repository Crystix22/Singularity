package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Drawing;
import net.minecraft.client.gui.ActiveTextCollector;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(AbstractWidget.class)
abstract class AbstractWidgetMixin {
    @Inject(method = "extractScrollingStringOverContents", at = @At("HEAD"), cancellable = true)
    private void singularity$label(ActiveTextCollector output, Component message, int margin, CallbackInfo info) {
        AbstractWidget me = (AbstractWidget) (Object) this;
        if (Drawing.label(output, message, false, me.getX() + margin, me.getRight() - margin, me.getY(), me.getBottom(), me.getX() + me.getWidth() / 2f)) {
            info.cancel();
        }
    }
}
