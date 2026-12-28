package io.github.crystix22.singularity.test;

import io.github.crystix22.singularity.core.play.Boost;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Setting;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;
import io.github.crystix22.singularity.fabric.Singularity;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestServerContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.fabric.api.client.gametest.v1.screenshot.TestScreenshotOptions;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.minecraft.client.InactivityFpsLimit;

import java.util.Arrays;

/** Measures the FPS boost at a busy base. Only runs when SPEED is set. */
public final class SpeedTest implements ClientModInitializer, FabricClientGameTest {
    private static final long[] TIMES = new long[1 << 17];
    private static int count;

    private final Boost boost = Singularity.CLIENT.boost;

    @Override
    public void onInitializeClient() {
        HudElementRegistry.addLast(Singularity.id("speed_test"), graphics -> {
            if (count < TIMES.length) {
                TIMES[count++] = System.nanoTime();
            }
        });
    }

    private Setting setting(String id) {
        return boost.settings().stream().filter(setting -> setting.id.equals(id)).findFirst().orElseThrow();
    }

    /** Without a strength the boost is off. */
    private void measure(ClientGameTestContext game, String name, int strength, boolean picture) {
        game.runOnClient(minecraft -> {
            boost.on = strength >= 0;
            ((Choice) setting("strength")).now = Math.max(0, strength);
            ((Switch) setting("auto")).on = false;
        });
        // Particles that are already there live for a while
        game.waitTicks(60);
        game.runOnClient(minecraft -> count = 0);
        game.waitTicks(80);
        double[] frames = game.computeOnClient(minecraft -> {
            double[] all = new double[count - 1];
            for (int i = 0; i < all.length; i++) {
                all[i] = (TIMES[i + 1] - TIMES[i]) / 1e6;
            }
            return all;
        });
        Arrays.sort(frames);
        double mean = Arrays.stream(frames).average().orElseThrow();
        double worst = Arrays.stream(frames, frames.length * 99 / 100, frames.length).average().orElseThrow();
        System.out.printf("OK: %-8s %6.1f FPS, %6.1f in the slowest 1%%, %.2f ms in the middle%n",
            name, 1000 / mean, 1000 / worst, frames[frames.length / 2]);
        if (picture) {
            game.takeScreenshot(TestScreenshotOptions.of("speed-" + name).disableCounterPrefix());
        }
    }

    @Override
    public void runTest(ClientGameTestContext game) {
        if (System.getenv("SPEED") == null) {
            return;
        }
        game.getInput().resizeWindow(1600, 900);
        game.runOnClient(minecraft -> {
            minecraft.options.inactivityFpsLimit().set(InactivityFpsLimit.MINIMIZED);
            minecraft.options.enableVsync().set(false);
            minecraft.options.framerateLimit().set(260);
            minecraft.options.renderDistance().set(12);
        });
        try (TestSingleplayerContext world = game.worldBuilder().create()) {
            TestServerContext server = world.getServer();
            game.waitTicks(40);
            game.getInput().lookAt(0, 5);
            measure(game, "empty", -1, false);
            build(server);
            game.waitTicks(100);
            for (int round = 0; round < 2; round++) {
                measure(game, "off", -1, round == 0);
                measure(game, "light", 0, round == 0);
                measure(game, "medium", 1, round == 0);
                measure(game, "strong", 2, round == 0);
            }
            // By itself it should turn on, because no PC gets this many here
            game.runOnClient(minecraft -> {
                ((Switch) setting("auto")).on = true;
                ((Slider) setting("goal")).set(360);
                boost.leave();
            });
            game.waitTicks(100);
            if (!game.computeOnClient(minecraft -> boost.skips(0.1, 100 * 100))) {
                throw new AssertionError("the boost did not turn itself on");
            }
            System.out.println("OK: it turns itself on");
        }
    }

    /** Storage, item frames, armour stands, animals and campfires, from close by to 100 blocks away. */
    private static void build(TestServerContext server) {
        server.runCommand("gamerule max_command_sequence_length 100000");
        for (int i = 0; i < 400; i++) {
            server.runCommand("setblock " + (i % 20 * 2 - 20) + " -60 " + (10 + i / 20 * 5) + " chest");
        }
        for (int i = 0; i < 300; i++) {
            int x = i % 30 - 15;
            int y = -59 + i / 30;
            server.runCommand("setblock " + x + " " + y + " 71 stone");
            server.runCommand("summon item_frame " + x + " " + y + " 70 {Facing:2b,Item:{id:\"diamond_sword\"}}");
        }
        for (int i = 0; i < 200; i++) {
            server.runCommand("summon armor_stand " + (i % 20 * 2 - 19) + " -60 " + (12 + i / 20 * 10)
                + " {equipment:{head:{id:\"iron_helmet\"},chest:{id:\"iron_chestplate\"}}}");
        }
        for (int i = 0; i < 200; i++) {
            server.runCommand("summon cow " + (i % 20 * 3 - 30) + " -60 " + (13 + i / 20 * 9) + " {NoAI:1b,Silent:1b}");
        }
        for (int i = 0; i < 100; i++) {
            server.runCommand("setblock " + (i % 10 * 5 - 24) + " -60 " + (11 + i / 10 * 6) + " campfire");
        }
    }
}
