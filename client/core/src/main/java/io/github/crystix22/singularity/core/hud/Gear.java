package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.Stack;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Switch;

import java.util.Collections;
import java.util.List;

/** Armour and held items, with how much is left of them. */
public final class Gear extends HudModule {
    private static final float ITEM = 16;
    private static final float STEP = 18;

    private final Choice shown = new Choice("shown", "Wear shown as", "Percent", "Uses left", "Off");
    private final Switch sideways = new Switch("sideways", "In a row", false);

    public Gear(Place place) {
        super("armour", "Armour", "Your armour and held items, and how worn they are", true, place);
        add(shown, sideways);
    }

    private static List<Stack> stacks(Game game) {
        return game == null ? Collections.emptyList() : game.gear();
    }

    private String words(Stack stack) {
        if (stack.left < 0 || stack.most <= 0) {
            return stack.count > 1 ? Integer.toString(stack.count) : "";
        }
        switch (shown.now) {
            case 0:
                return Math.max(1, stack.left * 100 / stack.most) + "%";
            case 1:
                return Integer.toString(stack.left);
            default:
                return "";
        }
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        List<Stack> stacks = stacks(game);
        int count = stacks.isEmpty() && example ? 4 : stacks.size();
        float widest = stacks.isEmpty() && example ? width(pen, "100%") : 0;
        for (Stack stack : stacks) {
            widest = Math.max(widest, width(pen, words(stack)));
        }
        if (count == 0) {
            return new float[]{0, 0};
        }
        if (sideways.on) {
            float each = Math.max(ITEM, widest);
            return new float[]{count * (each + 4) - 4, ITEM + (widest > 0 ? 10 : 0)};
        }
        return new float[]{ITEM + (widest > 0 ? widest + 4 : 0), count * STEP - 2};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        List<Stack> stacks = stacks(game);
        int count = stacks.isEmpty() ? 4 : stacks.size();
        float each = (width + 4) / count;
        for (int i = 0; i < count; i++) {
            Stack stack = stacks.isEmpty() ? null : stacks.get(i);
            float x = sideways.on ? i * each + (each - 4 - ITEM) / 2 : 0;
            float y = sideways.on ? 0 : i * STEP;
            if (stack == null) {
                pen.outline(x + 2, y + 2, 12, 12, 2, Colours.DIM);
            } else {
                pen.canvas.item(stack.item, pen.px(x), pen.py(y), Math.round(ITEM * pen.scale));
            }
            String words = stack == null ? "100%" : words(stack);
            boolean worn = stack != null && stack.left >= 0 && stack.left * 10 <= stack.most;
            int ink = worn ? 0xFFFF6B6B : colour.argb();
            if (sideways.on) {
                write(pen, words, x + ITEM / 2, ITEM + 6, 0.5f, ink);
            } else {
                write(pen, words, ITEM + 4, y + ITEM / 2, 0, ink);
            }
        }
    }
}
