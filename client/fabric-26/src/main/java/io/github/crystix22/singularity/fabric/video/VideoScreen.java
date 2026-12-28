package io.github.crystix22.singularity.fabric.video;

import io.github.crystix22.singularity.core.ui.View;
import io.github.crystix22.singularity.fabric.MenuScreen;
import io.github.crystix22.singularity.fabric.Singularity;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.options.VideoSettingsScreen;
import net.minecraft.network.chat.Component;

import java.util.function.Function;

/** Every graphics setting in one menu. */
public final class VideoScreen extends MenuScreen {
    private static final String SODIUM = "net.caffeinemc.mods.sodium.client.gui.VideoSettingsScreen";
    /** The menu we replace, when somebody asked for it. */
    private static Screen original;

    private final Source source;

    private VideoScreen(Source source, Screen before) {
        super(Component.translatable("options.videoTitle"), View.video(source), before);
        this.source = source;
    }

    /** Ours instead of one of the menus it replaces, and any other screen just as it is. */
    public static Screen instead(Screen wanted) {
        Function<Runnable, Source> source;
        if (wanted == null || !Singularity.CLIENT.video.on) {
            return wanted;
        } else if (wanted.getClass() == VideoSettingsScreen.class) {
            source = VanillaSource::new;
        } else if (wanted.getClass().getName().equals(SODIUM)) {
            source = SodiumSource::new;
        } else {
            return wanted;
        }
        Screen now = Minecraft.getInstance().gui.screen();
        if (wanted == original || now != null && now == original) {
            original = wanted;
            return wanted;
        }
        try {
            return new VideoScreen(source.apply(() -> {
                original = wanted;
                Minecraft.getInstance().gui.setScreen(wanted);
            }), now);
        } catch (RuntimeException | LinkageError e) {
            // Probably a Sodium that is newer than we are
            Singularity.LOG.error("Could not build the video settings, so the original menu opens", e);
            return wanted;
        }
    }

    @Override
    public void added() {
        super.added();
        original = null;
        source.open();
    }

    @Override
    public void removed() {
        super.removed();
        source.close();
    }

    @Override
    public boolean isPauseScreen() {
        return true;
    }
}
