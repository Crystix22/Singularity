package io.github.crystix22.singularity.core.ui;

import java.util.ArrayList;
import java.util.List;

/** What the mouse and keyboard did since the last frame. In real pixels of the window. */
public final class Input {
    public float x;
    public float y;
    public boolean pressed;
    public boolean rightPressed;
    public boolean down;
    public float scroll;
    /** Minecraft's own names for the keys. */
    public final List<String> keys = new ArrayList<>();
    public String typed = "";

    boolean took(String key) {
        return keys.remove(key);
    }

    void clear() {
        pressed = false;
        rightPressed = false;
        scroll = 0;
        keys.clear();
        typed = "";
    }
}
