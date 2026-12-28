package io.github.crystix22.singularity.fabric.mixin;

import net.minecraft.client.OptionInstance;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

import java.util.function.Function;

@Mixin(OptionInstance.class)
public interface OptionInstanceAccess<T> {
    @Accessor("caption")
    Component singularity$name();

    /** What to write on the button for a value, usually with the name in front. */
    @Accessor("toString")
    Function<T, Component> singularity$words();

    @Accessor("tooltip")
    OptionInstance.TooltipSupplier<T> singularity$tooltip();

    @Accessor("initialValue")
    T singularity$usual();
}
