package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.renderer.culling.Frustum;
import net.minecraft.client.renderer.entity.EntityRenderDispatcher;
import net.minecraft.world.entity.Display;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.decoration.ItemFrame;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(EntityRenderDispatcher.class)
abstract class EntityRenderDispatcherMixin {
    @Inject(method = "shouldRender", at = @At("HEAD"), cancellable = true)
    private void singularity$tiny(Entity entity, Frustum frustum, double x, double y, double z, float partialTicks,
                                  CallbackInfoReturnable<Boolean> info) {
        double size = Math.max(entity.getBbWidth(), entity.getBbHeight());
        if (Singularity.CLIENT.boost.skips(size, entity.distanceToSqr(x, y, z)) && !singularity$matters(entity)) {
            info.setReturnValue(false);
        }
    }

    /** Other players, anything flying at you, signs made by servers and pictures made of maps always stay. */
    @Unique
    private static boolean singularity$matters(Entity entity) {
        return entity instanceof Player || entity instanceof Projectile || entity instanceof Display
            || entity.isCurrentlyGlowing() || entity.hasCustomName()
            || entity instanceof ItemFrame frame && frame.hasFramedMap();
    }
}
