package io.github.crystix22.singularity.core.play;

import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Setting;

/** A module that is only a switch and some settings. Each Minecraft version does the work. */
public final class Simple extends Module {
    public Simple(String id, String name, String about, Kind kind, Setting... settings) {
        this(id, name, about, kind, false, settings);
    }

    public Simple(String id, String name, String about, Kind kind, boolean usuallyOn, Setting... settings) {
        super(id, name, about, kind, usuallyOn);
        add(settings);
    }
}
