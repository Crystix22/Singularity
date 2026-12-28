package io.github.crystix22.singularity.core;

/** Something the player wears or holds. */
public final class Stack {
    /** What {@link Canvas#item} draws. */
    public final Object item;
    public final int count;
    /** Uses left, or -1 if it never breaks. */
    public final int left;
    public final int most;

    public Stack(Object item, int count, int left, int most) {
        this.item = item;
        this.count = count;
        this.left = left;
        this.most = most;
    }
}
