package io.github.crystix22.singularity.core.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

import java.util.Locale;

public final class Slider extends Setting {
    public final float least;
    public final float most;
    private final float step;
    private final String unit;
    private final float usual;
    private float value;

    public Slider(String id, String name, float least, float most, float step, String unit, float usual) {
        super(id, name);
        this.least = least;
        this.most = most;
        this.step = step;
        this.unit = unit;
        this.usual = usual;
        this.value = usual;
    }

    public float get() {
        return value;
    }

    public void set(float wanted) {
        if (Float.isNaN(wanted)) {
            return;
        }
        float stepped = Math.round((wanted - least) / step) * step + least;
        value = Math.max(least, Math.min(most, stepped));
    }

    public String words() {
        if (unit.equals("%")) {
            return Math.round(value * 100) + "%";
        }
        String number = step >= 1 ? Integer.toString(Math.round(value)) : String.format(Locale.ROOT, "%.1f", value);
        return number + unit;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(value);
    }

    @Override
    public void load(JsonElement saved) {
        set(saved.getAsFloat());
    }

    @Override
    public void reset() {
        value = usual;
    }
}
