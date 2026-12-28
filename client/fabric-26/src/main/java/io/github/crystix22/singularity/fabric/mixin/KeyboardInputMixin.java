package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.core.play.Sprint;
import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.player.ClientInput;
import net.minecraft.client.player.KeyboardInput;
import net.minecraft.world.entity.player.Input;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(KeyboardInput.class)
abstract class KeyboardInputMixin extends ClientInput {
    @Inject(method = "tick", at = @At("RETURN"))
    private void singularity$toggles(CallbackInfo info) {
        Sprint toggles = Singularity.CLIENT.sprint;
        toggles.check(Singularity.GAME);
        Input now = keyPresses;
        keyPresses = new Input(now.forward(), now.backward(), now.left(), now.right(), now.jump(),
            now.shift() || toggles.sneaking(), now.sprint() || toggles.sprinting());
    }
}
