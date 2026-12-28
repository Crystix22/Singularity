package io.github.crystix22.singularity.core;

import java.awt.AlphaComposite;
import java.awt.Color;
import java.awt.Font;
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.image.BufferedImage;
import java.io.File;
import java.util.EnumMap;
import java.util.Map;

/** Draws into a picture instead of into Minecraft. */
public final class Picture implements Canvas {
    private static final Map<Face, Font> FONTS = new EnumMap<>(Face.class);
    public final BufferedImage image;
    private final Graphics2D graphics;
    private final float guiScale;

    static {
        try {
            File folder = new File("../../assets/fonts");
            FONTS.put(Face.TITLE, Font.createFont(Font.TRUETYPE_FONT, new File(folder, "Michroma-Regular.ttf")));
            FONTS.put(Face.BODY, Font.createFont(Font.TRUETYPE_FONT, new File(folder, "Saira-Medium.ttf")));
            FONTS.put(Face.GAME, new Font(Font.MONOSPACED, Font.BOLD, 1));
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public Picture(int width, int height, float guiScale) {
        this.image = new BufferedImage(width, height, BufferedImage.TYPE_INT_RGB);
        this.graphics = image.createGraphics();
        this.guiScale = guiScale;
        graphics.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        graphics.setRenderingHint(RenderingHints.KEY_FRACTIONALMETRICS, RenderingHints.VALUE_FRACTIONALMETRICS_ON);
        graphics.setPaint(new java.awt.GradientPaint(0, 0, new Color(0x7FA8E0), 0, height, new Color(0x4F7A3A)));
        graphics.fillRect(0, 0, width, height);
        graphics.setComposite(AlphaComposite.SrcOver);
    }

    @Override
    public int width() {
        return image.getWidth();
    }

    @Override
    public int height() {
        return image.getHeight();
    }

    @Override
    public float guiScale() {
        return guiScale;
    }

    @Override
    public void fill(int x, int y, int width, int height, int argb) {
        graphics.setColor(new Color(argb, true));
        graphics.fillRect(x, y, width, height);
    }

    private static Font font(Face face, int size) {
        return FONTS.get(face).deriveFont((float) size);
    }

    @Override
    public void text(String text, Face face, int size, float x, float baseline, int argb, boolean shadow) {
        graphics.setFont(font(face, size));
        if (shadow) {
            graphics.setColor(new Color(0, 0, 0, 150));
            graphics.drawString(text, x + 1, baseline + 1);
        }
        graphics.setColor(new Color(argb, true));
        graphics.drawString(text, x, baseline);
    }

    @Override
    public float textWidth(String text, Face face, int size) {
        return (float) font(face, size).getStringBounds(text, graphics.getFontRenderContext()).getWidth();
    }

    @Override
    public void clip(int x, int y, int width, int height) {
        graphics.setClip(x, y, width, height);
    }

    @Override
    public void unclip() {
        graphics.setClip(null);
    }

    @Override
    public void item(Object item, int x, int y, int size) {
        fill(x + size / 8, y + size / 8, size * 3 / 4, size * 3 / 4, 0xFF5BC8D8);
    }

    @Override
    public void effect(Object icon, int x, int y, int size) {
        fill(x, y, size, size, 0xFF8C9BFF);
    }
}
