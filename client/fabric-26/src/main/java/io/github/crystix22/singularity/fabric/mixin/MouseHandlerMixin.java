package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.input.MouseButtonInfo;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MouseHandler.class)
abstract class MouseHandlerMixin {
    private static final String TURN = "Lnet/minecraft/client/player/LocalPlayer;turn(DD)V";

    @Inject(method = "onButton", at = @At("HEAD"))
    private void singularity$button(long window, MouseButtonInfo button, int action, CallbackInfo info) {
        if (action == 1) {
            Singularity.GAME.buttons.add(button.button());
        } else {
            Singularity.GAME.buttons.remove(button.button());
        }
    }

    @Inject(method = "onScroll", at = @At("HEAD"), cancellable = true)
    private void singularity$scroll(long window, double across, double amount, CallbackInfo info) {
        if (Singularity.free() && Singularity.CLIENT.zoom.scroll(amount)) {
            info.cancel();
        }
    }

    /** The closer you look, the slower you turn. */
    @ModifyArg(method = "turnPlayer", index = 0, at = @At(value = "INVOKE", target = TURN))
    private double singularity$turnX(double x) {
        return x / Singularity.CLIENT.zoom.power();
    }

    @ModifyArg(method = "turnPlayer", index = 1, at = @At(value = "INVOKE", target = TURN))
    private double singularity$turnY(double y) {
        return y / Singularity.CLIENT.zoom.power();
    }
}
