package io.github.crystix22.singularity.core.play;

import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Colour;
import io.github.crystix22.singularity.core.setting.Slider;

public final class Outline extends Module {
    private final Colour colour = new Colour("colour", "Colour", Colour.DISK);
    private final Slider strength = new Slider("strength", "Strength", 0.1f, 1, 0.05f, "%", 1);
    private final Slider width = new Slider("width", "Line width", 1, 8, 0.5f, "", 2.5f);

    public Outline() {
        super("outline", "Block outline", "Colour the line around the block you look at", Kind.LOOK, false);
        add(colour, strength, width);
    }

    public int argb() {
        return io.github.crystix22.singularity.core.Colours.fade(colour.argb(), strength.get());
    }

    public float width() {
        return width.get();
    }
}
