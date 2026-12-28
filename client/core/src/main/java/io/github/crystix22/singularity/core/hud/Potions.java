package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Effect;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.setting.Switch;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

public final class Potions extends HudModule {
    private static final float STEP = 24;
    private static final List<Effect> SAMPLE = Arrays.asList(
        new Effect(null, "Speed", 2, 1780), new Effect(null, "Strength", 1, 900));

    /** Whether Minecraft's own icons in the corner go away. */
    public final Switch replace = new Switch("replace", "Hide Minecraft's own icons", true);

    public Potions(Place place) {
        super("effects", "Potion effects", "Your effects with their names and the time left", false, place);
        add(replace);
    }

    private static List<Effect> list(Game game, boolean example) {
        List<Effect> now = game == null ? Collections.emptyList() : game.effects();
        return now.isEmpty() && example ? SAMPLE : now;
    }

    static String time(int ticks) {
        if (ticks < 0) {
            return "Never ends";
        }
        int seconds = ticks / 20;
        int minutes = seconds / 60;
        String end = String.format("%02d", seconds % 60);
        return minutes >= 60 ? String.format("%d:%02d:%s", minutes / 60, minutes % 60, end) : minutes + ":" + end;
    }

    private static String name(Effect effect) {
        return effect.level > 1 ? effect.name + " " + effect.level : effect.name;
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        float widest = 0;
        List<Effect> effects = list(game, example);
        for (Effect effect : effects) {
            widest = Math.max(widest, Math.max(width(pen, name(effect)), width(pen, time(effect.ticks))));
        }
        return effects.isEmpty() ? new float[]{0, 0} : new float[]{23 + widest, effects.size() * STEP - 4};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        float y = 0;
        for (Effect effect : list(game, example)) {
            if (effect.icon == null) {
                pen.outline(1, y + 2, 16, 16, 8, Colours.DIM);
            } else {
                pen.canvas.effect(effect.icon, pen.px(0), pen.py(y + 1), Math.round(18 * pen.scale));
            }
            write(pen, name(effect), 23, y + 4.5f, 0, colour.argb());
            boolean ending = effect.ticks >= 0 && effect.ticks < 200;
            write(pen, time(effect.ticks), 23, y + 15.5f, 0, ending ? 0xFFFF6B6B : Colours.DIM);
            y += STEP;
        }
    }
}
