package io.github.crystix22.singularity.core;

import io.github.crystix22.singularity.core.ui.View;
import io.github.crystix22.singularity.core.video.Graphics;
import io.github.crystix22.singularity.core.video.Hint;
import io.github.crystix22.singularity.core.video.Knob;
import io.github.crystix22.singularity.core.video.Own;
import io.github.crystix22.singularity.core.video.Page;
import org.junit.jupiter.api.Test;

import javax.imageio.ImageIO;
import java.io.File;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class VideoTest implements Graphics {
    /** A setting that only lives here. */
    private static final class Fake extends Knob {
        final Hint hint;
        final String[] words;
        int now;
        boolean usable = true;

        Fake(String name, Look look, String hint, int now, String... words) {
            super(name, look);
            this.hint = Hint.of("options." + hint);
            this.words = words;
            this.now = now;
        }

        @Override
        public int count() {
            return words.length;
        }

        @Override
        public int now() {
            return now;
        }

        @Override
        public void pick(int at) {
            now = at;
        }

        @Override
        public String words(int at) {
            return words[at];
        }

        @Override
        public int usual() {
            return Math.min(10, words.length - 1);
        }

        @Override
        public String about() {
            return hint.about;
        }

        @Override
        public Effect effect() {
            return hint.effect;
        }

        @Override
        public boolean usable() {
            return usable;
        }
    }

    private static String[] numbers(int from, int to, String unit) {
        String[] all = new String[to - from + 1];
        Arrays.setAll(all, i -> from + i + unit);
        return all;
    }

    private final Fake distance = new Fake("Render distance", Knob.Look.SLIDER, "renderDistance", 14, numbers(2, 32, " chunks"));
    private final Fake vsync = new Fake("VSync", Knob.Look.SWITCH, "vsync", 1, "Off", "On");
    private final Fake clouds = new Fake("Clouds", Knob.Look.CHOICE, "renderClouds", 2, "Off", "Fast", "Fancy");
    private final Fake backend = new Fake("Graphics API", Knob.Look.CHOICE, "fullscreen", 0,
        "Default", "Prefer Vulkan (Experimental)", "Prefer OpenGL");
    private final Fake filter = new Fake("Anisotropic filtering", Knob.Look.SLIDER, "maxAnisotropy", 2, "Off", "2x", "4x", "8x", "16x");
    private final List<Page> pages = new ArrayList<>();
    private final Pretend game = new Pretend();
    private final View view = View.video(this);
    private int applied;
    private boolean originalOpened;
    private String warning;

    VideoTest() {
        filter.usable = false;
        pages.add(new Page("General", "Sodium", new Page.Group("", Arrays.asList(distance, vsync)),
            new Page.Group("Window", Arrays.asList(backend))));
        pages.add(new Page("Quality", "Sodium", new Page.Group("", Arrays.asList(clouds, filter))));
        pages.add(new Page("Shader packs", "Iris", () -> originalOpened = true));
        pages.add(Own.page(new Client()));
    }

    @Override
    public List<Page> pages() {
        return pages;
    }

    @Override
    public void apply() {
        applied++;
    }

    @Override
    public String warning() {
        return warning;
    }

    @Override
    public String original() {
        return "Sodium";
    }

    @Override
    public void openOriginal() {
        originalOpened = true;
    }

    private Picture frame(int width, int height) {
        Picture picture = new Picture(width, height, 2);
        view.frame(picture, game);
        return picture;
    }

    private void wait(int frames) throws InterruptedException {
        for (int i = 0; i < frames; i++) {
            Thread.sleep(40);
            frame(1600, 900);
        }
    }

    private void click(float x, float y) {
        view.input.x = x;
        view.input.y = y;
        view.input.pressed = true;
        frame(1600, 900);
    }

    private void press(String key) {
        view.input.keys.add("key.keyboard." + key);
        frame(1600, 900);
    }

    private static void save(Picture picture, String name) throws IOException {
        String folder = System.getenv("SHOTS");
        if (folder != null) {
            new File(folder).mkdirs();
            ImageIO.write(picture.image, "png", new File(folder, name + ".png"));
        }
    }

    /** Where rows are at 1600 by 900: they start after the sidebar and end 640 further. */
    private static final float LEFT = 44 + 210 + 36;
    private static final float RIGHT = LEFT + 640;

    private static float row(int number) {
        return 104 + 46 * number + 23;
    }

    @Test
    void aChangeIsAppliedOnceItIsLeftAlone() throws Exception {
        frame(1600, 900);
        click(RIGHT - 18, row(1));
        assertEquals(0, vsync.now);
        assertEquals(0, applied, "it did not wait");
        wait(12);
        assertEquals(1, applied);
        wait(12);
        assertEquals(1, applied, "nothing changed, so there was nothing to do");

        view.input.down = true;
        click(RIGHT - 104, row(0));
        assertEquals(30, distance.now);
        wait(12);
        assertEquals(1, applied, "somebody is still dragging");
        view.input.x = 0;
        wait(1);
        assertEquals(0, distance.now, "it let go of the slider");
        view.input.down = false;
        wait(12);
        assertEquals(2, applied);
    }

    @Test
    void valuesCanBeChosen() throws Exception {
        frame(1600, 900);
        // The long names don't fit next to each other, so there are arrows. The heading takes some room.
        float window = 104 + 46 * 2 + 38 + 14 + 23;
        click(RIGHT - 20, window);
        assertEquals(1, backend.now);
        click(RIGHT - 270, window);
        click(RIGHT - 270, window);
        assertEquals(2, backend.now);

        // "Quality"
        click(60, 104 + 48 + 28 + 38 + 18);
        click(RIGHT - 20, row(0));
        assertEquals(2, clouds.now);
        click(RIGHT - 60 - 30, row(0));
        assertEquals(1, clouds.now);
        click(RIGHT - 150, row(1));
        assertEquals(2, filter.now, "that one can't be used now");
    }

    @Test
    void theKeyboardIsEnough() {
        frame(1600, 900);
        press("down");
        press("right");
        assertEquals(15, distance.now);
        press("down");
        press("enter");
        assertEquals(0, vsync.now);
        press("left");
        assertEquals(0, vsync.now);
        press("escape");
        assertTrue(view.closed());
    }

    @Test
    void searchingLooksOnEveryPage() throws Exception {
        view.input.typed = "clou";
        frame(1600, 900);
        // Below the name of its page
        click(RIGHT - 90, row(0) + 38);
        assertEquals(1, clouds.now);
        save(frame(1600, 900), "video-search");
        press("escape");
        assertFalse(view.closed(), "escape should first end the search");
        press("escape");
        assertTrue(view.closed());
    }

    @Test
    void theOldMenuIsStillThere() {
        frame(1600, 900);
        click(60, 900 - 30);
        assertTrue(originalOpened);
        originalOpened = false;
        // "Shader packs" opens its own screen
        click(60, 104 + 48 + 28 + 2 * 38 + 12 + 28 + 18);
        assertTrue(originalOpened);
        // "Done"
        click(1600 - 60, 50);
        assertTrue(view.closed());
    }

    @Test
    void pictures() throws Exception {
        view.input.x = LEFT + 50;
        view.input.y = row(0);
        wait(12);
        save(frame(1600, 900), "video");
        save(frame(854, 480), "video-small");
        warning = "Restart Minecraft to finish this change";
        click(60, 104 + 48 + 28 + 3 * 38 + 2 * 40 + 18);
        wait(8);
        save(frame(1600, 900), "video-own");
    }
}
