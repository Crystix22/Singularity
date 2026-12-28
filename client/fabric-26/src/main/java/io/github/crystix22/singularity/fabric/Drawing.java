package io.github.crystix22.singularity.fabric;

import net.minecraft.client.gui.GuiGraphicsExtractor;

public final class Drawing {
    private Drawing() {
    }

    public static void crosshair(GuiGraphicsExtractor graphics) {
        McCanvas canvas = new McCanvas(graphics);
        Singularity.CLIENT.crosshair.draw(canvas, canvas.width() / 2f, canvas.height() / 2f, canvas.guiScale());
        canvas.close();
    }
}
