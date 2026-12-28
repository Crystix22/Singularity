package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Game;

import java.util.Locale;

/** Blocks per second over the ground. */
public final class Speed extends TextModule {
    private double now;
    private double x = Double.NaN;
    private double z;

    public Speed(Place place) {
        super("speed", "Speed", "How fast you move, in blocks each second", false, place, "blocks/s", "5.6", null);
    }

    @Override
    protected String value(Game game) {
        return String.format(Locale.ROOT, "%.1f", now);
    }

    @Override
    public void tick(Game game) {
        double moved = Double.isNaN(x) ? 0 : Math.hypot(game.x() - x, game.z() - z) * 20;
        x = game.x();
        z = game.z();
        // A teleport is not speed
        if (moved < 400) {
            now += (moved - now) * 0.35;
        }
    }

    @Override
    public void leave() {
        x = Double.NaN;
        now = 0;
    }
}
