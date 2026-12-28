package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleEngine;
import net.minecraft.client.particle.ParticleRenderType;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.util.concurrent.ThreadLocalRandom;

@Mixin(ParticleEngine.class)
abstract class ParticleEngineMixin {
    @Inject(method = "add", at = @At("HEAD"), cancellable = true)
    private void singularity$fewer(Particle particle, CallbackInfo info) {
        if (particle.getGroup() == ParticleRenderType.SINGLE_QUADS
            && Singularity.CLIENT.boost.skipsParticle(ThreadLocalRandom.current().nextFloat())) {
            info.cancel();
        }
    }
}
