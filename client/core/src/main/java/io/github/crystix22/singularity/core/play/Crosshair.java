package io.github.crystix22.singularity.core.play;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Colour;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

public final class Crosshair extends Module {
    private final Choice shape = new Choice("shape", "Shape", "Cross", "Circle", "Dot", "T");
    private final Slider length = new Slider("length", "Length", 1, 12, 0.5f, "", 4);
    private final Slider gap = new Slider("gap", "Gap", 0, 10, 0.5f, "", 2);
    private final Slider thick = new Slider("thick", "Thickness", 0.5f, 4, 0.5f, "", 1);
    private final Switch dot = new Switch("dot", "Dot in the middle", false);
    private final Switch edge = new Switch("edge", "Dark edge", true);
    private final Colour colour = new Colour("colour", "Colour", Colours.WHITE);

    public Crosshair() {
        super("crosshair", "Crosshair", "Your own crosshair shape, size and colour", Kind.LOOK, false);
        add(shape, colour, length, gap, thick, dot, edge);
    }

    public void draw(Canvas canvas, float x, float y, float scale) {
        Pen pen = new Pen(canvas, x, y, scale);
        if (edge.on) {
            paint(pen, 0.5f, 0x90000000);
        }
        paint(pen, 0, colour.argb());
    }

    private static void bar(Pen pen, float x, float y, float width, float height, float more, int argb) {
        pen.rect(x - more, y - more, width + 2 * more, height + 2 * more, argb);
    }

    private void paint(Pen pen, float more, int argb) {
        float wide = thick.get();
        float half = wide / 2;
        float from = gap.get();
        float long_ = length.get();
        if (shape.now == 0 || shape.now == 3) {
            bar(pen, -from - long_, -half, long_, wide, more, argb);
            bar(pen, from, -half, long_, wide, more, argb);
            bar(pen, -half, from, wide, long_, more, argb);
            if (shape.now == 0) {
                bar(pen, -half, -from - long_, wide, long_, more, argb);
            }
        }
        if (shape.now == 1) {
            float r = from + long_;
            int lines = Math.max(1, Math.round((wide + 2 * more) * pen.scale));
            for (int i = 0; i < lines; i++) {
                float at = r + more - i / pen.scale;
                pen.outline(-at, -at, 2 * at, 2 * at, at, argb);
            }
        }
        if (shape.now == 2 || dot.on) {
            bar(pen, -half, -half, wide, wide, more, argb);
        }
    }
}
