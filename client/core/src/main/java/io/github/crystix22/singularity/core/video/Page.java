package io.github.crystix22.singularity.core.video;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** One name on the left of the video settings. */
public final class Page {
    /** Settings that belong together. The name may be empty. */
    public static final class Group {
        public final String name;
        public final List<Knob> knobs;

        public Group(String name, List<Knob> knobs) {
            this.name = name;
            this.knobs = knobs;
        }
    }

    public final String name;
    /** Whose settings these are, like "Sodium". */
    public final String maker;
    public final List<Group> groups = new ArrayList<>();
    /** Opens a screen of its own instead, or null. */
    public final Runnable opens;

    public Page(String name, String maker, Runnable opens) {
        this.name = name;
        this.maker = maker;
        this.opens = opens;
    }

    public Page(String name, String maker, Group... groups) {
        this(name, maker, (Runnable) null);
        this.groups.addAll(Arrays.asList(groups));
    }
}
