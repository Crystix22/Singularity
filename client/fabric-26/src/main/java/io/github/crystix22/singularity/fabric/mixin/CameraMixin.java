package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.ModifyReturnValue;
import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.Camera;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(Camera.class)
abstract class CameraMixin {
    /** Worked out once a frame, so the zoom moves along here too. */
    @ModifyReturnValue(method = "calculateFov", at = @At("RETURN"))
    private float singularity$zoom(float fov) {
        Singularity.CLIENT.frame(Singularity.GAME, Singularity.free());
        float power = Singularity.CLIENT.zoom.power();
        return power == 1 ? fov : (float) Math.toDegrees(2 * Math.atan(Math.tan(Math.toRadians(fov) / 2) / power));
    }
}
