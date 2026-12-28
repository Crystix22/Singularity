package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Face;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.setting.Colour;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

/** A module that shows something on the screen. */
public abstract class HudModule extends Module {
    protected static final float TEXT = 10;
    protected static final float ROW = 11;
    protected static final float PAD = 4;

    public final Place place;
    private final Place usualPlace;
    public final Slider size = new Slider("size", "Size", 0.5f, 2, 0.05f, "%", 1);
    public final Switch back = new Switch("back", "Background", true);
    public final Colour colour = new Colour("colour", "Colour", Colours.WHITE);
    /** Set for all of them at once, in the settings. */
    Face face = Face.BODY;

    protected HudModule(String id, String name, String about, boolean usuallyOn, Place place) {
        super(id, name, about, Kind.HUD, usuallyOn);
        this.place = place;
        this.usualPlace = new Place(0, 0, 0, 0);
        this.usualPlace.copy(place);
        add(size, back, colour);
    }

    public final void resetPlace() {
        place.copy(usualPlace);
        size.reset();
    }

    /** Width and height without the background's edge. With `example` there has to be something to see. */
    protected abstract float[] measure(Pen pen, Game game, boolean example);

    /** Only called when the size was not 0. */
    protected abstract void paint(Pen pen, Game game, boolean example, float width, float height);

    /** Whether it gets a panel behind it. Ones that draw their own say no. */
    protected boolean panel() {
        return true;
    }

    /** Left, top, width and height in real pixels, or null when there is nothing to show. */
    public final float[] box(Canvas canvas, Game game, boolean example) {
        float scale = canvas.guiScale() * size.get();
        float[] inner = measure(new Pen(canvas, 0, 0, scale), game, example);
        if (inner[0] <= 0 || inner[1] <= 0) {
            return null;
        }
        float edge = panel() ? 2 * PAD : 0;
        float width = (inner[0] + edge) * scale;
        float height = (inner[1] + edge) * scale;
        return new float[]{
            place.left(width, canvas.width(), canvas.guiScale()),
            place.top(height, canvas.height(), canvas.guiScale()),
            width,
            height,
        };
    }

    public final void draw(Canvas canvas, Game game, boolean example) {
        float[] box = box(canvas, game, example);
        if (box != null) {
            drawAt(canvas, game, example, box[0], box[1], canvas.guiScale() * size.get());
        }
    }

    public final void drawAt(Canvas canvas, Game game, boolean example, float left, float top, float scale) {
        Pen outer = new Pen(canvas, left, top, scale);
        float[] inner = measure(outer, game, example);
        float edge = panel() ? PAD : 0;
        if (panel() && back.on) {
            outer.round(0, 0, inner[0] + 2 * edge, inner[1] + 2 * edge, 3, 0x78000000);
        }
        paint(new Pen(canvas, left + edge * scale, top + edge * scale, scale), game, example, inner[0], inner[1]);
    }

    protected final float width(Pen pen, String text) {
        return pen.width(text, face, TEXT);
    }

    /** Without a background the text gets a shadow, so it can be read on anything. */
    protected final float write(Pen pen, String text, float x, float middle, float align, int argb) {
        return pen.text(text, face, TEXT, x, middle, align, argb, !back.on);
    }
}
