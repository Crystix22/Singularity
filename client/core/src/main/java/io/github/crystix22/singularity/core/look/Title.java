package io.github.crystix22.singularity.core.look;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Face;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Choice;

import java.time.LocalDate;
import java.util.Random;

/** The title screen: our name where Minecraft's logo was, and our own yellow texts. */
public final class Title extends Module {
    public static final int SPLASH = 0xFFFFDB4A;
    public static final String LEGAL = "Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.";

    private static final String NAME = "SINGULARITY";
    /** The letters are drawn in about this many slices, so they can fade from top to bottom. */
    private static final int SLICES = 10;
    private static final String[] SPLASHES = {
        "Now with 100% more gravity!",
        "Spaghettification included!",
        "Light can't escape, creepers can!",
        "Past the event horizon!",
        "It's not a phase, it's a singularity!",
        "Infinitely dense!",
        "Time runs slower here!",
        "One hour here is seven years of mining!",
        "Bigger on the inside!",
        "In space, no one can hear you hiss!",
        "Mind the gravity well!",
        "Objects are closer than they appear!",
        "What goes in stays in!",
        "Bends light, not rules!",
        "Now accreting!",
        "Do not lick the accretion disk!",
        "Faster than light! (it isn't)",
        "100% dark matter!",
        "Zero gravel, all gravity!",
        "Sand still falls!",
        "The cake was pulled in!",
        "Orbiting since bedrock!",
        "Warranty void past the horizon!",
        "Escape velocity: too much!",
        "Beds explode here too!",
        "The disk really spins!",
        "Not a panorama!",
        "Made with Rust, not rusted copper!",
        "IS THAT VULKAN?!",
        "Stop eating my CPU!",
        "Let it cook!",
        "Zero ads on this menu!",
        "More frames per light year!",
        "Your chunks are safe. Probably.",
        "Never dig straight down! Or in!",
        "Steve, but in orbit!",
        "Also try the End!",
        "Endermen hate this one trick!",
        "One small step for a pig!",
        "Houston, we have a creeper!",
        "Ground control to Major Mob!",
        "To infinity and block limit!",
        "Space is mostly air blocks!",
        "Nether portal? Amateur wormhole!",
        "Slightly bent spacetime!",
        "The stars are not to scale!",
        "Tidally locked and loaded!",
        "Redshifted redstone!",
        "Absolutely massive!",
        "Dinnerbone is orbiting upside down!",
        "Hold shift to not fall in!",
        "404: light not found!",
        "Quantum of slimes!",
        "Supernova tested!",
        "It's full of stars!",
    };

    public final Choice splash = new Choice("splash", "Yellow text", "Singularity", "Minecraft", "None");

    private final Random random = new Random();
    private String lastSplash = "";
    private int measured;
    private final float[] widths = new float[NAME.length()];
    /** When the name was first shown, because it only flies in once. */
    private long shown;

    public Title() {
        super("title", "Title screen", "Singularity's own title screen, with its own yellow texts", Kind.MENUS, true);
        add(splash);
    }

    /** A yellow text, never the same twice in a row. */
    public String pick() {
        LocalDate today = LocalDate.now();
        int day = today.getMonthValue() * 100 + today.getDayOfMonth();
        if (day >= 1224 && day <= 1226) {
            return "Merry X-mass! (get it?)";
        } else if (day == 1231 || day == 101) {
            return "Happy new orbit!";
        } else if (day == 1031) {
            return "Boo! It's a black hole!";
        }
        String next;
        do {
            next = SPLASHES[random.nextInt(SPLASHES.length)];
        } while (next.equals(lastSplash));
        lastSplash = next;
        return next;
    }

    static String[] all() {
        return SPLASHES.clone();
    }

    /** How much of its way something has gone, slower at the end. */
    private static float arrive(float t) {
        float left = 1 - Math.max(0, Math.min(1, t));
        return 1 - left * left * left;
    }

    private static float bell(float x) {
        return (float) Math.exp(-x * x);
    }

    /** Our name across exactly this width, in real pixels. `middle` is halfway up the letters. */
    public void name(Canvas canvas, float left, float middle, float width, float alpha) {
        long now = System.nanoTime();
        if (shown == 0) {
            shown = now;
        }
        float age = (now - shown) / 1e9f;
        int size = measure(canvas, width);
        float total = 0;
        for (float each : widths) {
            total += each;
        }
        float gap = (width - total) / (NAME.length() - 1);
        float tall = size * Face.TITLE.capital;
        int baseline = Math.round(middle + tall / 2);
        float unit = canvas.guiScale();
        // Light runs over the letters every eight seconds, a bit later at the bottom so it looks slanted
        float light = (now / 1_000_000 % 8000) / 8000f * 2.2f - 0.5f;

        float[] x = new float[widths.length];
        float[] seen = new float[widths.length];
        float next = left;
        for (int i = 0; i < x.length; i++) {
            float come = arrive((age - 0.1f - i * 0.05f) / 1.1f);
            x[i] = Math.round(next + (1 - come) * (i + 2) * size * 0.25f);
            seen[i] = come * alpha;
            next += widths[i] + gap;
        }

        int glow = Colours.disk();
        for (int i = 0; i < x.length; i++) {
            float lit = bell(((x[i] + widths[i] / 2 - left) / width - light) / 0.12f);
            for (int side = 0; side < 8; side++) {
                double angle = side * Math.PI / 4;
                float far = (side % 2 == 0 ? 1.1f : 2) * unit;
                canvas.text(NAME.substring(i, i + 1), Face.TITLE, size,
                    Math.round(x[i] + Math.cos(angle) * far), Math.round(baseline + Math.sin(angle) * far),
                    Colours.fade(glow, seen[i] * (0.045f + 0.09f * lit)), false);
            }
        }

        // Cutting off only works at whole Minecraft pixels, or there would be gaps between the slices
        int pixel = Math.max(1, Math.round(unit));
        int step = Math.max(1, Math.round(tall / SLICES / pixel)) * pixel;
        int top = Math.floorDiv((int) (baseline - tall) - 1, pixel) * pixel;
        int start = Math.floorDiv(Math.round(left - size), pixel) * pixel;
        for (int from = top; from < baseline + 2; from += step) {
            float down = Math.max(0, Math.min(1, (from + step / 2f - baseline + tall) / tall));
            canvas.clip(start, from, Math.round((width + size * 5) / pixel) * pixel, step);
            int plain = Colours.mix(0xFFFFFFFF, 0xFF76839F, down * down);
            for (int i = 0; i < x.length; i++) {
                float across = (x[i] + widths[i] / 2 - left) / width;
                float lit = bell((across - light + down * 0.05f) / 0.07f);
                // The right end is nearer to the disk, so it gets some of its colour
                int colour = Colours.mix(plain, 0xFFFFB27A, 0.35f * across * down);
                canvas.text(NAME.substring(i, i + 1), Face.TITLE, size, x[i], baseline,
                    Colours.fade(Colours.mix(colour, 0xFFFFF3E2, lit), seen[i]), false);
            }
            canvas.unclip();
        }

        flare(canvas, left, baseline + 5 * unit, width * arrive((age - 0.5f) / 1.4f), light, alpha);
    }

    /** A thin line of light under the name, like the disk seen from the side. */
    private static void flare(Canvas canvas, float left, float y, float width, float light, float alpha) {
        int parts = 90;
        int thick = Math.max(1, Math.round(canvas.guiScale() / 2));
        for (int i = 0; i < parts; i++) {
            float across = (i + 0.5f) / parts;
            float bright = 0.75f * (float) Math.pow(1 - across, 1.4) + 0.7f * bell((across - light) / 0.1f) * (1 - across * across);
            int from = Math.round(left + width * i / parts);
            int to = Math.round(left + width * (i + 1) / parts);
            canvas.fill(from, Math.round(y), to - from, thick,
                Colours.fade(Colours.mix(0xFFFF9A4D, 0xFFCFE2FF, Math.min(1, across * 1.3f)), bright * alpha));
        }
    }

    /** Finds the size of the letters that leaves nice gaps between them. */
    private int measure(Canvas canvas, float width) {
        float total = 0;
        for (int i = 0; i < NAME.length(); i++) {
            total += canvas.textWidth(NAME.substring(i, i + 1), Face.TITLE, 48);
        }
        int size = Math.max(8, Math.round(width / (total / 48 + (NAME.length() - 1) * 0.12f)));
        if (size != measured) {
            measured = size;
            for (int i = 0; i < NAME.length(); i++) {
                widths[i] = canvas.textWidth(NAME.substring(i, i + 1), Face.TITLE, size);
            }
        }
        return size;
    }

    /** Our sign, for small buttons: the hole with its disk in front. */
    public static void sign(Canvas canvas, float x, float y, float radius, int argb) {
        int reach = (int) Math.ceil(radius * 1.7f);
        float thick = Math.max(1.2f, radius * 0.24f);
        for (int row = -reach; row <= reach; row++) {
            for (int column = -reach; column <= reach; column++) {
                float ring = 1 - Math.max(0, (float) Math.abs(Math.hypot(column, row) - radius) - thick / 2 + 0.5f);
                float disk = 1 - Math.max(0, Math.abs(row) - thick * 0.75f * (1 - (float) column * column / (reach * reach)) + 0.5f);
                // A dark gap where the disk passes in front of the hole
                float gap = Math.abs(row) < thick * 1.6f ? 0 : 1;
                float much = Math.max(Math.max(0, ring) * gap, Math.max(0, disk));
                if (much > 0.05f) {
                    canvas.fill(Math.round(x) + column, Math.round(y) + row, 1, 1, Colours.fade(argb, much));
                }
            }
        }
    }
}
