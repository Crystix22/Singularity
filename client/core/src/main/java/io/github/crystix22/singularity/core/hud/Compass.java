package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.setting.Slider;

/** A strip that slides along as you turn. */
public final class Compass extends HudModule {
    private static final String[] NAMES = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};
    private final Slider width = new Slider("width", "Width", 80, 260, 10, "", 160);

    public Compass(Place place) {
        super("direction", "Direction", "A compass strip that shows which way you face", false, place);
        add(width);
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        return new float[]{width.get(), 16};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        float yaw = game == null ? 170 : game.yaw();
        float perDegree = width / 180;
        for (int degrees = 0; degrees < 360; degrees += 15) {
            float off = Math.floorMod(Math.round((degrees - yaw + 180) * 100), 36000) / 100f - 180;
            float edge = 1 - Math.abs(off) / 90;
            if (edge <= 0) {
                continue;
            }
            float x = width / 2 + off * perDegree;
            float alpha = Math.min(1, edge * 3);
            boolean named = degrees % 45 == 0;
            if (named) {
                boolean main = degrees % 90 == 0;
                int ink = Colours.fade(main ? colour.argb() : Colours.DIM, alpha);
                write(pen, NAMES[degrees / 45], x, 5, 0.5f, ink);
            }
            pen.rect(x - 0.25f, named ? 12 : 13, 0.5f, named ? 4 : 3, Colours.fade(Colours.DIM, alpha));
        }
        pen.rect(width / 2 - 0.5f, 10.5f, 1, 5.5f, colour.argb());
    }
}
