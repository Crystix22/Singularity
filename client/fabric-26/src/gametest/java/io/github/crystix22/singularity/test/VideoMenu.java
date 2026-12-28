package io.github.crystix22.singularity.test;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.fabric.BlackHole;
import io.github.crystix22.singularity.fabric.Singularity;
import io.github.crystix22.singularity.fabric.video.VideoScreen;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.TestInput;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.fabric.api.client.gametest.v1.screenshot.TestScreenshotOptions;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;

import java.util.function.Predicate;

/** Changes graphics settings the way a player would, and looks at whether the game really changed. */
public final class VideoMenu implements FabricClientGameTest {
    /** The right end of a row at 1600 by 900. */
    private static final int RIGHT = 44 + 210 + 36 + 640;

    private final Client client = Singularity.CLIENT;
    private ClientGameTestContext game;
    private TestInput input;

    private void check(String what, Predicate<Minecraft> right) {
        if (!game.computeOnClient(right::test)) {
            picture("video-wrong");
            throw new AssertionError(what);
        }
        System.out.println("OK: " + what);
    }

    private void picture(String name) {
        game.takeScreenshot(TestScreenshotOptions.of(name).disableCounterPrefix());
    }

    private void press(String key) {
        input.pressKey(InputConstants.getKey("key.keyboard." + key));
        game.waitTicks(3);
    }

    private void click(int x, int y) {
        input.setCursorPos(x, y);
        game.waitTicks(2);
        input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
        game.waitTicks(12);
    }

    private void open() {
        game.waitForScreen(OptionsScreen.class);
        game.clickScreenButton("options.video");
        game.waitTicks(20);
    }

    private int distance() {
        return game.computeOnClient(minecraft -> minecraft.options.renderDistance().get());
    }

    @Override
    public void runTest(ClientGameTestContext context) {
        if (System.getenv("SPEED") != null || System.getenv("MENUS") != null) {
            return;
        }
        game = context;
        input = context.getInput();
        input.resizeWindow(1600, 900);
        context.runOnClient(minecraft -> {
            minecraft.options.guiScale().set(2);
            minecraft.resizeGui();
        });
        context.waitForScreen(TitleScreen.class);
        context.setScreen(() -> new OptionsScreen(new TitleScreen(), Minecraft.getInstance().options));
        open();
        check("our video settings open", minecraft -> minecraft.gui.screen() instanceof VideoScreen);
        input.setCursorPos(500, 130);
        context.waitTicks(5);
        picture("video-1");
        int y = 104 + 48 + 28 + 18;
        for (int page = 2; page <= 3; page++) {
            y += 38;
            click(80, y);
            input.setCursorPos(500, 220);
            context.waitTicks(5);
            picture("video-" + page);
        }
        click(1520, 50);
        check("done goes back", minecraft -> minecraft.gui.screen() instanceof OptionsScreen);

        try (TestSingleplayerContext world = context.worldBuilder().create()) {
            context.waitTicks(40);
            input.lookAt(0, 10);
            context.setScreen(() -> new OptionsScreen(new PauseScreen(true), Minecraft.getInstance().options));
            open();
            input.setCursorPos(500, 130);
            context.waitTicks(5);
            picture("video-4-world");

            input.typeChars("render dist");
            context.waitTicks(3);
            int before = distance();
            // The slider, in the middle
            click(RIGHT - 104 - 100, 104 + 38 + 23);
            picture("video-5-search");
            int middle = distance();
            check("the slider works", minecraft -> middle != before && middle > 10);
            press("down");
            press("right");
            context.waitTicks(10);
            check("the arrow keys work", minecraft -> minecraft.options.renderDistance().get() == middle + 1);

            press("escape");
            input.typeChars("entity shad");
            context.waitTicks(3);
            boolean shadows = context.computeOnClient(minecraft -> minecraft.options.entityShadows().get());
            click(RIGHT - 18, 104 + 38 + 23);
            check("a switch works", minecraft -> minecraft.options.entityShadows().get() != shadows);

            press("escape");
            input.typeChars("mipmap");
            context.waitTicks(3);
            int levels = context.computeOnClient(minecraft -> minecraft.options.mipmapLevels().get());
            press("down");
            press("left");
            context.waitTicks(10);
            picture("video-6-textures");
            check("nothing loads while the menu is open", minecraft -> minecraft.gui.overlay() == null);
            press("escape");
            press("escape");
            check("escape leaves in the end", minecraft -> minecraft.gui.screen() instanceof OptionsScreen);
            check("the textures changed", minecraft -> minecraft.options.mipmapLevels().get() == levels - 1);
            context.waitTicks(5);
            context.waitFor(minecraft -> minecraft.gui.overlay() == null, 600);

            open();
            click(120, 870);
            check("the original menu is still there", minecraft -> !(minecraft.gui.screen() instanceof VideoScreen)
                && minecraft.gui.screen().getClass().getSimpleName().equals("VideoSettingsScreen"));
            picture("video-7-original");
            press("escape");
            open();
            check("and ours comes back", minecraft -> minecraft.gui.screen() instanceof VideoScreen);
            press("escape");
            client.video.on = false;
            open();
            check("it can be turned off", minecraft -> minecraft.gui.screen().getClass().getSimpleName().equals("VideoSettingsScreen"));
            client.video.on = true;
            press("escape");
            context.setScreen(() -> new PauseScreen(true));
            context.waitTicks(15);
            picture("video-8-pause");
            context.setScreen(() -> null);
        }
        context.waitForScreen(TitleScreen.class);
        context.waitTicks(40);
        check("the black hole survived loading everything again", minecraft -> BlackHole.on());
        picture("video-9-title");
    }
}
