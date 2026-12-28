package io.github.crystix22.singularity.core;

public final class Colours {
    public static final int WHITE = 0xFFF4F4F6;
    public static final int DIM = 0xFFA9ADB8;
    public static final int LINE = 0x24FFFFFF;
    public static final int BLACK = 0xFF000000;

    private Colours() {
    }

    /** The same colour, only see-through. */
    public static int fade(int argb, float alpha) {
        int a = Math.round((argb >>> 24) * Math.max(0, Math.min(1, alpha)));
        return a << 24 | argb & 0xFFFFFF;
    }

    public static int mix(int from, int to, float t) {
        int out = 0;
        for (int shift = 0; shift < 32; shift += 8) {
            int a = from >>> shift & 0xFF;
            int b = to >>> shift & 0xFF;
            out |= Math.round(a + (b - a) * t) << shift;
        }
        return out;
    }

    /** The disk of the black hole: from hot orange to blue-white and back every few seconds. */
    public static int disk() {
        double t = System.nanoTime() / 1e9 * 0.8;
        return mix(0xFFFF9A4D, 0xFFBFD9FF, (float) (Math.sin(t) * 0.5 + 0.5));
    }
}
