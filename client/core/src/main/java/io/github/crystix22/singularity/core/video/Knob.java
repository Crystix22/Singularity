package io.github.crystix22.singularity.core.video;

/** One graphics setting, seen as a list of values you can pick from. Whoever owns the setting decides when it takes effect. */
public abstract class Knob {
    public enum Look {
        /** The values are off and on, in that order. */
        SWITCH,
        SLIDER,
        CHOICE,
        /** Picking its only value does something. */
        BUTTON
    }

    /** How much it matters for the FPS. */
    public enum Effect {
        SMALL("Small"), MEDIUM("Medium"), BIG("Big"), VARIES("Depends on your PC");

        public final String words;

        Effect(String words) {
            this.words = words;
        }
    }

    public final String name;
    public final Look look;

    protected Knob(String name, Look look) {
        this.name = name;
        this.look = look;
    }

    public abstract int count();

    public abstract int now();

    public abstract void pick(int at);

    /** What to call one of the values. */
    public abstract String words(int at);

    /** The value a new player has, or -1 when nobody knows. */
    public int usual() {
        return -1;
    }

    public String about() {
        return "";
    }

    /** Null when nobody knows. */
    public Effect effect() {
        return null;
    }

    /** Something to know before changing it, or null. */
    public String note() {
        return null;
    }

    /** Some settings only do something together with another one. */
    public boolean usable() {
        return true;
    }
}
