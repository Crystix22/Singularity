package io.github.crystix22.singularity.core.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

public final class Hotkey extends Setting {
    private final String usual;
    /** Minecraft's own name for the key. */
    public String key;

    public Hotkey(String id, String name, String usual) {
        super(id, name);
        this.usual = usual;
        this.key = usual;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(key);
    }

    @Override
    public void load(JsonElement saved) {
        String wanted = saved.getAsString();
        if (wanted.startsWith("key.")) {
            key = wanted;
        }
    }

    @Override
    public void reset() {
        key = usual;
    }
}
