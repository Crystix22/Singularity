package io.github.crystix22.singularity.core.hud;

/** Where something sits. It keeps its distance to the nearest edges when the window or its own size changes. */
public final class Place {
    /** 0 for the left or top, 0.5 for the middle, 1 for the right or bottom. */
    public float sideX;
    public float sideY;
    /** Distance from there in Minecraft's interface pixels. */
    public float x;
    public float y;

    public Place(float sideX, float sideY, float x, float y) {
        this.sideX = sideX;
        this.sideY = sideY;
        this.x = x;
        this.y = y;
    }

    public void copy(Place other) {
        sideX = other.sideX;
        sideY = other.sideY;
        x = other.x;
        y = other.y;
    }

    private static float inside(float wanted, float size, float window) {
        return Math.max(0, Math.min(window - size, wanted));
    }

    public float left(float width, float window, float guiScale) {
        return inside(sideX * (window - width) + x * guiScale, width, window);
    }

    public float top(float height, float window, float guiScale) {
        return inside(sideY * (window - height) + y * guiScale, height, window);
    }

    private static float side(float start, float size, float window) {
        float middle = (start + size / 2) / window;
        return middle < 1 / 3f ? 0 : middle > 2 / 3f ? 1 : 0.5f;
    }

    /** Puts it at these real pixels. */
    public void move(float left, float top, float width, float height, float windowWidth, float windowHeight, float guiScale) {
        float x0 = inside(left, width, windowWidth);
        float y0 = inside(top, height, windowHeight);
        sideX = side(x0, width, windowWidth);
        sideY = side(y0, height, windowHeight);
        x = (x0 - sideX * (windowWidth - width)) / guiScale;
        y = (y0 - sideY * (windowHeight - height)) / guiScale;
    }
}
