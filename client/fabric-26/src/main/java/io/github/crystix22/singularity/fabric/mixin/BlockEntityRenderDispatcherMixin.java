package io.github.crystix22.singularity.fabric.mixin;

import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.renderer.blockentity.BlockEntityRenderDispatcher;
import net.minecraft.client.renderer.blockentity.state.BlockEntityRenderState;
import net.minecraft.client.renderer.feature.ModelFeatureRenderer;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.phys.Vec3;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(BlockEntityRenderDispatcher.class)
abstract class BlockEntityRenderDispatcherMixin {
    @Shadow
    private Vec3 cameraPos;

    /** Chests, signs, heads and so on. The ones seen from anywhere, like a beacon's beam, always stay. */
    @Inject(method = "tryExtractRenderState", at = @At("HEAD"), cancellable = true)
    private void singularity$tiny(BlockEntity block, float partialTicks, ModelFeatureRenderer.CrumblingOverlay breaking,
                                  boolean seenFromAnywhere, CallbackInfoReturnable<BlockEntityRenderState> info) {
        if (!seenFromAnywhere && Singularity.CLIENT.boost.skips(1, block.getBlockPos().distToCenterSqr(cameraPos))) {
            info.setReturnValue(null);
        }
    }
}
