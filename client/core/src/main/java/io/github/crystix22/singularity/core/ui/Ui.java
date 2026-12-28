package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Face;
import io.github.crystix22.singularity.core.Pen;

import java.util.ArrayList;
import java.util.List;

/** The bits both screens are made of. Every one is drawn and checked for clicks at once. */
final class Ui {
    final Pen pen;
    final Input input;
    final float time;
    final float width;
    final float height;
    /** The part of the screen where the mouse counts, top and bottom. */
    private float from = 0;
    private float to = Float.MAX_VALUE;

    Ui(Canvas canvas, Input input, float time) {
        float scale = Math.max(0.8f, Math.min(canvas.height() / 900f, canvas.width() / 1100f));
        this.pen = new Pen(canvas, 0, 0, scale);
        this.input = input;
        this.time = time;
        this.width = canvas.width() / scale;
        this.height = canvas.height() / scale;
    }

    float mouseX() {
        return input.x / pen.scale;
    }

    float mouseY() {
        return input.y / pen.scale;
    }

    boolean over(float x, float y, float width, float height) {
        float mouse = mouseY();
        return mouseX() >= x && mouseX() < x + width && mouse >= y && mouse < y + height && mouse >= from && mouse < to;
    }

    boolean clicked(float x, float y, float width, float height) {
        return input.pressed && over(x, y, width, height);
    }

    /** Until {@link #unclip}, nothing outside is drawn or clicked. */
    void clip(float x, float y, float width, float height) {
        from = y;
        to = y + height;
        pen.canvas.clip(pen.px(x), pen.py(y), pen.px(x + width) - pen.px(x), pen.py(y + height) - pen.py(y));
    }

    void unclip() {
        from = 0;
        to = Float.MAX_VALUE;
        pen.canvas.unclip();
    }

    /** Moves towards the goal, quick at first. */
    float glide(float now, float goal) {
        return now + (goal - now) * (1 - (float) Math.exp(-time * 18));
    }

    float textWidth(String words, float size) {
        return pen.width(words, Face.BODY, size);
    }

    void text(String words, float size, float x, float middle, float align, int argb) {
        pen.text(words, Face.BODY, size, x, middle, align, argb);
    }

    void title(String words, float size, float x, float middle, float align) {
        pen.text(words, Face.TITLE, size, x, middle, align, Colours.WHITE);
    }

    /** Breaks at spaces. Whatever is left after the last line ends in dots. */
    List<String> wrap(String words, float size, float width, int most) {
        List<String> lines = new ArrayList<>();
        String line = "";
        for (String word : words.split(" ")) {
            String longer = line.isEmpty() ? word : line + " " + word;
            if (line.isEmpty() || textWidth(longer, size) <= width) {
                line = longer;
            } else if (lines.size() == most - 1) {
                lines.add(line + "...");
                return lines;
            } else {
                lines.add(line);
                line = word;
            }
        }
        lines.add(line);
        return lines;
    }

    /** The one main button on a page. x is its right end. */
    boolean solid(String words, float right, float y) {
        float wide = textWidth(words, 15) + 40;
        boolean hot = over(right - wide, y, wide, 38);
        pen.round(right - wide, y, wide, 38, 19, hot ? 0xFFFFFFFF : 0xFFDADADE);
        text(words, 15, right - wide / 2, y + 19, 0.5f, Colours.BLACK);
        return hot && input.pressed;
    }

    /** A quieter button. x is its left end. */
    boolean pill(String words, float x, float y, float wide, boolean on) {
        boolean hot = over(x, y, wide, 32);
        if (on) {
            pen.round(x, y, wide, 32, 16, Colours.WHITE);
        } else {
            pen.outline(x, y, wide, 32, 16, hot ? 0xE0FFFFFF : 0x48FFFFFF);
        }
        text(words, 14, x + wide / 2, y + 16, 0.5f, on ? Colours.BLACK : Colours.WHITE);
        return hot && input.pressed;
    }

    boolean link(String words, float x, float middle) {
        float wide = textWidth(words, 15);
        boolean hot = over(x, middle - 14, wide, 28);
        text(words, 15, x, middle, 0, hot ? Colours.WHITE : Colours.DIM);
        return hot && input.pressed;
    }

    /** `slide` is how far the knob is, from 0 to 1. */
    boolean toggle(float x, float y, float slide) {
        boolean hot = over(x - 6, y - 6, 48, 32);
        int fill = Colours.mix(hot ? 0x40FFFFFF : 0x28FFFFFF, Colours.WHITE, slide);
        pen.round(x, y, 36, 20, 10, fill);
        pen.round(x + 3 + 16 * slide, y + 3, 14, 14, 7, Colours.mix(0xFFC8CBD3, Colours.BLACK, slide));
        return hot && input.pressed;
    }

    boolean onSlider(float left, float middle, float length) {
        return over(left - 10, middle - 14, length + 20, 28);
    }

    /** `t` is how far the knob is, from 0 to 1. */
    void slider(float left, float middle, float length, float t, boolean held) {
        pen.round(left, middle - 1.5f, length, 3, 1.5f, 0x38FFFFFF);
        pen.round(left, middle - 1.5f, length * t, 3, 1.5f, Colours.WHITE);
        float r = held || onSlider(left, middle, length) ? 8 : 6.5f;
        pen.round(left + length * t - r, middle - r, 2 * r, 2 * r, r, Colours.WHITE);
    }

    /** A small arrowhead. */
    void arrow(float x, float middle, boolean left, int argb) {
        for (int i = 0; i < 9; i++) {
            float off = Math.abs(i - 4) * 0.9f - 1.8f;
            pen.rect(x + (left ? off : -off) - 0.8f, middle + (i - 4) - 0.5f, 1.6f, 1, argb);
        }
    }
}
