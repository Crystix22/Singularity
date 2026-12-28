package io.github.crystix22.singularity.core.hud;

import io.github.crystix22.singularity.core.Face;

import java.util.List;

public final class Hud {
    private Hud() {
    }

    public static void font(List<HudModule> modules, Face face) {
        modules.forEach(module -> module.face = face);
    }
}
