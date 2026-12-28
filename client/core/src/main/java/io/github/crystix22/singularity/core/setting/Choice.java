package io.github.crystix22.singularity.core.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

import java.util.Arrays;
import java.util.List;

public final class Choice extends Setting {
    public final List<String> options;
    private int usual;
    /** Position in {@link #options}. */
    public int now;

    public Choice(String id, String name, String... options) {
        super(id, name);
        this.options = Arrays.asList(options);
    }

    /** Starts on another one than the first. */
    public Choice usually(int option) {
        usual = option;
        now = option;
        return this;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(options.get(now));
    }

    @Override
    public void load(JsonElement saved) {
        int at = options.indexOf(saved.getAsString());
        if (at >= 0) {
            now = at;
        }
    }

    @Override
    public void reset() {
        now = usual;
    }
}
