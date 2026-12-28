package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.hud.HudModule;

import java.util.List;

/** Drag what is on the screen to where you want it. */
final class Editor {
    /** How close, in real pixels, before something snaps to a line. */
    private static final float SNAP = 7;

    private final Client client;
    private HudModule held;
    /** Where on it the mouse grabbed. */
    private float grabX;
    private float grabY;
    private float lineX;
    private float lineY;

    Editor(Client client) {
        this.client = client;
    }

    /** False when it is done. */
    boolean frame(Ui ui, Game game) {
        Canvas canvas = ui.pen.canvas;
        Input input = ui.input;
        ui.pen.rect(0, 0, ui.width, ui.height, 0x70000000);
        ui.pen.rect(ui.width / 2, 0, 1, ui.height, 0x20FFFFFF);
        ui.pen.rect(0, ui.height / 2, ui.width, 1, 0x20FFFFFF);
        if (!input.down) {
            held = null;
        }
        String help = "Drag to move. Scroll to resize. Right-click to hide.";
        float wide = ui.textWidth(help, 15) + 170;
        float x = (ui.width - wide) / 2;
        float y = ui.height * 0.72f;
        boolean onBar = held == null && ui.over(x, y, wide, 58);

        HudModule hot = held;
        List<HudModule> all = client.hud();
        for (int i = all.size() - 1; i >= 0 && hot == null && !onBar; i--) {
            float[] box = all.get(i).on ? all.get(i).box(canvas, game, true) : null;
            if (box != null && input.x >= box[0] && input.x < box[0] + box[2] && input.y >= box[1] && input.y < box[1] + box[3]) {
                hot = all.get(i);
                if (input.pressed) {
                    held = hot;
                    grabX = input.x - box[0];
                    grabY = input.y - box[1];
                }
            }
        }
        if (hot != null && input.scroll != 0) {
            hot.size.set(hot.size.get() + Math.signum(input.scroll) * 0.05f);
        }
        if (hot != null && input.rightPressed) {
            hot.on = false;
        }
        lineX = -1;
        lineY = -1;
        if (held != null) {
            drag(canvas, game, input);
        }
        for (HudModule module : all) {
            if (module.on) {
                module.draw(canvas, game, true);
                float[] box = module.box(canvas, game, true);
                if (box != null) {
                    float s = ui.pen.scale;
                    int edge = module == held ? Colours.WHITE : module == hot ? 0xC0FFFFFF : 0x40FFFFFF;
                    ui.pen.outline(box[0] / s, box[1] / s, box[2] / s, box[3] / s, 3 * canvas.guiScale() * module.size.get() / s, edge);
                }
            }
        }
        if (lineX >= 0) {
            canvas.fill(Math.round(lineX), 0, 1, canvas.height(), Colours.disk());
        }
        if (lineY >= 0) {
            canvas.fill(0, Math.round(lineY), canvas.width(), 1, Colours.disk());
        }
        if (held != null) {
            return true;
        }
        ui.pen.round(x, y, wide, 58, 29, 0xE008090D);
        ui.pen.outline(x, y, wide, 58, 29, 0x30FFFFFF);
        ui.text(help, 15, x + 28, y + 29, 0, Colours.DIM);
        boolean done = ui.solid("Done", x + wide - 10, y + 10);
        return !(done || input.took("key.keyboard.escape"));
    }

    private void drag(Canvas canvas, Game game, Input input) {
        float[] mine = held.box(canvas, game, true);
        if (mine == null) {
            return;
        }
        float left = input.x - grabX;
        float top = input.y - grabY;
        float bestX = SNAP;
        float bestY = SNAP;
        float newLeft = left;
        float newTop = top;
        float edge = 4 * canvas.guiScale();
        // Lines worth snapping to: the window's edges and middle, and the edges of everything else
        float[] xs = {edge, canvas.width() / 2f, canvas.width() - edge};
        float[] ys = {edge, canvas.height() / 2f, canvas.height() - edge};
        for (HudModule other : client.hud()) {
            float[] box = other.on && other != held ? other.box(canvas, game, true) : null;
            if (box != null) {
                int count = xs.length;
                xs = java.util.Arrays.copyOf(xs, count + 2);
                xs[count] = box[0];
                xs[count + 1] = box[0] + box[2];
                ys = java.util.Arrays.copyOf(ys, count + 2);
                ys[count] = box[1];
                ys[count + 1] = box[1] + box[3];
            }
        }
        for (float part : new float[]{0, 0.5f, 1}) {
            for (int i = 0; i < xs.length; i++) {
                // Middles only go on the window's middle, edges only on edges
                if ((part == 0.5f) != (i == 1)) {
                    continue;
                }
                float offX = xs[i] - (left + mine[2] * part);
                if (Math.abs(offX) < bestX) {
                    bestX = Math.abs(offX);
                    newLeft = left + offX;
                    lineX = Math.min(xs[i], canvas.width() - 1);
                }
                float offY = ys[i] - (top + mine[3] * part);
                if (Math.abs(offY) < bestY) {
                    bestY = Math.abs(offY);
                    newTop = top + offY;
                    lineY = Math.min(ys[i], canvas.height() - 1);
                }
            }
        }
        held.place.move(newLeft, newTop, mine[2], mine[3], canvas.width(), canvas.height(), canvas.guiScale());
    }
}
