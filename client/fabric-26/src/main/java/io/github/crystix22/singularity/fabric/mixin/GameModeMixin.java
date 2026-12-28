package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.MultiPlayerGameMode;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.phys.HitResult;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MultiPlayerGameMode.class)
abstract class GameModeMixin {
    @Inject(method = "attack", at = @At("HEAD"))
    private void singularity$hit(Player player, Entity entity, CallbackInfo info) {
        HitResult hit = Minecraft.getInstance().hitResult;
        if (hit != null) {
            Singularity.CLIENT.hit(player.getEyePosition().distanceTo(hit.getLocation()));
        }
    }
}
