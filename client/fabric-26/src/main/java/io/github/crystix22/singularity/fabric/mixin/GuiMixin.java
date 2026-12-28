package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.video.VideoScreen;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.screens.Screen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyVariable;

/** Our video settings open wherever Minecraft or Sodium would open theirs. */
@Mixin(Gui.class)
abstract class GuiMixin {
    @ModifyVariable(method = "setScreen", at = @At("HEAD"), argsOnly = true)
    private Screen singularity$videoSettings(Screen wanted) {
        return VideoScreen.instead(wanted);
    }
}
