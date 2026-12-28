package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Game;

import java.util.ArrayDeque;
import java.util.Deque;

/** Clicks in the last second. */
public final class Clicks extends TextModule {
    private final Deque<Long> left = new ArrayDeque<>();
    private final Deque<Long> right = new ArrayDeque<>();

    public Clicks(Place place) {
        super("cps", "CPS", "Your clicks each second, left and right", false, place, "CPS", "7 | 2", null);
    }

    public void click(boolean isRight, long now) {
        (isRight ? right : left).add(now);
    }

    static int count(Deque<Long> clicks, long now) {
        while (!clicks.isEmpty() && now - clicks.peek() > 1_000_000_000L) {
            clicks.remove();
        }
        return clicks.size();
    }

    @Override
    protected String value(Game game) {
        long now = System.nanoTime();
        return count(left, now) + " | " + count(right, now);
    }
}
