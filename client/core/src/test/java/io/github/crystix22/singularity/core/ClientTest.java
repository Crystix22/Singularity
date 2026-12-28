package io.github.crystix22.singularity.core;

import io.github.crystix22.singularity.core.hud.HudModule;
import io.github.crystix22.singularity.core.setting.Setting;
import io.github.crystix22.singularity.core.ui.View;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import javax.imageio.ImageIO;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class ClientTest {
    private final Client client = new Client();
    private final Pretend game = new Pretend();
    private final View view = View.mods(client);

    private Module module(String id) {
        return client.modules().stream().filter(module -> module.id.equals(id)).findFirst().get();
    }

    private Setting setting(String module, String id) {
        return module(module).settings().stream().filter(setting -> setting.id.equals(id)).findFirst().get();
    }

    private HudModule hud(String id) {
        return (HudModule) module(id);
    }

    private Picture frame(int width, int height) {
        Picture picture = new Picture(width, height, 2);
        client.drawHud(picture, game);
        view.frame(picture, game);
        return picture;
    }

    /** Lets the slow fades finish. */
    private void settle() throws InterruptedException {
        for (int i = 0; i < 12; i++) {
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

    private static boolean overlap(float[] a, float[] b) {
        return a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];
    }

    @Test
    void nothingStartsOnTopOfSomethingElse() {
        Picture small = new Picture(1280, 720, 2);
        List<HudModule> all = client.hud();
        for (HudModule a : all) {
            for (HudModule b : all) {
                if (a != b) {
                    assertFalse(overlap(a.box(small, game, true), b.box(small, game, true)), a.name + " covers " + b.name);
                }
            }
        }
    }

    @Test
    void namesInTheSavedFileAreUnique() {
        Set<String> modules = new HashSet<>();
        for (Module module : client.modules()) {
            assertTrue(modules.add(module.id), module.id);
            Set<String> settings = new HashSet<>();
            for (Setting setting : module.settings()) {
                assertTrue(settings.add(setting.id) && !setting.id.equals("on") && !setting.id.equals("place"), module.id + "." + setting.id);
            }
        }
    }

    @Test
    void settingsSurviveSavingAndLoading(@TempDir Path folder) throws IOException {
        Path file = folder.resolve("new/singularity.json");
        client.load(file);
        hud("ping").on = true;
        hud("ping").place.move(700, 500, 100, 20, 1280, 720, 2);
        hud("ping").size.set(1.5f);
        client.font.now = 1;
        client.menuKey.key = "key.keyboard.m";
        client.outline.on = true;
        client.save();

        Client again = new Client();
        again.load(file);
        HudModule ping = again.hud().stream().filter(module -> module.id.equals("ping")).findFirst().get();
        assertTrue(ping.on && again.outline.on);
        assertEquals(1.5f, ping.size.get());
        assertEquals(hud("ping").place.x, ping.place.x);
        assertEquals("key.keyboard.m", again.menuKey.key);
        assertEquals(1, again.font.now);
    }

    @Test
    void damagedSettingsKeepEverythingElse(@TempDir Path folder) throws IOException {
        Path file = folder.resolve("singularity.json");
        Files.write(file, ("{\"font\": 7, \"menu\": \"nonsense\", \"modules\": {\"fps\": {\"on\": false, \"size\": \"big\","
            + " \"colour\": \"#zz\", \"place\": [1]}, \"ping\": {\"on\": true, \"size\": 99}, \"gone\": {}}}").getBytes());
        client.load(file);
        assertFalse(module("fps").on);
        assertEquals(1, hud("fps").size.get());
        assertEquals(4, hud("fps").place.x);
        assertTrue(module("ping").on);
        assertEquals(2, hud("ping").size.get());
        assertEquals("key.keyboard.right.shift", client.menuKey.key);

        Files.write(file, "not json {".getBytes());
        new Client().load(file);
        assertTrue(Files.exists(folder.resolve("singularity.json.damaged")));
    }

    @Test
    void modulesStayAtTheirEdge() {
        HudModule fps = hud("fps");
        Picture big = new Picture(1600, 900, 2);
        float[] box = fps.box(big, game, true);
        fps.place.move(1600 - box[2] - 10, 900 - box[3] - 20, box[2], box[3], 1600, 900, 2);
        float[] small = fps.box(new Picture(800, 600, 2), game, true);
        assertEquals(800 - box[2] - 10, small[0], 0.01);
        assertEquals(600 - box[3] - 20, small[1], 0.01);
    }

    @Test
    void zoomGlidesAndScrolls() throws InterruptedException {
        client.zoom.frame(game, true);
        assertEquals(1, client.zoom.power());
        assertFalse(client.zoom.scroll(1), "it took the scroll wheel while it was off");
        game.down.add("key.keyboard.c");
        for (int i = 0; i < 20; i++) {
            Thread.sleep(20);
            client.zoom.frame(game, true);
        }
        assertEquals(4, client.zoom.power(), 0.05);
        assertTrue(client.zoom.scroll(1));
        // Opening a menu lets go
        for (int i = 0; i < 25; i++) {
            Thread.sleep(20);
            client.zoom.frame(game, false);
        }
        assertEquals(1, client.zoom.power(), 0.01);
    }

    @Test
    void sprintStaysOnUntilPressedAgain() {
        for (boolean expected : new boolean[]{true, false}) {
            game.down.add("key.SPRINT");
            client.sprint.sprintKey(true);
            client.sprint.check(game);
            // Minecraft says it again while the key is held
            client.sprint.sprintKey(true);
            game.down.clear();
            client.sprint.check(game);
            assertEquals(expected, client.sprint.sprinting());
        }
        assertFalse(client.sprint.sneaking());
    }

    private boolean skipsFarChest(int seconds) {
        for (int i = 0; i < seconds * 20; i++) {
            client.tick(game);
        }
        client.boost.frame(1);
        return client.boost.skips(1, 100 * 100);
    }

    @Test
    void theBoostOnlyWorksWhenItIsNeeded() {
        assertFalse(skipsFarChest(10), "it left something out at 240 FPS");
        game.fps = 60;
        assertTrue(skipsFarChest(10));
        assertFalse(client.boost.skips(1, 20 * 20), "that chest is close");
        client.boost.frame(4);
        assertFalse(client.boost.skips(1, 100 * 100), "that chest is zoomed in on");
        // A 60 Hz screen can't show more, so there is nothing to win
        game.mostFps = 60;
        assertFalse(skipsFarChest(40));
        game.mostFps = 260;
        assertTrue(skipsFarChest(10));
        client.boost.on = false;
        assertFalse(skipsFarChest(1));
        assertFalse(client.boost.skipsParticle(0));
    }

    @Test
    void theMenuTurnsThingsOnAndClosesWithEscape() throws Exception {
        frame(1600, 900);
        assertTrue(module("fps").on);
        // The switch on the first card
        float scale = 1;
        int columns = 5;
        float wide = (1600 - 88 + 12f) / columns - 12;
        click((44 + wide - 54 + 18) * scale, 144 + 27);
        assertFalse(module("fps").on);
        click(44 + 40, 144 + 50);
        settle();
        save(frame(1600, 900), "details");
        view.input.keys.add("key.keyboard.escape");
        frame(1600, 900);
        assertFalse(view.closed(), "escape should first go back to the list");
        view.input.typed = "zoom";
        settle();
        save(frame(1600, 900), "search");
        view.input.keys.add("key.keyboard.escape");
        frame(1600, 900);
        assertTrue(view.closed());
    }

    @Test
    void draggingMovesAndSnaps() throws Exception {
        // "Edit HUD"
        click(1500, 46);
        frame(1600, 900);
        HudModule fps = hud("fps");
        float[] box = fps.box(new Picture(1600, 900, 2), game, true);
        view.input.down = true;
        click(box[0] + 5, box[1] + 5);
        view.input.x = 800 - box[2] / 2 + 5 + 3;
        view.input.y = 300;
        save(frame(1600, 900), "editor");
        box = fps.box(new Picture(1600, 900, 2), game, true);
        assertEquals(800, box[0] + box[2] / 2, 0.6, "it did not snap to the middle");
        assertEquals(295, box[1], 0.6);
        view.input.down = false;
        frame(1600, 900);
    }

    /** With SHOTS set to a folder the pages are also saved as pictures. */
    private static void save(Picture picture, String name) throws IOException {
        String folder = System.getenv("SHOTS");
        if (folder != null) {
            new File(folder).mkdirs();
            ImageIO.write(picture.image, "png", new File(folder, name + ".png"));
        }
    }

    @Test
    void picturesOfEverything() throws Exception {
        settle();
        save(frame(1600, 900), "menu");
        save(frame(854, 480), "menu-small");
        client.modules().forEach(module -> module.on = true);
        game.effects.add(new Effect("speed", "Speed", 2, 1780));
        game.effects.add(new Effect("wither", "Wither", 1, 90));
        game.down.add("key.FORWARD");
        game.down.add("key.ATTACK");
        Picture picture = new Picture(1600, 900, 2);
        for (int i = 0; i < 8; i++) {
            Thread.sleep(40);
            picture = new Picture(1600, 900, 2);
            client.drawHud(picture, game);
        }
        client.crosshair.draw(picture, 800, 450, 2);
        save(picture, "hud");
        click(44 + 250 + 90, 46);
        settle();
        save(frame(1600, 900), "settings");
    }
}
