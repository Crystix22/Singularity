package io.github.crystix22.singularity.fabric;

import io.github.crystix22.singularity.core.Face;
import io.github.crystix22.singularity.core.look.Theme;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.ActiveTextCollector;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;

public final class Drawing {
    private static final Theme THEME = new Theme();

    private Drawing() {
    }

    private static boolean themed() {
        return Singularity.CLIENT.theme.on;
    }

    /** Draws our version of one of Minecraft's pictures. False when Minecraft should do it. */
    public static boolean sprite(GuiGraphicsExtractor graphics, Identifier sprite, int x, int y, int width, int height, int colour) {
        if (!themed() || !sprite.getNamespace().equals(Identifier.DEFAULT_NAMESPACE) || !Theme.knows(sprite.getPath())) {
            return false;
        }
        McCanvas canvas = new McCanvas(graphics);
        int scale = (int) canvas.guiScale();
        boolean done = THEME.draw(canvas, sprite.getPath(), x * scale, y * scale, width * scale, height * scale, (colour >>> 24) / 255f);
        canvas.close();
        return done;
    }

    /** The big dark pictures behind lists and menus. False when Minecraft should do it. */
    public static boolean picture(GuiGraphicsExtractor graphics, Identifier texture, int x0, int x1, int y0, int y1) {
        if (!themed() || !texture.getNamespace().equals(Identifier.DEFAULT_NAMESPACE) || !texture.getPath().startsWith("textures/gui/")) {
            return false;
        }
        switch (texture.getPath().substring("textures/gui/".length())) {
            case "menu_background.png", "inworld_menu_background.png" -> graphics.fill(x0, y0, x1, y1, 0x60040508);
            case "menu_list_background.png", "inworld_menu_list_background.png" -> graphics.fill(x0, y0, x1, y1, 0x50040508);
            case "header_separator.png", "inworld_header_separator.png" -> graphics.fill(x0, y1 - 1, x1, y1, 0x24FFFFFF);
            case "footer_separator.png", "inworld_footer_separator.png" -> graphics.fill(x0, y0, x1, y0 + 1, 0x24FFFFFF);
            case "tab_header_background.png" -> graphics.fill(x0, y0, x1, y1, 0x70040508);
            default -> {
                return false;
            }
        }
        return true;
    }

    /** The chosen row of a list. */
    public static boolean row(GuiGraphicsExtractor graphics, int x, int y, int width, int height, boolean strong) {
        if (!themed()) {
            return false;
        }
        McCanvas canvas = new McCanvas(graphics);
        int scale = (int) canvas.guiScale();
        THEME.row(canvas, x * scale, y * scale, width * scale, height * scale, strong);
        canvas.close();
        return true;
    }

    /** Whether the font has every letter. Other languages keep Minecraft's. */
    private static boolean writable(String text) {
        return !text.isEmpty() && text.chars().allMatch(letter -> letter >= ' ' && letter < 0x180 && letter != 0x7F
            || letter >= 0x2010 && letter <= 0x2026 || letter == 0x20AC);
    }

    /** Writes the words on a button in our own letters. False when Minecraft should do it. */
    public static boolean label(ActiveTextCollector output, Component message, boolean heading, int left, int right, int top, int bottom, float middle) {
        if (!themed() || Singularity.CLIENT.font.now != 0 || !writable(message.getString())) {
            return false;
        }
        int scale = Minecraft.getInstance().getWindow().getGuiScale();
        Screen screen = Minecraft.getInstance().gui.screen();
        // The big wide letters are for the title screen and the names of other screens
        boolean wide = screen instanceof TitleScreen && TitleLook.ours() || heading && screen != null && message.equals(screen.getTitle());
        if (wide && heading) {
            // Minecraft measured the room for its own letters, which are narrower
            int more = (right - left) / 2;
            left -= more;
            right += more;
        }
        Face face = wide ? Face.TITLE : Face.BODY;
        int size = Math.round((wide ? 7.5f : 9.5f) * scale);
        ActiveTextCollector.Parameters before = output.defaultParameters();
        // Minecraft puts the feet of the letters 3.5 below the middle, which is only right for its own small ones
        int lower = Math.round(size * face.capital / 2 - 3.5f);
        output.defaultParameters(before.withScale(1f / scale));
        output.acceptScrolling(message.copy().withStyle(style -> style.applyTo(McCanvas.style(face, size))),
            Math.round(middle * scale), left * scale, right * scale, top * scale + lower, bottom * scale + lower);
        output.defaultParameters(before);
        return true;
    }

    public static void crosshair(GuiGraphicsExtractor graphics) {
        McCanvas canvas = new McCanvas(graphics);
        Singularity.CLIENT.crosshair.draw(canvas, canvas.width() / 2f, canvas.height() / 2f, canvas.guiScale());
        canvas.close();
    }
}
