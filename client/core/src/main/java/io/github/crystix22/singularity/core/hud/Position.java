package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.setting.Switch;

import java.util.ArrayList;
import java.util.List;

/** Coordinates and the biome. */
public final class Position extends HudModule {
    private final Switch biome = new Switch("biome", "Biome", true);
    private final Switch oneLine = new Switch("line", "On one line", false);

    public Position(Place place) {
        super("coordinates", "Coordinates", "Where you are, and which biome it is", true, place);
        add(oneLine, biome);
    }

    private List<String[]> rows(Game game) {
        double[] at = game == null ? new double[]{128, 64, -340} : new double[]{game.x(), game.y(), game.z()};
        List<String[]> rows = new ArrayList<>();
        String[] names = {"X", "Y", "Z"};
        for (int i = 0; i < 3; i++) {
            rows.add(new String[]{names[i], Long.toString((long) Math.floor(at[i]))});
        }
        if (biome.on) {
            rows.add(new String[]{"", game == null ? "Plains" : game.biome()});
        }
        return rows;
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        float along = 0;
        float widest = 0;
        List<String[]> rows = rows(game);
        for (String[] row : rows) {
            float width = width(pen, row[1]) + (row[0].isEmpty() ? 0 : 10);
            widest = Math.max(widest, width);
            along += width + 7;
        }
        return oneLine.on ? new float[]{along - 7, ROW - 3} : new float[]{Math.max(40, widest), rows.size() * ROW - 3};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        float x = 0;
        float middle = (ROW - 3) / 2;
        for (String[] row : rows(game)) {
            float start = x;
            if (!row[0].isEmpty()) {
                write(pen, row[0], x, middle, 0, Colours.DIM);
                start += 10;
            }
            float end = start + write(pen, row[1], start, middle, 0, colour.argb());
            if (oneLine.on) {
                x = end + 7;
            } else {
                middle += ROW;
            }
        }
    }
}
