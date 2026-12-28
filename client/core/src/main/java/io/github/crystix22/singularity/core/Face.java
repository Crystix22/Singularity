package io.github.crystix22.singularity.core;

/** The fonts. {@link #GAME} is whatever font Minecraft itself uses. */
public enum Face {
    TITLE(0.75f), BODY(0.69f), GAME(0.7f);

    /** Height of a capital letter, as a part of the font size. */
    public final float capital;

    Face(float capital) {
        this.capital = capital;
    }
}
