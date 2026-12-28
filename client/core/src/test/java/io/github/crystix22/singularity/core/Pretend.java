package io.github.crystix22.singularity.core;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** A game a test can control. */
public final class Pretend implements Game {
    public final Set<String> down = new HashSet<>();
    public double x = 128.5;
    public int fps = 240;
    public int mostFps = 260;
    public List<Effect> effects = new ArrayList<>();

    @Override
    public int fps() {
        return fps;
    }

    @Override
    public int mostFps() {
        return mostFps;
    }

    @Override
    public int ping() {
        return 24;
    }

    @Override
    public String server() {
        return null;
    }

    @Override
    public double x() {
        return x;
    }

    @Override
    public double y() {
        return 64;
    }

    @Override
    public double z() {
        return -340.2;
    }

    @Override
    public float yaw() {
        return -200;
    }

    @Override
    public String biome() {
        return "Cherry Grove";
    }

    @Override
    public long worldTime() {
        return 24000 * 11 + 5;
    }

    @Override
    public List<Stack> gear() {
        return Arrays.asList(new Stack("helmet", 1, 300, 363), new Stack("boots", 1, 20, 429), new Stack("blocks", 64, -1, 0));
    }

    @Override
    public List<Effect> effects() {
        return effects;
    }

    @Override
    public String key(Bind bind) {
        return "key." + bind;
    }

    @Override
    public boolean isDown(String key) {
        return down.contains(key);
    }

    @Override
    public String label(String key) {
        switch (key) {
            case "key.FORWARD":
                return "W";
            case "key.LEFT":
                return "A";
            case "key.BACK":
                return "S";
            case "key.RIGHT":
                return "D";
            default:
                return key;
        }
    }
}
