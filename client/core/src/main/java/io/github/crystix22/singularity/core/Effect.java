package io.github.crystix22.singularity.core;

public final class Effect {
    /** What {@link Canvas#effect} draws. */
    public final Object icon;
    public final String name;
    /** 1 for the weakest. */
    public final int level;
    /** -1 for one that never ends. */
    public final int ticks;

    public Effect(Object icon, String name, int level, int ticks) {
        this.icon = icon;
        this.name = name;
        this.level = level;
        this.ticks = ticks;
    }
}
