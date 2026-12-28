package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.TitleLook;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.PlainTextButton;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(PlainTextButton.class)
abstract class PlainTextButtonMixin {
    /** Mojang's copyright line on the title screen, in the same letters as the rest of the small print. */
    @Inject(method = "extractContents", at = @At("HEAD"), cancellable = true)
    private void singularity$smallPrint(GuiGraphicsExtractor graphics, CallbackInfo info) {
        if (TitleLook.smallPrint(graphics, (PlainTextButton) (Object) this)) {
            info.cancel();
        }
    }
}
