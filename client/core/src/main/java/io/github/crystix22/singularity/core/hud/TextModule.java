package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Pen;

import java.util.function.Function;

/** One line: a number and what it is. */
public class TextModule extends HudModule {
    private static final float GAP = 3;

    private final String unit;
    private final String sample;
    private final Function<Game, String> value;

    /** `value` may give null when there is nothing to show. Pass null and override {@link #value} instead if it needs a memory. */
    public TextModule(String id, String name, String about, boolean usuallyOn, Place place, String unit, String sample,
                      Function<Game, String> value) {
        super(id, name, about, usuallyOn, place);
        this.unit = unit;
        this.sample = sample;
        this.value = value;
    }

    protected String value(Game game) {
        return value.apply(game);
    }

    private String words(Game game, boolean example) {
        String now = game == null ? null : value(game);
        return now == null && example ? sample : now;
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        String words = words(game, example);
        if (words == null) {
            return new float[]{0, 0};
        }
        return new float[]{width(pen, words) + (unit.isEmpty() ? 0 : GAP + width(pen, unit)), ROW - 3};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        write(pen, words(game, example), 0, height / 2, 0, colour.argb());
        write(pen, unit, width, height / 2, 1, Colours.DIM);
    }
}
