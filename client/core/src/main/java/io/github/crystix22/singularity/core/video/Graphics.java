package io.github.crystix22.singularity.core.video;

import java.util.List;

/** The graphics settings of the game and of the mods that speed it up. Each Minecraft version fills this in. */
public interface Graphics {
    List<Page> pages();

    /** Some settings were changed and then left alone for a moment. */
    void apply();

    /** Something that still has to happen, like a restart, or null. */
    String warning();

    /** Who made the menu this one replaces, like "Minecraft". */
    String original();

    void openOriginal();
}
