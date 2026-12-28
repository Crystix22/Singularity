package io.github.crystix22.singularity.core.look;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Pen;

import java.util.HashMap;
import java.util.Map;

/** Minecraft's buttons and other bits, redrawn as dark glass lit by the disk. They are told apart by the name of their picture. */
public final class Theme {
    private static final int GLASS = 0xB80B0D12;
    private static final int EDGE = 0x38FFFFFF;

    /** How lit up each thing is, by where it is. The second number is when it was last drawn, in seconds. */
    private final Map<Long, float[]> lights = new HashMap<>();
    private float now;
    private float swept;
    /** Where the last slider was, because its handle is drawn separately. */
    private int trackX;

    /** A quick look at the name, because this is asked for every picture on the screen. */
    public static boolean knows(String picture) {
        return picture.startsWith("widget/") || picture.startsWith("tooltip/") || picture.startsWith("popup/");
    }

    /** Draws the picture's replacement, in real pixels. False when it's one we leave alone. */
    public boolean draw(Canvas canvas, String picture, int x, int y, int width, int height, float alpha) {
        Pen pen = new Pen(canvas, 0, 0, 1);
        float unit = canvas.guiScale();
        switch (picture) {
            case "widget/button":
                button(pen, unit, x, y, width, height, light(x, y, width, false), alpha);
                return true;
            case "widget/button_highlighted":
                button(pen, unit, x, y, width, height, light(x, y, width, true), alpha);
                return true;
            case "widget/button_disabled":
                pen.round(x, y, width, height, 5 * unit, Colours.fade(GLASS, 0.6f * alpha));
                pen.outline(x, y, width, height, 5 * unit, Colours.fade(EDGE, 0.45f * alpha));
                return true;
            case "widget/slider":
            case "widget/slider_highlighted":
                trackX = x;
                pen.round(x, y, width, height, 5 * unit, Colours.fade(GLASS, alpha));
                pen.outline(x, y, width, height, 5 * unit, Colours.fade(picture.endsWith("d") ? 0xD0FFFFFF : EDGE, alpha));
                return true;
            case "widget/slider_handle":
            case "widget/slider_handle_highlighted":
                handle(pen, unit, x, y, width, height, light(trackX, y, -1, picture.endsWith("d")), alpha);
                return true;
            case "widget/checkbox":
            case "widget/checkbox_highlighted":
            case "widget/checkbox_selected":
            case "widget/checkbox_selected_highlighted":
                box(pen, unit, x, y, width, height, picture.contains("selected"),
                    light(x, y, width, picture.endsWith("highlighted")), alpha);
                return true;
            case "widget/text_field":
            case "widget/text_field_highlighted":
                pen.round(x, y, width, height, 4 * unit, Colours.fade(0xD006070A, alpha));
                pen.outline(x, y, width, height, 4 * unit,
                    Colours.fade(Colours.mix(EDGE, 0xE0FFFFFF, light(x, y, width, picture.endsWith("d_highlighted"))), alpha));
                return true;
            case "widget/scroller_background":
                pen.round(x + 1.5f * unit, y, width - 3 * unit, height, width, Colours.fade(0x18FFFFFF, alpha));
                return true;
            case "widget/scroller":
                pen.round(x + 1.5f * unit, y, width - 3 * unit, height, width, Colours.fade(0x90FFFFFF, alpha));
                return true;
            case "widget/tab":
            case "widget/tab_highlighted":
                tab(pen, unit, x, y, width, height, light(x, y, width, picture.endsWith("highlighted")) * 0.5f, alpha);
                return true;
            case "widget/tab_selected":
            case "widget/tab_selected_highlighted":
                tab(pen, unit, x, y, width, height, light(x, y, width, true) * 0.5f + 0.5f, alpha);
                return true;
            case "tooltip/background":
                pen.round(x + 9 * unit, y + 9 * unit, width - 18 * unit, height - 18 * unit, 3 * unit, Colours.fade(0xF00A0C11, alpha));
                return true;
            case "tooltip/frame":
                pen.outline(x + 9 * unit, y + 9 * unit, width - 18 * unit, height - 18 * unit, 3 * unit, Colours.fade(0x50FFFFFF, alpha));
                return true;
            case "popup/background":
                pen.round(x, y, width, height, 6 * unit, Colours.fade(0xF20C0E14, alpha));
                pen.outline(x, y, width, height, 6 * unit, Colours.fade(EDGE, alpha));
                return true;
            default:
                return false;
        }
    }

    /** The chosen row in a list. */
    public void row(Canvas canvas, int x, int y, int width, int height, boolean strong) {
        Pen pen = new Pen(canvas, 0, 0, 1);
        float unit = canvas.guiScale();
        pen.round(x, y, width, height, 4 * unit, strong ? 0x30FFFFFF : 0x1CFFFFFF);
        pen.outline(x, y, width, height, 4 * unit, strong ? 0xC0FFFFFF : 0x58FFFFFF);
    }

    /** Fades between dark (0) and lit (1). */
    private float light(int x, int y, int width, boolean lit) {
        float time = System.nanoTime() / 1_000_000 % 100_000_000 / 1000f;
        if (Math.abs(time - now) > 0.0005f) {
            now = time;
            if (Math.abs(now - swept) > 5) {
                swept = now;
                lights.values().removeIf(each -> Math.abs(now - each[1]) > 1);
            }
        }
        float goal = lit ? 1 : 0;
        float[] light = lights.computeIfAbsent((long) x << 40 ^ (long) y << 20 ^ width, key -> new float[]{goal, now});
        float passed = now - light[1];
        if (passed > 0.3f || passed < 0) {
            light[0] = goal;
        } else {
            light[0] += (goal - light[0]) * (1 - (float) Math.exp(-passed * 16));
        }
        light[1] = now;
        return light[0];
    }

    private static void button(Pen pen, float unit, int x, int y, int width, int height, float light, float alpha) {
        float corner = 5 * unit;
        pen.round(x, y, width, height, corner, Colours.fade(Colours.mix(GLASS, 0xD02A2F3A, light), alpha));
        pen.outline(x, y, width, height, corner, Colours.fade(Colours.mix(EDGE, Colours.fade(Colours.disk(), 0.75f), light), alpha));
        if (light > 0.02f) {
            shine(pen, x + corner, y + height - Math.max(1, unit), width - 2 * corner, Math.max(1, unit), light * alpha);
        }
    }

    /** Light from the disk along an edge, brightest in the middle. */
    private static void shine(Pen pen, float x, float y, float width, float thick, float alpha) {
        int parts = (int) Math.max(4, Math.min(48, width / 6));
        for (int i = 0; i < parts; i++) {
            float bright = (float) Math.sin(Math.PI * (i + 0.5) / parts);
            int from = Math.round(x + width * i / parts);
            pen.rect(from, y, Math.round(x + width * (i + 1) / parts) - from, thick, Colours.fade(Colours.disk(), bright * bright * alpha));
        }
    }

    private void handle(Pen pen, float unit, int x, int y, int width, int height, float light, float alpha) {
        float middle = x + width / 2f;
        // The part up to the handle is filled, so you can see the value from afar
        if (middle - trackX > 2 * unit) {
            pen.round(trackX + 1, y + 1, middle - trackX, height - 2, 5 * unit - 1,
                Colours.fade(Colours.mix(0x30FFFFFF, Colours.fade(Colours.disk(), 0.42f), light), alpha));
        }
        float thick = (2 + light) * unit;
        pen.round(middle - thick / 2, y + 3 * unit, thick, height - 6 * unit, thick, Colours.fade(Colours.WHITE, alpha));
    }

    private static void box(Pen pen, float unit, int x, int y, int width, int height, boolean chosen, float light, float alpha) {
        float corner = 4 * unit;
        pen.round(x, y, width, height, corner, Colours.fade(chosen ? Colours.WHITE : GLASS, alpha));
        pen.outline(x, y, width, height, corner, Colours.fade(Colours.mix(0x70FFFFFF, Colours.WHITE, light), alpha));
        if (chosen) {
            float thick = Math.max(2, width / 8f);
            int steps = Math.max(8, width);
            for (int i = 0; i <= steps; i++) {
                float t = i / (float) steps;
                // A tick: a short way down, then a long way up
                float across = t < 0.35f ? 0.24f + t / 0.35f * 0.2f : 0.44f + (t - 0.35f) / 0.65f * 0.34f;
                float down = t < 0.35f ? 0.52f + t / 0.35f * 0.2f : 0.72f - (t - 0.35f) / 0.65f * 0.42f;
                pen.rect(x + width * across - thick / 2, y + height * down - thick / 2, thick, thick, Colours.fade(Colours.BLACK, alpha));
            }
        }
    }

    private static void tab(Pen pen, float unit, int x, int y, int width, int height, float light, float alpha) {
        pen.round(x + unit, y + 2 * unit, width - 2 * unit, height - 4 * unit, 5 * unit, Colours.fade(0xFFFFFFFF, 0.04f + light * 0.13f * alpha));
    }
}
