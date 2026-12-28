package io.github.crystix22.singularity.fabric.video;

import io.github.crystix22.singularity.core.video.Graphics;

/** Somebody's graphics settings, while the menu is open. */
interface Source extends Graphics {
    /** The menu opened, or came back after another screen. */
    void open();

    /** The menu is going away. Whatever was still waiting happens now. */
    void close();
}
