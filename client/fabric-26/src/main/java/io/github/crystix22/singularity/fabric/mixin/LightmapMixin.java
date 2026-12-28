package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.LightmapRenderStateExtractor;
import net.minecraft.client.renderer.state.LightmapRenderState;
import net.minecraft.world.effect.MobEffects;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(LightmapRenderStateExtractor.class)
abstract class LightmapMixin {
    /** The same as night vision. The warden's darkness still works, because that is part of the fight. */
    @Inject(method = "extract", at = @At("RETURN"))
    private void singularity$bright(LightmapRenderState state, float partialTicks, CallbackInfo info) {
        Minecraft minecraft = Minecraft.getInstance();
        if (Singularity.CLIENT.fullbright.on && minecraft.player != null && !minecraft.player.hasEffect(MobEffects.DARKNESS)) {
            state.nightVisionEffectIntensity = 1;
        }
    }
}
