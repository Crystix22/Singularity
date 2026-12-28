package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Drawing;
import net.minecraft.client.gui.ActiveTextCollector;
import net.minecraft.client.gui.components.StringWidget;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(StringWidget.class)
abstract class StringWidgetMixin {
    /** Titles. Ours are drawn in the middle of the place Minecraft made for them. */
    @Inject(method = "visitLines", at = @At("HEAD"), cancellable = true)
    private void singularity$title(ActiveTextCollector output, CallbackInfo info) {
        StringWidget me = (StringWidget) (Object) this;
        if (Drawing.label(output, me.getMessage(), true, me.getX(), me.getRight(), me.getY(), me.getBottom(), me.getX() + me.getWidth() / 2f)) {
            info.cancel();
        }
    }
}
