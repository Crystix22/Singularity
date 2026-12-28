package io.github.crystix22.singularity.core.hud;

import java.util.Locale;

/** Remembers the last hits, for the combo and reach modules. */
public final class Hits {
    private static final long FORGET = 3_000_000_000L;

    private int combo;
    private double reach;
    private long last;

    public void hit(double distance) {
        long now = System.nanoTime();
        combo = now - last > FORGET ? 1 : combo + 1;
        reach = distance;
        last = now;
    }

    /** Being hit yourself ends a combo. */
    public void hurt() {
        combo = 0;
    }

    public void leave() {
        combo = 0;
        reach = 0;
    }

    public String combo() {
        return Integer.toString(System.nanoTime() - last > FORGET ? 0 : combo);
    }

    public String reach() {
        return String.format(Locale.ROOT, "%.2f", reach);
    }
}
