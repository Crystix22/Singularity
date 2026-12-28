package io.github.crystix22.singularity.core;

/** Draws shapes and text at any place and size on a {@link Canvas}. Its own unit is `scale` real pixels. */
public final class Pen {
    public final Canvas canvas;
    private final float left;
    private final float top;
    public final float scale;

    public Pen(Canvas canvas, float left, float top, float scale) {
        this.canvas = canvas;
        this.left = left;
        this.top = top;
        this.scale = scale;
    }

    public int px(float x) {
        return Math.round(left + x * scale);
    }

    public int py(float y) {
        return Math.round(top + y * scale);
    }

    private static int size(float size) {
        return Math.max(6, Math.round(size));
    }

    public float width(String text, Face face, float size) {
        return canvas.textWidth(text, face, size(size * scale)) / scale;
    }

    /** `align` is 0 when x is the left end of the text, 0.5 for the middle, 1 for the right end. Returns the width. */
    public float text(String text, Face face, float size, float x, float middle, float align, int argb, boolean shadow) {
        int real = size(size * scale);
        float width = canvas.textWidth(text, face, real);
        float baseline = Math.round(top + middle * scale + real * face.capital / 2);
        canvas.text(text, face, real, Math.round(left + x * scale - width * align), baseline, argb, shadow);
        return width / scale;
    }

    public float text(String text, Face face, float size, float x, float middle, float align, int argb) {
        return text(text, face, size, x, middle, align, argb, false);
    }

    public void rect(float x, float y, float width, float height, int argb) {
        int x0 = px(x);
        int y0 = py(y);
        canvas.fill(x0, y0, Math.max(1, px(x + width) - x0), Math.max(1, py(y + height) - y0), argb);
    }

    /** A rectangle with round corners and soft edges. */
    public void round(float x, float y, float width, float height, float radius, int argb) {
        int x0 = px(x);
        int y0 = py(y);
        int w = px(x + width) - x0;
        int h = py(y + height) - y0;
        int r = Math.min(Math.round(radius * scale), Math.min(w, h) / 2);
        if (w <= 0 || h <= 0) {
            return;
        }
        canvas.fill(x0, y0 + r, w, h - 2 * r, argb);
        for (int row = 0; row < r; row++) {
            float up = r - row - 0.5f;
            float inset = r - (float) Math.sqrt(r * r - up * up);
            int whole = (int) Math.ceil(inset);
            int edge = Colours.fade(argb, whole - inset);
            for (int line : new int[]{y0 + row, y0 + h - 1 - row}) {
                canvas.fill(x0 + whole, line, w - 2 * whole, 1, argb);
                if (whole > 0 && edge >>> 24 > 0) {
                    canvas.fill(x0 + whole - 1, line, 1, 1, edge);
                    canvas.fill(x0 + w - whole, line, 1, 1, edge);
                }
            }
        }
    }

    /** Only the edge of a rounded rectangle, one real pixel thick. */
    public void outline(float x, float y, float width, float height, float radius, int argb) {
        int x0 = px(x);
        int y0 = py(y);
        int w = px(x + width) - x0;
        int h = py(y + height) - y0;
        int r = Math.min(Math.round(radius * scale), Math.min(w, h) / 2);
        if (w <= 1 || h <= 1) {
            return;
        }
        canvas.fill(x0 + r, y0, w - 2 * r, 1, argb);
        canvas.fill(x0 + r, y0 + h - 1, w - 2 * r, 1, argb);
        canvas.fill(x0, y0 + r, 1, h - 2 * r, argb);
        canvas.fill(x0 + w - 1, y0 + r, 1, h - 2 * r, argb);
        for (int row = 0; row < r; row++) {
            for (int column = 0; column < r; column++) {
                double away = Math.hypot(r - column - 0.5, r - row - 0.5) - (r - 0.5);
                int soft = Colours.fade(argb, (float) (1 - Math.abs(away)));
                if (soft >>> 24 > 0) {
                    canvas.fill(x0 + column, y0 + row, 1, 1, soft);
                    canvas.fill(x0 + w - 1 - column, y0 + row, 1, 1, soft);
                    canvas.fill(x0 + column, y0 + h - 1 - row, 1, 1, soft);
                    canvas.fill(x0 + w - 1 - column, y0 + h - 1 - row, 1, 1, soft);
                }
            }
        }
    }
}
