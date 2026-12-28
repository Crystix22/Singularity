package io.github.crystix22.singularity.core.video;

import io.github.crystix22.singularity.core.video.Knob.Effect;

import java.util.HashMap;
import java.util.Map;

/** Minecraft doesn't explain most of its own settings, so we do. They go by Minecraft's names for the words on the button. */
public final class Hint {
    private static final Map<String, Hint> ALL = new HashMap<>();

    static {
        add("renderDistance", Effect.BIG, "How far you can see, in chunks of 16 blocks. The setting that matters most for your FPS.");
        add("simulationDistance", Effect.MEDIUM, "How far away animals move, crops grow and redstone works. Mostly work for the processor.");
        add("framerateLimit", null, "The game never goes faster than this. A limit just above your screen's speed keeps your PC cool and quiet.");
        add("vsync", null, "Waits for your screen, so the picture never tears. It adds a little delay to your mouse.");
        add("inactivityFpsLimit", null, "Slows the game down when it's minimised or when you've been away for a while.");
        add("guiScale", null, "The size of buttons, the hotbar and Minecraft's own menus.");
        add("fullscreen", null, "Uses the whole screen.");
        add("gamma", null, "How light dark places look.");
        add("graphics.preset", Effect.BIG, "Changes most of the settings below in one go.");
        add("biomeBlendRadius", Effect.SMALL, "How softly the colours of grass and water change from one biome to the next. Only costs time while chunks load.");
        add("prioritizeChunkUpdates", Effect.SMALL, "Whether blocks you change are shown in the same frame. That can cause a stutter.");
        add("ao", Effect.SMALL, "Soft shadows in the corners between blocks.");
        add("renderClouds", Effect.SMALL, "Fast clouds are flat, fancy ones are blocks.");
        add("renderCloudsDistance", Effect.SMALL, "How far away you can still see clouds.");
        add("particles", Effect.MEDIUM, "Smoke, sparks, rain splashes and everything else that flies about.");
        add("mipmapLevels", Effect.SMALL, "Makes blocks far away smooth instead of flickering.");
        add("entityShadows", Effect.SMALL, "A round shadow under animals, monsters and players.");
        add("entityDistanceScaling", Effect.MEDIUM, "How far away you can still see animals, monsters and items. Matters most on farms.");
        add("cutoutLeaves", Effect.MEDIUM, "Leaves you can look through. Forests are faster without.");
        add("weatherRadius", Effect.SMALL, "How far around you rain and snow fall.");
        add("textureFiltering", Effect.SMALL, "Keeps the ground sharp when you look along it.");
        add("maxAnisotropy", Effect.SMALL, "How hard the filter works. Only does something with anisotropic filtering.");
        add("improvedFog", Effect.SMALL, "Fog that fits better around caves and water.");
        add("improvedTransparency", Effect.MEDIUM, "Draws water, clouds and particles behind each other in the right order.");
        add("autosaveIndicator", null, "Shows a small sign while the world is being saved.");
        add("vignette", null, "Makes the edges of the screen darker in dark places.");
        add("attackIndicator", null, "Shows when your next hit is at full strength.");
        add("chunkFade", null, "How slowly new parts of the world fade in.");
        add("accessibility.menu_background_blurriness", Effect.SMALL, "How blurry the world is behind a menu.");
    }

    public final String about;
    /** Null when it hardly matters. */
    public final Effect effect;

    private Hint(Effect effect, String about) {
        this.about = about;
        this.effect = effect;
    }

    private static void add(String name, Effect effect, String about) {
        ALL.put("options." + name, new Hint(effect, about));
    }

    /** Null for a setting that is newer than we are. */
    public static Hint of(String name) {
        return ALL.get(name);
    }
}
