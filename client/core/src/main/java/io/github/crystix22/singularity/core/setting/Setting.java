package io.github.crystix22.singularity.core.setting;

import com.google.gson.JsonElement;

/** Something about a module that can be changed. */
public abstract class Setting {
    /** Its name in the saved file, so never change one. */
    public final String id;
    public final String name;

    Setting(String id, String name) {
        this.id = id;
        this.name = name;
    }

    public abstract JsonElement save();

    /** May throw anything if the file was damaged. The setting then keeps what it had. */
    public abstract void load(JsonElement saved);

    public abstract void reset();
}
