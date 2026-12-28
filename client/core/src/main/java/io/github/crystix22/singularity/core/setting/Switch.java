package io.github.crystix22.singularity.core.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

public final class Switch extends Setting {
    public boolean on;
    private final boolean usual;

    public Switch(String id, String name, boolean usual) {
        super(id, name);
        this.usual = usual;
        this.on = usual;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(on);
    }

    @Override
    public void load(JsonElement saved) {
        on = saved.getAsBoolean();
    }

    @Override
    public void reset() {
        on = usual;
    }
}
