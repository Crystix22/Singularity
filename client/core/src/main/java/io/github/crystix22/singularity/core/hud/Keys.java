package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Game.Bind;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.setting.Switch;

/** Shows which movement keys and mouse buttons are held down. */
public final class Keys extends HudModule {
    private static final float KEY = 20;
    private static final float GAP = 2;
    private static final float WIDE = 3 * KEY + 2 * GAP;

    private final Switch mouse = new Switch("mouse", "Mouse buttons", true);
    private final Switch jump = new Switch("jump", "Jump", true);
    private final float[] lit = new float[Bind.values().length];
    private long last = System.nanoTime();

    public Keys(Place place) {
        super("keystrokes", "Keystrokes", "Your movement keys and mouse buttons, lit up while you hold them", false, place);
        add(mouse, jump);
    }

    @Override
    protected boolean panel() {
        return false;
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        float height = 2 * KEY + GAP + (mouse.on ? KEY + GAP : 0) + (jump.on ? 12 + GAP : 0);
        return new float[]{WIDE, height};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        long now = System.nanoTime();
        float time = Math.min(0.1f, (now - last) / 1e9f);
        last = now;
        float step = KEY + GAP;
        key(pen, game, Bind.FORWARD, "W", step, 0, KEY, KEY, time);
        key(pen, game, Bind.LEFT, "A", 0, step, KEY, KEY, time);
        key(pen, game, Bind.BACK, "S", step, step, KEY, KEY, time);
        key(pen, game, Bind.RIGHT, "D", 2 * step, step, KEY, KEY, time);
        float y = 2 * step;
        if (mouse.on) {
            float half = (WIDE - GAP) / 2;
            key(pen, game, Bind.ATTACK, "LMB", 0, y, half, KEY, time);
            key(pen, game, Bind.USE, "RMB", half + GAP, y, half, KEY, time);
            y += step;
        }
        if (jump.on) {
            key(pen, game, Bind.JUMP, "", 0, y, WIDE, 12, time);
        }
    }

    private void key(Pen pen, Game game, Bind bind, String usual, float x, float y, float width, float height, float time) {
        boolean down = false;
        String words = usual;
        if (game != null) {
            String key = game.key(bind);
            down = game.isDown(key);
            boolean mouseKey = bind == Bind.ATTACK || bind == Bind.USE;
            String label = game.label(key);
            // Long names like "Left Arrow" don't fit
            if (!mouseKey && !usual.isEmpty() && label.length() <= 3) {
                words = label.toUpperCase(java.util.Locale.ROOT);
            }
        }
        int i = bind.ordinal();
        lit[i] += ((down ? 1 : 0) - lit[i]) * Math.min(1, time * 25);
        if (back.on || lit[i] > 0.02f) {
            int rest = back.on ? 0x78000000 : 0x00FFFFFF;
            pen.round(x, y, width, height, 3, Colours.mix(rest, 0xD8FFFFFF, lit[i]));
        }
        int ink = Colours.mix(colour.argb(), Colours.BLACK, lit[i]);
        if (usual.isEmpty()) {
            pen.rect(x + width / 2 - 8, y + height / 2 - 0.5f, 16, 1, ink);
        } else {
            write(pen, words, x + width / 2, y + height / 2, 0.5f, ink);
        }
    }
}
