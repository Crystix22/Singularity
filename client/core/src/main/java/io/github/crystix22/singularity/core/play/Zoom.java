package io.github.crystix22.singularity.core.play;

import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Hotkey;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

public final class Zoom extends Module {
    private final Hotkey key = new Hotkey("key", "Hold to zoom", "key.keyboard.c");
    private final Slider power = new Slider("power", "Zoom", 2, 10, 0.5f, "x", 4);
    private final Switch scroll = new Switch("scroll", "Scroll to zoom further", true);
    private final Switch smooth = new Switch("smooth", "Glide in and out", true);

    private boolean held;
    private float extra = 1;
    private float now = 1;
    private long last = System.nanoTime();

    public Zoom() {
        super("zoom", "Zoom", "Hold a key to look closer", Kind.PLAY, true);
        add(key, power, scroll, smooth);
    }

    /** Once a frame. `free` is whether the keys belong to the game and not to a menu. */
    public void frame(Game game, boolean free) {
        long time = System.nanoTime();
        float passed = Math.min(0.1f, (time - last) / 1e9f);
        last = time;
        held = on && free && game.isDown(key.key);
        if (!held) {
            extra = 1;
        }
        float goal = held ? Math.max(1, Math.min(50, power.get() * extra)) : 1;
        now = smooth.on ? now + (goal - now) * (1 - (float) Math.exp(-passed * 16)) : goal;
        if (Math.abs(now - goal) < 0.002f) {
            now = goal;
        }
    }

    /** How many times closer everything looks. */
    public float power() {
        return now;
    }

    /** Whether the scroll wheel was used up. */
    public boolean scroll(double amount) {
        if (!held || !scroll.on || amount == 0) {
            return false;
        }
        extra = Math.max(0.25f, Math.min(12, extra * (amount > 0 ? 1.2f : 1 / 1.2f)));
        return true;
    }
}
