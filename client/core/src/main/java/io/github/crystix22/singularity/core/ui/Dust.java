package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Pen;

import java.util.Random;

/** The menu's background: a dark sky with dust falling around a small black hole. */
final class Dust {
    private static final int SPECKS = 1500;
    private static final double LEAN = -0.32;

    private final float[] away = new float[SPECKS];
    private final float[] start = new float[SPECKS];
    private final float[] bright = new float[SPECKS];
    private double clock;

    Dust() {
        Random random = new Random(7);
        for (int i = 0; i < SPECKS; i++) {
            float t = random.nextFloat();
            away[i] = 1.5f + 2.3f * t * t;
            start[i] = random.nextFloat() * 6.2832f;
            bright[i] = 0.25f + 0.75f * random.nextFloat();
        }
    }

    void draw(Ui ui, float shown) {
        clock += ui.time;
        Pen pen = ui.pen;
        pen.rect(0, 0, ui.width, ui.height, Colours.fade(0xD8040407, shown));
        float r = Math.min(ui.width, ui.height) * 0.16f;
        float x = ui.width - r * 2.1f;
        float y = ui.height * 0.76f;
        half(pen, x, y, r, shown, false);
        bent(pen, x, y, r, shown);
        pen.round(x - r, y - r, 2 * r, 2 * r, r, Colours.fade(0xFF000000, shown));
        pen.outline(x - r, y - r, 2 * r, 2 * r, r, Colours.fade(0xD0FFE2C4, shown));
        half(pen, x, y, r, shown, true);
    }

    /** Light from behind the hole bends around it, so the far half also shows as a ring. */
    private void bent(Pen pen, float x, float y, float r, float shown) {
        for (int i = 0; i < SPECKS; i++) {
            double turn = start[i] - clock * 0.7;
            // Most of it hugs the edge
            float out = (away[i] - 1.5f) / 2.3f;
            double far = r * (1.03 + 0.3 * out);
            float px = (float) (x + Math.cos(turn) * far);
            float py = (float) (y + Math.sin(turn) * far);
            float side = (float) (0.5 + 0.5 * Math.cos(turn - LEAN));
            // Brighter over the top than underneath
            float top = (float) (0.65 - 0.35 * Math.sin(turn - LEAN));
            float alpha = bright[i] * top * (0.35f + 0.65f * side) * (1 - out) * shown;
            float size = 1 + bright[i];
            pen.rect(px, py, size * 1.4f, size * 1.4f, Colours.fade(Colours.mix(0xFFFF8A3C, 0xFFD6E6FF, side), alpha));
        }
    }

    /** The far half goes behind the hole, the near half in front. */
    private void half(Pen pen, float x, float y, float r, float shown, boolean near) {
        for (int i = 0; i < SPECKS; i++) {
            double turn = start[i] + clock * 0.9 / Math.pow(away[i], 1.5);
            if (Math.sin(turn) > 0 != near) {
                continue;
            }
            double along = Math.cos(turn) * away[i] * r;
            double across = Math.sin(turn) * away[i] * r * 0.2;
            float px = (float) (x + along * Math.cos(LEAN) - across * Math.sin(LEAN));
            float py = (float) (y + along * Math.sin(LEAN) + across * Math.cos(LEAN));
            // The side coming towards us is brighter and bluer
            float side = (float) (0.5 + 0.5 * Math.cos(turn));
            int colour = Colours.mix(0xFFFF8A3C, 0xFFD6E6FF, side);
            float alpha = bright[i] * (0.35f + 0.65f * side) * Math.max(0, 1.25f - away[i] / 4) * shown;
            float size = 1 + bright[i];
            pen.rect(px, py, size * 2.4f, size * 0.8f, Colours.fade(colour, alpha));
        }
    }
}
