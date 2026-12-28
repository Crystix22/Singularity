package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.ModifyReturnValue;
import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.ClientClockManager;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(ClientClockManager.ClientClockInstance.class)
abstract class ClockMixin {
    /** The same day, at the hour somebody picked. A day starts at six in the morning. */
    @ModifyReturnValue(method = "totalTicks", at = @At("RETURN"))
    private long singularity$time(long ticks) {
        if (!Singularity.CLIENT.time.on) {
            return ticks;
        }
        return Math.floorDiv(ticks, 24000L) * 24000 + Math.round(Singularity.CLIENT.hour.get() + 18) % 24 * 1000L;
    }
}
