package io.github.crystix22.singularity.core;

import java.util.List;

/** What each Minecraft version has to be able to tell us. Keys go by Minecraft's own names, like "key.keyboard.c". */
public interface Game {
    enum Bind {
        FORWARD, LEFT, BACK, RIGHT, JUMP, SNEAK, SPRINT, ATTACK, USE
    }

    int fps();

    /** The most it is allowed to reach, by the screen or by its own settings. 0 while nobody is looking. */
    int mostFps();

    /** Milliseconds, or -1 when there is no server. */
    int ping();

    /** The server's address, or null in a world of your own. */
    String server();

    double x();

    double y();

    double z();

    /** Degrees, 0 is south and 90 is west. */
    float yaw();

    String biome();

    /** Ticks since the world began, for the day number. */
    long worldTime();

    /** Head, chest, legs, feet, main hand, off hand. Empty places are left out. */
    List<Stack> gear();

    List<Effect> effects();

    /** The key somebody picked for this in Minecraft's own controls. */
    String key(Bind bind);

    boolean isDown(String key);

    /** What is printed on a key. */
    String label(String key);
}
