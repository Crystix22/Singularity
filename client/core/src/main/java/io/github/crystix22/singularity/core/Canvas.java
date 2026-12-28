package io.github.crystix22.singularity.core;

/** What each Minecraft version has to be able to draw. Everything is in real pixels of the window. */
public interface Canvas {
    int width();

    int height();

    /** How many real pixels one of Minecraft's own interface pixels takes. */
    float guiScale();

    void fill(int x, int y, int width, int height, int argb);

    void text(String text, Face face, int size, float x, float baseline, int argb, boolean shadow);

    float textWidth(String text, Face face, int size);

    /** Minecraft rounds this to its own pixels, which are {@link #guiScale} real ones. */
    void clip(int x, int y, int width, int height);

    void unclip();

    /** An item out of {@link Stack#item}. */
    void item(Object item, int x, int y, int size);

    /** An effect's picture out of {@link Effect#icon}. */
    void effect(Object icon, int x, int y, int size);
}
