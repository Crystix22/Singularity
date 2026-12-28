package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.hud.HudModule;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Colour;
import io.github.crystix22.singularity.core.setting.Hotkey;
import io.github.crystix22.singularity.core.setting.Setting;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** The list of modules, and a page of settings for each. */
final class Menu {
    enum Next {
        STAY, CLOSE, EDIT
    }

    private static final float EDGE = 44;
    private static final float CARD = 104;
    private static final float GAP = 12;
    private static final float ROW = 48;

    private final Client client;
    private final Dust dust = new Dust();
    /** How far each switch has slid. */
    private final Map<Object, Float> slides = new IdentityHashMap<>();
    private float shown;
    private boolean settingsPage;
    /** The module whose settings are open, or null. */
    private Module open;
    private Module.Kind kind;
    private String search = "";
    private float scroll;
    private float scrollGoal;
    private float farthest;
    private Slider dragging;
    private Hotkey waiting;

    Menu(Client client) {
        this.client = client;
    }

    Next frame(Ui ui, Game game) {
        shown = ui.glide(shown, 1);
        dust.draw(ui, shown);
        if (!ui.input.down) {
            dragging = null;
        }
        if (waiting != null) {
            if (!ui.input.keys.isEmpty()) {
                String key = ui.input.keys.get(0);
                if (!key.equals("key.keyboard.escape")) {
                    waiting.key = key;
                }
                waiting = null;
                ui.input.keys.clear();
                ui.input.typed = "";
            } else if (ui.input.pressed) {
                waiting = null;
            }
        }
        if (ui.input.took("key.keyboard.escape")) {
            if (open == null) {
                return Next.CLOSE;
            }
            show(null, settingsPage);
        }
        if (open == null && !settingsPage && ui.input.took(client.menuKey.key)) {
            return Next.CLOSE;
        }

        boolean edit = top(ui);
        scrollGoal = Math.max(0, Math.min(farthest, scrollGoal - ui.input.scroll * 60));
        scroll = Math.min(ui.glide(scroll, scrollGoal), farthest);
        if (open != null) {
            details(ui, game);
        } else if (settingsPage) {
            settings(ui);
        } else {
            modules(ui);
        }
        return edit ? Next.EDIT : Next.STAY;
    }

    private void show(Module module, boolean settings) {
        open = module;
        settingsPage = settings;
        waiting = null;
        scroll = 0;
        scrollGoal = 0;
    }

    private boolean top(Ui ui) {
        ui.title("SINGULARITY", 20, EDGE, 46, 0);
        float x = EDGE + 250;
        String[] names = {"Mods", "Settings"};
        for (int i = 0; i < 2; i++) {
            boolean here = settingsPage == (i == 1);
            float wide = ui.textWidth(names[i], 17);
            boolean hot = ui.over(x - 8, 28, wide + 16, 36);
            ui.text(names[i], 17, x, 46, 0, here || hot ? Colours.WHITE : Colours.DIM);
            if (here) {
                ui.pen.rect(x, 64, wide, 1.5f, Colours.WHITE);
            }
            if (hot && ui.input.pressed) {
                show(null, i == 1);
            }
            x += wide + 32;
        }
        return ui.solid("Edit HUD", ui.width - EDGE, 27);
    }

    private float slide(Ui ui, Object of, boolean on) {
        float now = ui.glide(slides.getOrDefault(of, on ? 1f : 0f), on ? 1 : 0);
        slides.put(of, now);
        return now;
    }

    private boolean fits(Module module) {
        String words = search.trim().toLowerCase(Locale.ROOT);
        return (kind == null || module.kind == kind)
            && (module.name + " " + module.about).toLowerCase(Locale.ROOT).contains(words);
    }

    private void modules(Ui ui) {
        for (char letter : ui.input.typed.toCharArray()) {
            if (search.length() < 24) {
                search += letter;
                scrollGoal = 0;
            }
        }
        while (ui.input.took("key.keyboard.backspace")) {
            search = search.isEmpty() ? search : search.substring(0, search.length() - 1);
        }

        float y = 92;
        float x = EDGE;
        if (ui.pill("All", x, y, 64, kind == null)) {
            kind = null;
            scrollGoal = 0;
        }
        x += 72;
        for (Module.Kind each : Module.Kind.values()) {
            float wide = ui.textWidth(each.name, 14) + 36;
            if (ui.pill(each.name, x, y, wide, kind == each)) {
                kind = each;
                scrollGoal = 0;
            }
            x += wide + 8;
        }
        boolean blink = System.currentTimeMillis() / 500 % 2 == 0;
        String found = search.isEmpty() ? "Type to search" : search + (blink ? "|" : "");
        ui.text(found, 15, x + 16, y + 16, 0, search.isEmpty() ? Colours.DIM : Colours.WHITE);

        List<Module> fitting = new ArrayList<>();
        for (Module module : client.modules()) {
            if (fits(module)) {
                fitting.add(module);
            }
        }
        float top = 144;
        float room = ui.width - 2 * EDGE;
        int columns = Math.max(1, (int) ((room + GAP) / (290 + GAP)));
        float wide = (room + GAP) / columns - GAP;
        int rows = (fitting.size() + columns - 1) / columns;
        farthest = Math.max(0, rows * (CARD + GAP) + 24 - (ui.height - top));
        if (fitting.isEmpty()) {
            ui.text("Nothing is called that.", 16, EDGE, top + 24, 0, Colours.DIM);
        }
        ui.clip(0, top, ui.width, ui.height - top);
        for (int i = 0; i < fitting.size(); i++) {
            float cardY = top + i / columns * (CARD + GAP) - scroll;
            if (cardY < ui.height && cardY + CARD > top) {
                card(ui, fitting.get(i), EDGE + i % columns * (wide + GAP), cardY, wide);
            }
        }
        ui.unclip();
    }

    private void card(Ui ui, Module module, float x, float y, float wide) {
        boolean hot = ui.over(x, y, wide, CARD);
        float slide = slide(ui, module, module.on);
        ui.pen.round(x, y, wide, CARD, 10, hot ? 0xD8171922 : 0xD00B0C11);
        ui.pen.outline(x, y, wide, CARD, 10, Colours.mix(hot ? 0x40FFFFFF : 0x1CFFFFFF, 0x80FFFFFF, slide));
        ui.text(module.name, 17, x + 18, y + 27, 0, Colours.mix(0xFFC8CBD3, Colours.WHITE, slide));
        float line = y + 55;
        for (String words : ui.wrap(module.about, 14, wide - 36, 2)) {
            ui.text(words, 14, x + 18, line, 0, Colours.DIM);
            line += 19;
        }
        if (ui.toggle(x + wide - 54, y + 17, slide)) {
            module.on = !module.on;
        } else if (hot && ui.input.pressed) {
            show(module, false);
        }
    }

    private void details(Ui ui, Game game) {
        Module module = open;
        if (ui.link("Back to all mods", EDGE, 110)) {
            show(null, false);
            return;
        }
        float wide = Math.min(560, ui.width - 2 * EDGE);
        ui.title(module.name, 26, EDGE, 152, 0);
        if (ui.toggle(EDGE + wide - 36, 142, slide(ui, module, module.on))) {
            module.on = !module.on;
        }
        ui.text(module.about + ".", 15, EDGE, 184, 0, Colours.DIM);
        float top = 208;
        float bottom = ui.height - 64;
        ui.clip(0, top, ui.width, bottom - top);
        float y = rows(ui, module.settings(), top - scroll, wide);
        ui.unclip();
        farthest = Math.max(0, y + scroll - bottom);
        if (ui.link("Reset these settings", EDGE, ui.height - 34)) {
            module.settings().forEach(Setting::reset);
            if (module instanceof HudModule) {
                ((HudModule) module).resetPlace();
            }
        }
        if (module instanceof HudModule && ui.width > wide + 3 * EDGE + 160) {
            preview(ui, (HudModule) module, game, EDGE + wide + EDGE);
        }
    }

    private void preview(Ui ui, HudModule module, Game game, float x) {
        float scale = ui.pen.canvas.guiScale() * module.size.get();
        float[] box = module.box(ui.pen.canvas, game, true);
        if (box == null) {
            return;
        }
        float room = (ui.width - EDGE - x) * ui.pen.scale;
        scale *= Math.min(1, room / box[2]);
        float left = x * ui.pen.scale + (room - box[2] * Math.min(1, room / box[2])) / 2;
        module.drawAt(ui.pen.canvas, game, true, left, ui.height * ui.pen.scale * 0.34f - box[3] / 2, scale);
    }

    private void settings(Ui ui) {
        float wide = Math.min(560, ui.width - 2 * EDGE);
        ui.title("Settings", 26, EDGE, 116, 0);
        float y = rows(ui, client.settings(), 146, wide);
        farthest = 0;
        if (ui.pill("Put everything back where it was", EDGE, y + 24, ui.textWidth("Put everything back where it was", 14) + 36, false)) {
            client.hud().forEach(HudModule::resetPlace);
        }
    }

    private float rows(Ui ui, List<Setting> settings, float y, float wide) {
        for (Setting setting : settings) {
            row(ui, setting, y, wide);
            ui.pen.rect(EDGE, y + ROW - 1, wide, 1, Colours.LINE);
            y += ROW;
        }
        return y;
    }

    private void row(Ui ui, Setting setting, float y, float wide) {
        float right = EDGE + wide;
        float middle = y + ROW / 2;
        ui.text(setting.name, 16, EDGE, middle, 0, Colours.WHITE);
        if (setting instanceof Switch) {
            Switch it = (Switch) setting;
            if (ui.toggle(right - 36, middle - 10, slide(ui, it, it.on))) {
                it.on = !it.on;
            }
        } else if (setting instanceof Slider) {
            slider(ui, (Slider) setting, right, middle);
        } else if (setting instanceof Choice) {
            Choice it = (Choice) setting;
            float x = right;
            for (int i = it.options.size() - 1; i >= 0; i--) {
                float each = ui.textWidth(it.options.get(i), 14) + 28;
                x -= each;
                if (ui.pill(it.options.get(i), x, middle - 16, each, it.now == i)) {
                    it.now = i;
                }
                x -= 6;
            }
        } else if (setting instanceof Colour) {
            colour(ui, (Colour) setting, right, middle);
        } else if (setting instanceof Hotkey) {
            Hotkey it = (Hotkey) setting;
            String words = waiting == it ? "Press a key" : label(it.key);
            float each = Math.max(80, ui.textWidth(words, 14) + 32);
            if (ui.pill(words, right - each, middle - 16, each, waiting == it)) {
                waiting = it;
            }
        }
    }

    /** "key.keyboard.right.shift" becomes "Right shift". */
    static String label(String key) {
        String[] parts = key.split("\\.", 3);
        String words = parts[parts.length - 1].replace('.', ' ');
        if (key.startsWith("key.mouse.")) {
            words = "Mouse " + words;
        }
        return words.substring(0, 1).toUpperCase(Locale.ROOT) + words.substring(1);
    }

    private void slider(Ui ui, Slider it, float right, float middle) {
        float long_ = 200;
        float left = right - 56 - long_;
        if (ui.clicked(left - 10, middle - 14, long_ + 20, 28)) {
            dragging = it;
        }
        if (dragging == it) {
            float t = Math.max(0, Math.min(1, (ui.mouseX() - left) / long_));
            it.set(it.least + (it.most - it.least) * t);
        }
        float t = (it.get() - it.least) / (it.most - it.least);
        ui.pen.round(left, middle - 1.5f, long_, 3, 1.5f, 0x38FFFFFF);
        ui.pen.round(left, middle - 1.5f, long_ * t, 3, 1.5f, Colours.WHITE);
        boolean big = dragging == it || ui.over(left - 10, middle - 14, long_ + 20, 28);
        float r = big ? 8 : 6.5f;
        ui.pen.round(left + long_ * t - r, middle - r, 2 * r, 2 * r, r, Colours.WHITE);
        ui.text(it.words(), 15, right, middle, 1, Colours.WHITE);
    }

    private void colour(Ui ui, Colour it, float right, float middle) {
        int[] swatches = Colour.swatches();
        float x = right - swatches.length * 28 + 6;
        for (int swatch : swatches) {
            boolean here = it.picked == swatch;
            ui.pen.round(x, middle - 11, 22, 22, 11, Colour.shown(swatch));
            if (here || ui.over(x - 3, middle - 14, 28, 28)) {
                ui.pen.outline(x - 3, middle - 14, 28, 28, 14, here ? Colours.WHITE : 0x70FFFFFF);
            }
            if (ui.clicked(x - 3, middle - 14, 28, 28)) {
                it.picked = swatch;
            }
            x += 28;
        }
    }
}
