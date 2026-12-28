package io.github.crystix22.singularity.fabric.mixin;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Options;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(KeyMapping.class)
abstract class KeyMappingMixin {
    @Inject(method = "set", at = @At("HEAD"))
    private static void singularity$key(InputConstants.Key key, boolean down, CallbackInfo info) {
        Singularity.key(key.getName(), down);
        Options options = Minecraft.getInstance().options;
        if (options.keySprint.matches(key)) {
            Singularity.CLIENT.sprint.sprintKey(down);
        }
        if (options.keyShift.matches(key)) {
            Singularity.CLIENT.sprint.sneakKey(down);
        }
    }

    @Inject(method = "click", at = @At("HEAD"))
    private static void singularity$click(InputConstants.Key key, CallbackInfo info) {
        Options options = Minecraft.getInstance().options;
        if (options.keyAttack.matches(key)) {
            Singularity.CLIENT.click(false);
        }
        if (options.keyUse.matches(key)) {
            Singularity.CLIENT.click(true);
        }
    }
}
