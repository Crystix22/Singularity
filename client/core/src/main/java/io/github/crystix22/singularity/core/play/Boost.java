package io.github.crystix22.singularity.core.play;

import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

/** Leaves out what is too small on the screen to notice. By default only as much as it takes to reach the FPS you want. */
public final class Boost extends Module {
    /** How many blocks tall something must be for every block it is away, or it is left out. */
    private static final float[] SMALLEST = {0.008f, 0.014f, 0.022f};
    private static final float[] FEWER = {0.4f, 0.65f, 0.85f};
    /** Ticks between looking at the FPS. Minecraft counts them once a second. */
    private static final int WAIT = 20;

    private final Choice strength = new Choice("strength", "Strength", "Light", "Medium", "Strong").usually(1);
    private final Switch auto = new Switch("auto", "Only when FPS is low", true);
    private final Slider goal = new Slider("goal", "FPS to aim for", 30, 360, 10, "", 140);
    private final Switch particles = new Switch("particles", "Fewer particles", true);

    /** How much of the strength is in use, from 0 to 1. */
    private float level;
    private int ticks;
    private float cut;

    public Boost() {
        super("boost", "FPS boost", "Skips things too small to notice when your FPS is low", Kind.PLAY, true);
        add(strength, auto, goal, particles);
    }

    @Override
    public void tick(Game game) {
        if (!auto.on) {
            level = 1;
        } else if (++ticks >= WAIT) {
            ticks = 0;
            // Never wait for more than the game is allowed to reach
            float wanted = Math.min(goal.get(), game.mostFps() * 0.95f);
            if (game.fps() < wanted * 0.95f) {
                level = Math.min(1, level + 0.25f);
            } else if (game.fps() > wanted * 1.2f || game.fps() >= game.mostFps() * 0.95f) {
                level = Math.max(0, level - 0.05f);
            }
        }
    }

    /** Once a frame. Something small is worth showing again when you zoom in on it. */
    public void frame(float zoom) {
        float smallest = on ? SMALLEST[strength.now] * level / zoom : 0;
        cut = smallest * smallest;
    }

    /** Whether to leave out something this many blocks tall. */
    public boolean skips(double size, double distanceSquared) {
        return size * size < cut * distanceSquared;
    }

    /** Whether to leave out a particle, given a random number from 0 to 1. */
    public boolean skipsParticle(float random) {
        return on && particles.on && random < FEWER[strength.now] * level;
    }

    @Override
    public void leave() {
        level = 0;
        ticks = 0;
    }
}
