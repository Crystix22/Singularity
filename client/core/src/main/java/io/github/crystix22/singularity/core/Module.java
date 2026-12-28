package io.github.crystix22.singularity.core;

import io.github.crystix22.singularity.core.setting.Setting;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;

/** One feature that can be turned on and off. */
public abstract class Module {
    public enum Kind {
        HUD("HUD"), PLAY("Gameplay"), LOOK("Visual"), MENUS("Menus");

        public final String name;

        Kind(String name) {
            this.name = name;
        }
    }

    /** Its name in the saved file, so never change one. */
    public final String id;
    public final String name;
    public final String about;
    public final Kind kind;
    public final boolean usuallyOn;
    public boolean on;
    private final List<Setting> settings = new ArrayList<>();

    protected Module(String id, String name, String about, Kind kind, boolean usuallyOn) {
        this.id = id;
        this.name = name;
        this.about = about;
        this.kind = kind;
        this.usuallyOn = usuallyOn;
        this.on = usuallyOn;
    }

    protected final void add(Setting... more) {
        settings.addAll(Arrays.asList(more));
    }

    public final List<Setting> settings() {
        return Collections.unmodifiableList(settings);
    }

    /** Runs 20 times a second in a world, also while it is off. */
    public void tick(Game game) {
    }

    /** Forget everything about the last world. */
    public void leave() {
    }
}
