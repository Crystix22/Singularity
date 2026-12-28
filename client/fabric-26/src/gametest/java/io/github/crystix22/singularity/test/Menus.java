package io.github.crystix22.singularity.test;

import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.fabric.BlackHole;
import io.github.crystix22.singularity.fabric.MenuScreen;
import io.github.crystix22.singularity.fabric.Singularity;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.screenshot.TestScreenshotOptions;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.options.AccessibilityOptionsScreen;
import net.minecraft.client.gui.screens.options.LanguageSelectScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.options.SoundOptionsScreen;
import net.minecraft.client.gui.screens.options.VideoSettingsScreen;
import net.minecraft.client.gui.screens.worldselection.CreateWorldScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;

import java.util.function.Function;
import java.util.function.Predicate;

/** Goes through Minecraft's menus with the black hole, the title screen and the theme. */
public final class Menus implements FabricClientGameTest {
    private final Client client = Singularity.CLIENT;
    private ClientGameTestContext game;

    private void check(String what, Predicate<Minecraft> right) {
        if (!game.computeOnClient(right::test)) {
            throw new AssertionError(what);
        }
        System.out.println("OK: " + what);
    }

    private void picture(String name) {
        game.takeScreenshot(TestScreenshotOptions.of("menus-" + name).disableCounterPrefix());
    }

    @Override
    public void runTest(ClientGameTestContext context) {
        if (System.getenv("SPEED") != null || System.getenv("VIDEO") != null) {
            return;
        }
        game = context;
        context.getInput().resizeWindow(1600, 900);
        context.runOnClient(minecraft -> {
            minecraft.options.guiScale().set(2);
            minecraft.resizeGui();
        });
        context.waitForScreen(TitleScreen.class);
        context.waitTicks(60);
        picture("1-title");
        check("the black hole is drawn", minecraft -> BlackHole.on());
        Screen title = context.computeOnClient(minecraft -> minecraft.gui.screen());
        show("2-options", minecraft -> new OptionsScreen(title, minecraft.options));
        context.getInput().setCursorPos(1000, 250);
        context.waitTicks(10);
        picture("3-hover");
        show("4-sounds", minecraft -> new SoundOptionsScreen(title, minecraft.options));
        show("5-access", minecraft -> new AccessibilityOptionsScreen(title, minecraft.options));
        show("6-language", minecraft -> new LanguageSelectScreen(title, minecraft.options, minecraft.getLanguageManager()));
        show("7-worlds", minecraft -> new SelectWorldScreen(title));
        context.runOnClient(minecraft -> CreateWorldScreen.openFresh(minecraft, () -> minecraft.gui.setScreen(title)));
        context.waitForScreen(CreateWorldScreen.class);
        context.waitTicks(20);
        picture("8-create");
        show("9-servers", minecraft -> new JoinMultiplayerScreen(title));
        show("a-mods", minecraft -> new MenuScreen(title));
        context.getInput().resizeWindow(700, 500);
        show("b-small", minecraft -> title);
        context.getInput().resizeWindow(1600, 900);
        client.title.on = false;
        show("c-vanilla", minecraft -> new TitleScreen());
        client.title.on = true;
        scale(4);
        show("d-big", minecraft -> title);
        show("e-big-video", minecraft -> new VideoSettingsScreen(title, minecraft, minecraft.options));
        scale(2);
        client.theme.on = false;
        client.space.on = false;
        show("f-plain", minecraft -> new OptionsScreen(title, minecraft.options));
        client.theme.on = true;
        client.space.on = true;
        context.setScreen(() -> title);
        context.waitTicks(5);
    }

    private void scale(int scale) {
        game.runOnClient(minecraft -> {
            minecraft.options.guiScale().set(scale);
            minecraft.resizeGui();
        });
    }

    private void show(String name, Function<Minecraft, Screen> screen) {
        game.runOnClient(minecraft -> minecraft.gui.setScreen(screen.apply(minecraft)));
        game.waitTicks(25);
        picture(name);
    }
}
