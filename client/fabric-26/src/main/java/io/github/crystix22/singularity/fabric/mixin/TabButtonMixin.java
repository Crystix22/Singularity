package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import io.github.crystix22.singularity.fabric.Drawing;
import net.minecraft.client.gui.ActiveTextCollector;
import net.minecraft.client.gui.components.tabs.MenuTabBar;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(MenuTabBar.MenuTabButton.class)
abstract class TabButtonMixin {
    @WrapOperation(method = "extractLabel", at = @At(value = "INVOKE", target =
        "Lnet/minecraft/client/gui/ActiveTextCollector;acceptScrollingWithDefaultCenter(Lnet/minecraft/network/chat/Component;IIII)V"))
    private void singularity$label(ActiveTextCollector output, Component message, int left, int right, int top, int bottom, Operation<Void> original) {
        if (!Drawing.label(output, message, false, left, right, top, bottom, (left + right) / 2f)) {
            original.call(output, message, left, right, top, bottom);
        }
    }
}
