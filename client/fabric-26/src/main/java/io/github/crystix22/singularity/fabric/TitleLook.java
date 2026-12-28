package io.github.crystix22.singularity.fabric;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Face;
import io.github.crystix22.singularity.core.look.Title;
import io.github.crystix22.singularity.fabric.mixin.SplashAccess;
import net.fabricmc.fabric.api.client.screen.v1.ScreenEvents;
import net.fabricmc.fabric.api.client.screen.v1.Screens;
import net.fabricmc.fabric.api.event.Event;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.PlainTextButton;
import net.minecraft.client.gui.components.SplashRenderer;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;

/** Our title screen. It's still Minecraft's own one, with its buttons moved, so other mods' buttons work too. */
public final class TitleLook {
    private static final int COLUMN = 200;
    /** Room for the name and the yellow text above the buttons. */
    private static final int HEAD = 62;
    private static final Component NAME = Component.literal("Singularity");
    private static final Tooltip ABOUT = Tooltip.create(Component.literal("Choose what Singularity does, and how it looks"));

    private static int left;
    private static int middle;
    private static int nameWidth;
    /** How far the buttons were moved, for things Minecraft draws next to them. */
    public static int movedX;
    public static int movedY;
    private static Screen last;
    private static String splash = "";

    private TitleLook() {
    }

    static void register() {
        // After other mods, so that their buttons are there already
        ScreenEvents.AFTER_INIT.addPhaseOrdering(Event.DEFAULT_PHASE, Singularity.id("last"));
        ScreenEvents.AFTER_INIT.register(Singularity.id("last"), (minecraft, screen, width, height) -> {
            if (screen instanceof TitleScreen && ours()) {
                arrange(screen, width, height);
            } else if (screen instanceof TitleScreen || screen instanceof PauseScreen pause && pause.showsPauseMenu()) {
                addSmall(screen);
            }
        });
    }

    public static boolean ours() {
        return Singularity.CLIENT.title.on;
    }

    private static void arrange(Screen screen, int width, int height) {
        List<AbstractWidget> widgets = Screens.getWidgets(screen);
        List<AbstractWidget> column = new ArrayList<>();
        int top = height;
        int bottom = 0;
        for (AbstractWidget each : widgets) {
            boolean central = each.getRight() > width / 2 - 130 && each.getX() < width / 2 + 130;
            if (central && each.getBottom() < height - 10) {
                column.add(each);
                top = Math.min(top, each.getY());
                bottom = Math.max(bottom, each.getBottom());
            }
        }
        if (column.isEmpty()) {
            return;
        }
        left = Math.max(12, Math.min(Math.round(width * 0.075f), (width - COLUMN) / 2));
        nameWidth = Math.min(width - 2 * left, Math.max(COLUMN, Math.min(320, Math.round(width * 0.42f))));
        int goal = Math.min((height - HEAD - (bottom - top)) / 2 + HEAD, height - 26 - (bottom - top));
        middle = goal - HEAD + 16;
        movedX = left - (width / 2 - 100);
        movedY = goal - top;
        for (AbstractWidget each : column) {
            each.setPosition(each.getX() + movedX, each.getY() + movedY);
        }
        List<AbstractWidget> icons = icons(column);
        int room = COLUMN - 24 * icons.size();
        if (!icons.isEmpty() && room >= 60) {
            for (int i = 0; i < icons.size(); i++) {
                icons.get(i).setX(left + room + 4 + 24 * i);
            }
            widgets.add(Button.builder(NAME, button -> open(screen))
                .bounds(left, icons.getFirst().getY(), room, 20).tooltip(ABOUT).build());
        }
        if (screen != last) {
            last = screen;
            splash = Singularity.CLIENT.title.pick();
        }
    }

    /** The row of small square buttons, from left to right. */
    private static List<AbstractWidget> icons(List<AbstractWidget> widgets) {
        Map<Integer, List<AbstractWidget>> rows = widgets.stream()
            .filter(each -> each.getWidth() == 20 && each.getHeight() == 20)
            .collect(Collectors.groupingBy(AbstractWidget::getY));
        List<AbstractWidget> most = new ArrayList<>();
        for (List<AbstractWidget> row : rows.values()) {
            if (row.size() > most.size()) {
                most = row;
            }
        }
        most.sort((a, b) -> Integer.compare(a.getX(), b.getX()));
        return most;
    }

    /** Adds a small button to Minecraft's own row, so you can always get to our menu. */
    private static void addSmall(Screen screen) {
        List<AbstractWidget> widgets = Screens.getWidgets(screen);
        List<AbstractWidget> icons = icons(widgets);
        if (icons.isEmpty()) {
            return;
        }
        for (AbstractWidget each : icons) {
            each.setX(each.getX() - 12);
        }
        widgets.add(new SmallButton(icons.getLast().getRight() + 4, icons.getLast().getY(), screen));
    }

    private static void open(Screen from) {
        Minecraft.getInstance().gui.setScreen(new MenuScreen(from));
    }

    public static void name(GuiGraphicsExtractor graphics, float alpha) {
        McCanvas canvas = new McCanvas(graphics);
        float scale = canvas.guiScale();
        Singularity.CLIENT.title.name(canvas, left * scale, middle * scale, nameWidth * scale, alpha);
        canvas.close();
    }

    /** The yellow text at the end of the name. */
    public static void splash(GuiGraphicsExtractor graphics, SplashRenderer minecrafts, float alpha) {
        String splash = Singularity.CLIENT.title.splash.now == 0 ? TitleLook.splash
            : ((SplashAccess) minecrafts).singularity$words().getString();
        McCanvas canvas = new McCanvas(graphics);
        float scale = canvas.guiScale();
        float beat = 1 - 0.05f * (float) Math.abs(Math.sin(System.nanoTime() / 1e9 % 1 * Math.PI * 2));
        float wide = canvas.textWidth(splash, Face.BODY, 48) / 48;
        int size = Math.round(Math.min(14, nameWidth * 0.5f / wide) * scale);
        float width = canvas.textWidth(splash, Face.BODY, size);
        graphics.pose().pushMatrix();
        graphics.pose().translate(Math.min((left + nameWidth) * scale - width * 0.32f, canvas.width() - width * 0.6f), (middle + 23) * scale);
        graphics.pose().rotate(-0.16f);
        graphics.pose().scale(beat);
        int off = Math.max(1, Math.round(scale / 2));
        float feet = size * Face.BODY.capital / 2;
        canvas.text(splash, Face.BODY, size, -width / 2 + off, feet + off, Colours.fade(0xC0201400, alpha), false);
        canvas.text(splash, Face.BODY, size, -width / 2, feet, Colours.fade(Title.SPLASH, alpha), false);
        graphics.pose().popMatrix();
        canvas.close();
    }

    /** The small print at the bottom left. */
    public static void version(GuiGraphicsExtractor graphics, String version, float alpha) {
        McCanvas canvas = new McCanvas(graphics);
        float scale = canvas.guiScale();
        String own = FabricLoader.getInstance().getModContainer("singularity")
            .map(mod -> mod.getMetadata().getVersion().getFriendlyString()).orElse("");
        int size = Math.round(8 * scale);
        float wide = canvas.textWidth(Title.LEGAL, Face.BODY, size) + 8 * scale;
        float rights = canvas.textWidth(Component.translatable("title.credits").getString(), Face.BODY, size) + 8 * scale;
        // Above Mojang's line when there is no room next to it
        int low = wide + rights <= canvas.width() ? 4 : 13;
        String[] lines = wide <= canvas.width() ? new String[]{Title.LEGAL} : Title.LEGAL.split("(?<=\\.) ");
        for (int i = 0; i < lines.length; i++) {
            small(canvas, lines[i], size, (low + 9 * (lines.length - 1 - i)) * scale, alpha * 0.8f);
        }
        small(canvas, version + "  \u00B7  Singularity " + own, size, (low + 9 * lines.length) * scale, alpha);
        canvas.close();
    }

    /** Whether this was the copyright line on our title screen, which is then drawn. */
    public static boolean smallPrint(GuiGraphicsExtractor graphics, PlainTextButton button) {
        if (!ours() || !(Minecraft.getInstance().gui.screen() instanceof TitleScreen)) {
            return false;
        }
        McCanvas canvas = new McCanvas(graphics);
        float scale = canvas.guiScale();
        int size = Math.round(8 * scale);
        String text = button.getMessage().getString();
        float width = canvas.textWidth(text, Face.BODY, size);
        float x = Math.round(canvas.width() - 4 * scale - width);
        boolean lit = (button.isHovered() || button.isFocused());
        canvas.text(text, Face.BODY, size, x, canvas.height() - 4 * scale, lit ? Colours.WHITE : Colours.DIM, true);
        if (lit) {
            canvas.fill((int) x, Math.round(canvas.height() - 2.5f * scale), Math.round(width), Math.max(1, Math.round(scale / 2)), Colours.WHITE);
        }
        canvas.close();
        return true;
    }

    private static void small(Canvas canvas, String text, int size, float up, float alpha) {
        canvas.text(text, Face.BODY, size, 4 * canvas.guiScale(), canvas.height() - up, Colours.fade(Colours.DIM, alpha), true);
    }

    /** A square button with our sign on it. */
    private static final class SmallButton extends Button {
        SmallButton(int x, int y, Screen screen) {
            super(x, y, 20, 20, NAME, button -> open(screen), DEFAULT_NARRATION);
            setTooltip(Tooltip.create(NAME));
        }

        @Override
        protected void extractContents(GuiGraphicsExtractor graphics) {
            extractDefaultSprite(graphics);
            McCanvas canvas = new McCanvas(graphics);
            float scale = canvas.guiScale();
            Title.sign(canvas, (getX() + 10) * scale, (getY() + 10) * scale, 4.5f * scale, Colours.fade(Colours.WHITE, alpha));
            canvas.close();
        }
    }
}
