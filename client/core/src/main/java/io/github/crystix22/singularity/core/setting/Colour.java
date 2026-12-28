package io.github.crystix22.singularity.core.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;
import io.github.crystix22.singularity.core.Colours;

public final class Colour extends Setting {
    /** Stands for the colour that moves like the black hole's disk. */
    public static final int DISK = 0;
    private static final int[] SWATCHES = {
        Colours.WHITE, DISK, 0xFFFF9A4D, 0xFFFFD166, 0xFF7CE38B, 0xFF6FC3FF, 0xFF8C9BFF, 0xFFD58CFF, 0xFFFF6B6B, 0xFF9AA0AC,
    };

    private final int usual;
    public int picked;

    public Colour(String id, String name, int usual) {
        super(id, name);
        this.usual = usual;
        this.picked = usual;
    }

    public static int[] swatches() {
        return SWATCHES.clone();
    }

    public static int shown(int swatch) {
        return swatch == DISK ? Colours.disk() : swatch;
    }

    public int argb() {
        return shown(picked);
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(picked == DISK ? "disk" : String.format("#%06X", picked & 0xFFFFFF));
    }

    @Override
    public void load(JsonElement saved) {
        String words = saved.getAsString();
        picked = words.equals("disk") ? DISK : 0xFF000000 | Integer.parseInt(words.substring(1), 16) & 0xFFFFFF;
    }

    @Override
    public void reset() {
        picked = usual;
    }
}
