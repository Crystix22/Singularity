package io.github.crystix22.singularity.core.look;

import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Choice;

/**
 * The black hole behind the menus: where the camera is and how it moves. Each Minecraft version draws it.
 * The numbers are the launcher's, from crates/scene/src/scene.rs.
 */
public final class Space extends Module {
    public enum Where {
        /** Words on the left, the hole on the right. */
        TITLE(0.69f, 0.51f, 0.145f, 1, 0),
        /** Right behind a menu, so a bit darker. */
        MENU(0.5f, 0.5f, 0.2f, 0, 0.45f),
        /** Falling in while a world loads. */
        LOADING(0.5f, 0.5f, 0.15f, 0, 0.1f);

        private final float[] shot;

        Where(float... shot) {
            this.shot = shot;
        }
    }

    /** How many floats the shaders want. */
    public static final int VALUES = 36;
    private static final float[][] COLOURS = {
        {1, 0.95f, 0.88f, 1, 0.42f, 0.70f, 1, 1, 1, 0.27f, 0.07f, 1, 0.035f, 0.055f, 0.13f, 1},
        {1, 0.93f, 1, 1, 0.74f, 0.50f, 1, 1, 0.58f, 0.08f, 0.66f, 1, 0.075f, 0.03f, 0.15f, 1},
        {1, 0.90f, 0.72f, 1, 1, 0.60f, 0.24f, 1, 0.86f, 0.15f, 0.03f, 1, 0.10f, 0.035f, 0.025f, 1},
        {1, 1, 1, 1, 0.80f, 0.84f, 0.90f, 1, 0.42f, 0.42f, 0.46f, 1, 0.045f, 0.048f, 0.055f, 1},
    };
    private static final float LEAST = 0.35f;
    private static final float MOST = 0.9f;

    public final Choice colours = new Choice("colours", "Colours", "Doppler", "The End", "Ember", "Eclipse");
    public final Choice motion = new Choice("motion", "Motion", "Moving", "Still");
    public final Choice detail = new Choice("detail", "Detail", "Automatic", "Low", "Medium", "High");

    private long last;
    private double clock = 40;
    private float[] shot;
    private float[] colour;
    private float fall;
    private float pointerX;
    private float pointerY;
    private float scale = 0.7f;
    private int slow;
    private int quick;

    public Space() {
        super("space", "Black hole", "The launcher's black hole behind the menus. It's live, not a picture", Kind.MENUS, true);
        add(colours, motion, detail);
    }

    /** Once a frame. The mouse is from -0.5 to 0.5, and `progress` from 0 to 1 is how far a world has loaded. */
    public void frame(long now, Where where, float mouseX, float mouseY, float progress) {
        boolean cut = shot == null || now - last > 1_000_000_000L;
        float dt = cut ? 0 : (now - last) / 1e9f;
        last = now;
        if (cut) {
            shot = where.shot.clone();
            colour = COLOURS[colours.now].clone();
            fall = 0;
        }
        boolean moving = motion.now == 0;
        if (moving) {
            clock = (clock + dt) % 5200;
        }
        approach(shot, where.shot, dt * 2.6f);
        approach(colour, COLOURS[colours.now], dt * 3);
        float near = blend(dt * 3);
        pointerX += ((moving ? mouseX : 0) - pointerX) * near;
        pointerY += ((moving ? mouseY : 0) - pointerY) * near;
        fall += ((where == Where.LOADING ? ease(progress) : 0) - fall) * blend(dt * 2);
    }

    private static float blend(float x) {
        return 1 - (float) Math.exp(-x);
    }

    private static void approach(float[] now, float[] goal, float x) {
        float near = blend(x);
        for (int i = 0; i < now.length; i++) {
            float left = goal[i] - now[i];
            // Arrive at last, so that a still picture really stays still
            now[i] = Math.abs(left) < 0.0005f ? goal[i] : now[i] + left * near;
        }
    }

    private static float ease(float x) {
        float t = Math.max(0, Math.min(1, x));
        return t * t * (3 - 2 * t);
    }

    /** A jet shoots out of the poles now and again. */
    private float jet() {
        float age = (float) (clock % 104) - 70;
        return ease(age / 1.6f) * (1 - ease((age - 5.5f) / 3));
    }

    /** Everything the shaders need, for a picture of this size. The order is in hole.glsl. */
    public float[] values(int width, int height, int windowWidth, int windowHeight) {
        double t = clock;
        float jet = jet();
        float[] all = {
            width, height, shot[0] * width, shot[1] * height,
            shot[2] * Math.min(height, width * 0.62f),
            1 + 1.5f * fall,
            0.27f + (float) Math.sin(t * 0.11) * 0.035f - pointerY * 0.07f,
            0.3f + (float) Math.sin(t * 0.073) * 0.05f + pointerX * 0.05f,
            (float) t, (float) (t * 0.006 % (Math.PI * 2)) + pointerX * 0.05f, jet, jet * 0.3f,
            fall, shot[3], shot[4], 1,
            windowWidth, windowHeight, 0, 0,
        };
        float[] values = java.util.Arrays.copyOf(all, VALUES);
        System.arraycopy(colour, 0, values, all.length, colour.length);
        return values;
    }

    /** How much smaller than the window the picture is, because following light around a hole is hard work. */
    public float scale() {
        switch (detail.now) {
            case 1:
                return 0.4f;
            case 2:
                return 0.6f;
            case 3:
                return MOST;
            default:
                return scale;
        }
    }

    /** How long the graphics card took. Lowers the detail when that is too long, and brings it back when there is room. */
    public void took(double milliseconds) {
        slow = milliseconds > 6 ? slow + 1 : 0;
        quick = milliseconds < 3 ? quick + 1 : 0;
        if (slow >= 8 && scale > LEAST) {
            scale = Math.max(LEAST, scale * (float) Math.max(0.6, Math.sqrt(4.5 / milliseconds)));
        } else if (quick >= 60 && scale < MOST) {
            scale = Math.min(MOST, scale * 1.15f);
        } else {
            return;
        }
        slow = 0;
        quick = 0;
    }
}
