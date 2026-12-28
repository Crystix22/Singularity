package io.github.crystix22.singularity.fabric;

import io.github.crystix22.singularity.core.Client;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.multiplayer.ClientPacketListener;
import net.minecraft.resources.Identifier;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.io.IOException;

/** Connects the core to Minecraft. */
public final class Singularity implements ClientModInitializer {
    public static final Logger LOG = LoggerFactory.getLogger("Singularity");
    public static final Client CLIENT = new Client();
    public static final Bridge GAME = new Bridge();

    private ClientPacketListener connection;
    private int hurtTime;

    @Override
    public void onInitializeClient() {
        try {
            CLIENT.load(FabricLoader.getInstance().getConfigDir().resolve("singularity.json"));
        } catch (IOException e) {
            LOG.error("Could not read the settings, so the usual ones are used", e);
        }
        HudElementRegistry.addLast(id("hud"), Singularity::hud);
        HudElementRegistry.replaceElement(VanillaHudElements.MOB_EFFECTS, vanilla -> graphics -> {
            if (!(CLIENT.potions.on && CLIENT.potions.replace.on)) {
                vanilla.extractRenderState(graphics);
            }
        });
        HudElementRegistry.replaceElement(VanillaHudElements.SCOREBOARD, vanilla -> graphics -> {
            if (!CLIENT.scoreboard.on) {
                vanilla.extractRenderState(graphics);
            } else if (!CLIENT.hideScores.on) {
                float size = CLIENT.scoreSize.get();
                graphics.pose().pushMatrix();
                graphics.pose().scaleAround(size, graphics.guiWidth(), graphics.guiHeight() / 2f);
                vanilla.extractRenderState(graphics);
                graphics.pose().popMatrix();
            }
        });
        TitleLook.register();
        ClientTickEvents.END_CLIENT_TICK.register(this::tick);
        ClientLifecycleEvents.CLIENT_STOPPING.register(minecraft -> {
            save();
            BlackHole.close();
        });
    }

    public static Identifier id(String path) {
        return Identifier.fromNamespaceAndPath("singularity", path);
    }

    /** Whether keys belong to the game and not to a menu. */
    public static boolean free() {
        Minecraft minecraft = Minecraft.getInstance();
        return minecraft.gui.screen() == null && minecraft.gui.overlay() == null && minecraft.isWindowActive();
    }

    public static void save() {
        try {
            CLIENT.save();
        } catch (IOException e) {
            LOG.error("Could not save the settings", e);
        }
    }

    private static void hud(GuiGraphicsExtractor graphics) {
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.gui.screen() instanceof MenuScreen
            || minecraft.gui.hud.getDebugOverlay().showDebugScreen()) {
            return;
        }
        McCanvas canvas = new McCanvas(graphics);
        CLIENT.drawHud(canvas, GAME);
        canvas.close();
    }

    private void tick(Minecraft minecraft) {
        BlackHole.tick();
        ClientPacketListener now = minecraft.getConnection();
        if (now != connection) {
            connection = now;
            CLIENT.leave();
            if (now != null) {
                CLIENT.join();
            }
        }
        if (minecraft.player == null || minecraft.level == null) {
            return;
        }
        if (minecraft.player.hurtTime > hurtTime) {
            CLIENT.hurt();
        }
        hurtTime = minecraft.player.hurtTime;
        CLIENT.tick(GAME);
    }

    /** A key or mouse button went down or up in the game. */
    public static void key(String name, boolean down) {
        if (CLIENT.opensMenu(name, down) && free()) {
            Minecraft minecraft = Minecraft.getInstance();
            minecraft.execute(() -> minecraft.gui.setScreen(new MenuScreen(null)));
        }
    }
}
