package io.github.crystix22.singularity.test;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.fabric.MenuScreen;
import io.github.crystix22.singularity.fabric.Singularity;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.TestInput;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.fabric.api.client.gametest.v1.screenshot.TestScreenshotOptions;
import net.minecraft.client.Minecraft;

import java.util.function.Predicate;

/** Plays the real game: every feature is used the way a player would, then checked. */
public final class RealGame implements FabricClientGameTest {
    private final Client client = Singularity.CLIENT;
    private ClientGameTestContext game;

    private void check(String what, Predicate<Minecraft> right) {
        if (!game.computeOnClient(right::test)) {
            throw new AssertionError(what);
        }
        System.out.println("OK: " + what);
    }

    private void picture(String name) {
        game.takeScreenshot(TestScreenshotOptions.of(name).disableCounterPrefix());
    }

    private static InputConstants.Key key(String name) {
        return InputConstants.getKey(name);
    }

    @Override
    public void runTest(ClientGameTestContext context) {
        if (System.getenv("SPEED") != null || System.getenv("MENUS") != null || System.getenv("VIDEO") != null) {
            return;
        }
        game = context;
        TestInput input = context.getInput();
        input.resizeWindow(1600, 900);
        context.runOnClient(minecraft -> {
            minecraft.options.guiScale().set(2);
            minecraft.resizeGui();
        });
        try (TestSingleplayerContext world = context.worldBuilder().create()) {
            context.waitTicks(60);
            for (String command : new String[]{
                "item replace entity @a armor.head with diamond_helmet[damage=60]",
                "item replace entity @a armor.feet with golden_boots[damage=85]",
                "item replace entity @a weapon.mainhand with diamond_sword",
                "effect give @a speed 90 1", "effect give @a jump_boost 4",
            }) {
                world.getServer().runCommand(command);
            }
            input.lookAt(0, 35);
            context.waitTicks(20);
            picture("1-usual");

            // Every module at once
            context.runOnClient(minecraft -> client.modules().forEach(module -> module.on = !module.id.equals("fullbright") && !module.id.equals("time")));
            context.waitTicks(5);
            picture("2-everything");

            // Zoom
            input.holdKey(key("key.keyboard.c"));
            context.waitTicks(20);
            check("zoom gets close", minecraft -> Math.abs(client.zoom.power() - 4) < 0.1);
            picture("3-zoom");
            input.scroll(2);
            context.waitTicks(20);
            check("scrolling zooms further", minecraft -> client.zoom.power() > 4.5);
            check("scrolling did not change the held item", minecraft -> minecraft.player.getInventory().getSelectedSlot() == 0);
            input.releaseKey(key("key.keyboard.c"));
            context.waitTicks(20);
            check("zoom lets go", minecraft -> client.zoom.power() < 1.01);

            // Toggle sprint
            input.pressKey(options -> options.keySprint);
            context.waitTicks(2);
            input.holdKeyFor(options -> options.keyUp, 15);
            check("one press keeps sprinting on", minecraft -> client.sprint.sprinting());
            input.holdKey(options -> options.keyUp);
            context.waitTicks(10);
            check("the player really sprints", minecraft -> minecraft.player.isSprinting());
            picture("4-sprinting");
            input.releaseKey(options -> options.keyUp);

            // Clicks
            for (int i = 0; i < 5; i++) {
                input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
                context.waitTick();
            }
            picture("5-clicks");

            // Time, and seeing in the dark
            world.getServer().runCommand("time set midnight");
            context.waitTicks(10);
            picture("6-midnight");
            context.runOnClient(minecraft -> client.fullbright.on = true);
            context.waitTicks(5);
            picture("7-fullbright");
            context.runOnClient(minecraft -> {
                client.fullbright.on = false;
                client.time.on = true;
            });
            context.waitTicks(5);
            picture("8-noon-at-midnight");

            // Hitting something
            world.getServer().runCommand("execute at @p run summon husk ~ ~ ~2 {NoAI:1b,Silent:1b}");
            input.lookAt(0, 0);
            context.waitTicks(20);
            input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
            context.waitTicks(5);
            picture("9-hit");
            world.getServer().runCommand("kill @e[type=husk]");

            // The menu
            input.pressKey(key("key.keyboard.right.shift"));
            context.waitForScreen(MenuScreen.class);
            context.waitTicks(20);
            picture("a-menu");
            boolean before = client.modules().get(0).on;
            input.setCursorPos(301, 171);
            context.waitTicks(2);
            input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
            context.waitTicks(5);
            check("the switch on a card works", minecraft -> client.modules().get(0).on != before);
            input.typeChars("zoom");
            context.waitTicks(5);
            picture("b-search");
            input.setCursorPos(100, 215);
            input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
            context.waitTicks(10);
            picture("c-details");
            input.pressKey(key("key.keyboard.escape"));
            context.waitTicks(3);
            check("escape goes back first", minecraft -> minecraft.gui.screen() instanceof MenuScreen);
            input.setCursorPos(1500, 46);
            input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
            context.waitTicks(5);
            picture("d-editor");
            input.pressKey(key("key.keyboard.escape"));
            context.waitTicks(3);
            input.pressKey(key("key.keyboard.escape"));
            context.waitFor(minecraft -> minecraft.gui.screen() == null);
        }
    }
}
