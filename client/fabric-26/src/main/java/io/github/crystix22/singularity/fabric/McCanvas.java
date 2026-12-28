package io.github.crystix22.singularity.fabric;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Face;
import io.github.crystix22.singularity.fabric.mixin.GuiGraphicsAccess;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.client.gui.navigation.ScreenRectangle;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.FontDescription;
import net.minecraft.network.chat.Style;
import net.minecraft.resources.Identifier;
import net.minecraft.world.item.ItemStack;
import org.joml.Matrix3x2f;

import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;

/** Draws for the core. Shapes are gathered up and handed over together, because the menu has thousands. */
final class McCanvas implements Canvas {
    /** The sizes in build.gradle. */
    private static final int[] SIZES = {
        8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26, 28, 30, 32, 34, 36, 38, 40, 44, 48, 56, 64,
    };
    private static final int[] BIG = {72, 80, 88, 96, 112, 128, 144};
    private static final Map<String, Style> STYLES = new HashMap<>();
    /** Minecraft draws text with its feet this far below the place you give. */
    private static final int ASCENT = 7;

    private final GuiGraphicsExtractor graphics;
    private final Font font;
    private final float guiScale;
    private final int width;
    private final int height;
    /** What the screen we are drawn in has cut off already. */
    private final ScreenRectangle outer;
    private ScreenRectangle clip;
    private int[] shapes = new int[320];
    private int used;

    McCanvas(GuiGraphicsExtractor graphics) {
        Minecraft minecraft = Minecraft.getInstance();
        this.graphics = graphics;
        this.font = minecraft.font;
        this.guiScale = minecraft.getWindow().getGuiScale();
        this.width = minecraft.getWindow().getWidth();
        this.height = minecraft.getWindow().getHeight();
        this.outer = graphics.textRenderer().defaultParameters().scissor();
        this.clip = outer;
        graphics.pose().pushMatrix();
        graphics.pose().scale(1 / guiScale);
    }

    void close() {
        flush();
        graphics.pose().popMatrix();
    }

    @Override
    public int width() {
        return width;
    }

    @Override
    public int height() {
        return height;
    }

    @Override
    public float guiScale() {
        return guiScale;
    }

    @Override
    public void fill(int x, int y, int width, int height, int argb) {
        if (width <= 0 || height <= 0 || argb >>> 24 == 0) {
            return;
        }
        if (used == shapes.length) {
            shapes = Arrays.copyOf(shapes, used * 2);
        }
        shapes[used++] = x;
        shapes[used++] = y;
        shapes[used++] = x + width;
        shapes[used++] = y + height;
        shapes[used++] = argb;
    }

    private void flush() {
        if (used > 0) {
            Shapes all = Shapes.of(Arrays.copyOf(shapes, used), new Matrix3x2f(graphics.pose()), clip);
            if (all.bounds() != null) {
                ((GuiGraphicsAccess) graphics).singularity$state().addGuiElement(all);
            }
            used = 0;
        }
    }

    private static int nearest(Face face, int size) {
        if (face == Face.TITLE && size > 68) {
            return nearest(BIG, size);
        }
        return nearest(SIZES, size);
    }

    private static int nearest(int[] sizes, int size) {
        int best = sizes[0];
        for (int each : sizes) {
            if (Math.abs(each - size) < Math.abs(best - size)) {
                best = each;
            }
        }
        return best;
    }

    static Style style(Face face, int size) {
        String name = (face == Face.TITLE ? "title_" : "body_") + nearest(face, size);
        return STYLES.computeIfAbsent(name, path -> Style.EMPTY.withFont(new FontDescription.Resource(Singularity.id(path))));
    }

    private static Component words(String text, Face face, int size) {
        return Component.literal(text).withStyle(style(face, size));
    }

    @Override
    public void text(String text, Face face, int size, float x, float baseline, int argb, boolean shadow) {
        if (text.isEmpty() || argb >>> 24 < 4) {
            return;
        }
        flush();
        graphics.pose().pushMatrix();
        graphics.pose().translate(x, baseline);
        if (face == Face.GAME) {
            graphics.pose().scale(size / 10f);
            graphics.text(font, text, 0, -ASCENT, argb, shadow);
        } else {
            Component words = words(text, face, size);
            if (shadow) {
                int off = Math.max(1, Math.round(size / 14f));
                graphics.text(font, words, off, off - ASCENT, 0xA0000000, false);
            }
            graphics.text(font, words, 0, -ASCENT, argb, false);
        }
        graphics.pose().popMatrix();
    }

    @Override
    public float textWidth(String text, Face face, int size) {
        if (face == Face.GAME) {
            return font.width(text) * size / 10f;
        }
        return font.getSplitter().stringWidth(words(text, face, size));
    }

    @Override
    public void clip(int x, int y, int width, int height) {
        flush();
        graphics.enableScissor(x, y, x + width, y + height);
        clip = new ScreenRectangle(x, y, width, height).transformAxisAligned(graphics.pose());
    }

    @Override
    public void unclip() {
        flush();
        graphics.disableScissor();
        clip = outer;
    }

    @Override
    public void item(Object item, int x, int y, int size) {
        flush();
        graphics.pose().pushMatrix();
        graphics.pose().translate(x, y);
        graphics.pose().scale(size / 16f);
        graphics.item((ItemStack) item, 0, 0);
        graphics.pose().popMatrix();
    }

    @Override
    public void effect(Object icon, int x, int y, int size) {
        flush();
        graphics.blitSprite(GuiPipeline.TEXTURED, (Identifier) icon, x, y, size, size);
    }
}
