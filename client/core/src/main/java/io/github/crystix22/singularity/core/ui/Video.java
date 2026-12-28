package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Colours;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.video.Graphics;
import io.github.crystix22.singularity.core.video.Knob;
import io.github.crystix22.singularity.core.video.Page;

import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** Every graphics setting in one place. The right side stays clear enough to see what a change does to the world. */
final class Video {
    private static final float EDGE = 44;
    private static final float TOP = 104;
    private static final float ROW = 46;
    private static final float HEADING = 38;
    private static final float INFO = 360;
    /** How long to wait after a change, because some of them load the whole world again. */
    private static final float WAIT = 0.3f;
    private static final int ORANGE = 0xFFFF9A4D;

    private final Graphics graphics;
    private final Map<Knob, Float> slides = new IdentityHashMap<>();
    private float shown;
    private int page;
    private String search = "";
    private float scroll;
    private float scrollGoal;
    private float farthest;
    private Knob dragging;
    /** The one the mouse or the arrow keys were on last. It's explained on the right. */
    private Knob here;
    private float wait;

    Video(Graphics graphics) {
        this.graphics = graphics;
    }

    /** Returns false when it wants to go away. */
    boolean frame(Ui ui, Game game) {
        shown = ui.glide(shown, 1);
        if (!ui.input.down) {
            dragging = null;
        }
        if (ui.input.took("key.keyboard.escape")) {
            if (search.isEmpty()) {
                return false;
            }
            show(page);
        }
        List<Page> pages = graphics.pages();
        page = Math.min(page, pages.size() - 1);
        type(ui);

        float side = Math.min(210, ui.width * 0.2f);
        float x = EDGE + side + 36;
        boolean roomy = ui.width - EDGE - x >= 500 + 36 + INFO;
        float wide = Math.min(640, ui.width - EDGE - x - (roomy ? 36 + INFO : 0));
        shade(ui, x + wide);

        ui.title("Video settings", 26, EDGE, 50, 0);
        boolean stay = !ui.solid("Done", ui.width - EDGE, 31);
        if (game != null) {
            ui.text(game.fps() + " FPS", 17, ui.width - EDGE - 100, 50, 1, Colours.WHITE);
        }
        sidebar(ui, pages, side);

        List<Page.Group> groups = found(pages);
        float bottom = ui.height - (roomy ? 60 : 104);
        arrows(ui, groups, bottom);
        scrollGoal = Math.max(0, Math.min(farthest, scrollGoal - ui.input.scroll * 60));
        scroll = Math.min(ui.glide(scroll, scrollGoal), farthest);
        rows(ui, groups, x, wide, bottom);
        if (here != null) {
            if (roomy) {
                card(ui, here, x + wide + 36);
            } else {
                footer(ui, here, x, wide, bottom);
            }
        }
        String warning = graphics.warning();
        if (warning != null) {
            ui.text(warning, 15, x, ui.height - 30, 0, ORANGE);
        }

        if (wait > 0 && dragging == null) {
            wait -= ui.time;
            if (wait <= 0) {
                graphics.apply();
            }
        }
        return stay;
    }

    private void show(int number) {
        page = number;
        search = "";
        scroll = 0;
        scrollGoal = 0;
        here = null;
    }

    private void type(Ui ui) {
        for (char letter : ui.input.typed.toCharArray()) {
            // A space at the start would look like nothing is being searched for
            if (search.length() < 24 && !(search.isEmpty() && letter == ' ')) {
                search += letter;
                scrollGoal = 0;
            }
        }
        while (ui.input.took("key.keyboard.backspace")) {
            search = search.isEmpty() ? search : search.substring(0, search.length() - 1);
        }
    }

    /** Dark behind the words, and clearer to the right of them. */
    private void shade(Ui ui, float words) {
        ui.pen.rect(0, 0, words, ui.height, Colours.fade(0xE0040407, shown));
        // Narrow enough that nobody sees the steps
        int steps = 180;
        float each = (ui.width - words) / steps;
        for (int i = 0; i < steps; i++) {
            float t = (i + 0.5f) / steps;
            int dark = Colours.mix(0xE0040407, 0x50040407, t * t * (3 - 2 * t));
            ui.pen.rect(words + i * each, 0, each, ui.height, Colours.fade(dark, shown));
        }
    }

    private void sidebar(Ui ui, List<Page> pages, float side) {
        boolean blink = System.currentTimeMillis() / 500 % 2 == 0;
        String typed = search.isEmpty() ? "Type to search" : search + (blink ? "|" : "");
        ui.text(typed, 15, EDGE, TOP + 14, 0, search.isEmpty() ? Colours.DIM : Colours.WHITE);
        ui.pen.rect(EDGE, TOP + 33, side, 1, search.isEmpty() ? Colours.LINE : 0x90FFFFFF);

        float y = TOP + 48;
        String maker = null;
        for (int i = 0; i < pages.size(); i++) {
            Page each = pages.get(i);
            if (!each.maker.equals(maker)) {
                maker = each.maker;
                y += i == 0 ? 0 : 12;
                ui.text(maker, 13, EDGE, y + 12, 0, 0xFF7C808C);
                y += 28;
            }
            boolean now = i == page && search.isEmpty();
            boolean hot = ui.over(EDGE - 12, y, side + 12, 36);
            if (now || hot) {
                ui.pen.round(EDGE - 12, y, side + 12, 36, 8, now ? 0x20FFFFFF : 0x10FFFFFF);
            }
            ui.text(each.name, 16, EDGE, y + 18, 0, now || hot ? Colours.WHITE : Colours.DIM);
            if (hot && ui.input.pressed) {
                if (each.opens == null) {
                    show(i);
                } else {
                    each.opens.run();
                }
            }
            y += 38;
        }
        if (ui.link("Open " + graphics.original() + "'s own menu", EDGE, ui.height - 30)) {
            graphics.openOriginal();
        }
    }

    /** What to show: one page, or everything that fits the search. */
    private List<Page.Group> found(List<Page> pages) {
        if (search.isEmpty()) {
            return pages.get(page).groups;
        }
        String words = search.trim().toLowerCase(Locale.ROOT);
        List<Page.Group> found = new ArrayList<>();
        for (Page each : pages) {
            List<Knob> knobs = new ArrayList<>();
            for (Page.Group group : each.groups) {
                for (Knob knob : group.knobs) {
                    if ((group.name + " " + knob.name).toLowerCase(Locale.ROOT).contains(words)) {
                        knobs.add(knob);
                    }
                }
            }
            if (!knobs.isEmpty()) {
                found.add(new Page.Group(each.name, knobs));
            }
        }
        return found;
    }

    private static float height(Page.Group group, boolean first) {
        return (group.name.isEmpty() ? first ? 0 : 20 : first ? HEADING : HEADING + 14) + group.knobs.size() * ROW;
    }

    private void arrows(Ui ui, List<Page.Group> groups, float bottom) {
        int step = (ui.input.took("key.keyboard.down") ? 1 : 0) - (ui.input.took("key.keyboard.up") ? 1 : 0);
        int turn = (ui.input.took("key.keyboard.right") ? 1 : 0) - (ui.input.took("key.keyboard.left") ? 1 : 0);
        if (step != 0) {
            List<Knob> all = new ArrayList<>();
            List<Float> places = new ArrayList<>();
            float y = 0;
            for (Page.Group group : groups) {
                float start = y + height(group, y == 0) - group.knobs.size() * ROW;
                y += height(group, y == 0);
                for (int i = 0; i < group.knobs.size(); i++) {
                    all.add(group.knobs.get(i));
                    places.add(start + i * ROW);
                }
            }
            if (!all.isEmpty()) {
                int at = here == null ? step > 0 ? 0 : all.size() - 1 : all.indexOf(here) + step;
                at = Math.max(0, Math.min(all.size() - 1, at));
                here = all.get(at);
                float room = bottom - TOP;
                scrollGoal = Math.max(places.get(at) + 2 * ROW - room, Math.min(places.get(at) - ROW, scrollGoal));
            }
        }
        if (turn != 0 && here != null && here.usable() && here.look != Knob.Look.BUTTON) {
            pick(here, Math.max(0, Math.min(here.count() - 1, here.now() + turn)));
        }
        if (ui.input.took("key.keyboard.enter") && here != null && here.usable()) {
            pick(here, here.look == Knob.Look.BUTTON ? 0 : (here.now() + 1) % here.count());
        }
    }

    private void pick(Knob knob, int at) {
        if (at != knob.now() || knob.look == Knob.Look.BUTTON) {
            knob.pick(at);
            wait = WAIT;
        }
    }

    private void rows(Ui ui, List<Page.Group> groups, float x, float wide, float bottom) {
        if (groups.isEmpty()) {
            ui.text("Nothing is called that.", 16, x, TOP + 18, 0, Colours.DIM);
        }
        ui.clip(0, TOP, ui.width, bottom - TOP);
        // Which row the mouse is on comes first, or two would light up for a moment
        float y = TOP - scroll;
        boolean first = true;
        for (Page.Group group : groups) {
            y += height(group, first) - group.knobs.size() * ROW;
            for (Knob knob : group.knobs) {
                if (dragging == null && ui.over(x - 14, y, wide + 28, ROW)) {
                    here = knob;
                }
                y += ROW;
            }
            first = false;
        }
        y = TOP - scroll;
        first = true;
        for (Page.Group group : groups) {
            float start = y + height(group, first) - group.knobs.size() * ROW;
            if (!group.name.isEmpty()) {
                ui.text(group.name, 15, x, start - HEADING / 2, 0, Colours.DIM);
            }
            y = start;
            for (Knob knob : group.knobs) {
                if (y < bottom && y + ROW > TOP) {
                    row(ui, knob, x, y, wide);
                }
                y += ROW;
            }
            first = false;
        }
        ui.unclip();
        farthest = Math.max(0, y + scroll - bottom + 8);
    }

    private void row(Ui ui, Knob knob, float x, float y, float wide) {
        if (here == knob) {
            ui.pen.round(x - 14, y + 1, wide + 28, ROW - 2, 8, 0x14FFFFFF);
        }
        ui.pen.rect(x, y + ROW - 1, wide, 1, 0x12FFFFFF);
        float middle = y + ROW / 2;
        float right = x + wide;
        boolean usable = knob.usable();
        ui.text(knob.name, 16, x, middle, 0, Colours.fade(Colours.WHITE, usable ? 1 : 0.4f));
        int now = knob.now();
        if (!usable) {
            ui.text(knob.words(now), 15, right, middle, 1, Colours.fade(Colours.DIM, 0.5f));
            return;
        }
        switch (knob.look) {
            case SWITCH:
                float slide = ui.glide(slides.getOrDefault(knob, (float) now), now);
                slides.put(knob, slide);
                if (ui.toggle(right - 36, middle - 10, slide)) {
                    pick(knob, 1 - now);
                }
                break;
            case SLIDER:
                slider(ui, knob, now, right, middle, wide);
                break;
            case CHOICE:
                choice(ui, knob, now, right, middle, wide);
                break;
            default:
                String words = knob.words(0);
                float each = ui.textWidth(words, 14) + 36;
                if (ui.pill(words, right - each, middle - 16, each, false)) {
                    pick(knob, 0);
                }
        }
    }

    private void slider(Ui ui, Knob knob, int now, float right, float middle, float wide) {
        float length = Math.min(200, wide * 0.35f);
        float left = right - 104 - length;
        int last = Math.max(1, knob.count() - 1);
        if (ui.input.pressed && ui.onSlider(left, middle, length)) {
            dragging = knob;
        }
        if (dragging == knob) {
            float t = Math.max(0, Math.min(1, (ui.mouseX() - left) / length));
            pick(knob, Math.round(t * last));
            now = knob.now();
        }
        ui.slider(left, middle, length, (float) now / last, dragging == knob);
        ui.text(knob.words(now), 15, right, middle, 1, Colours.WHITE);
    }

    /** All values next to each other if there is room, otherwise one with an arrow on either side. */
    private void choice(Ui ui, Knob knob, int now, float right, float middle, float wide) {
        int count = knob.count();
        float all = -6;
        for (int i = 0; i < count && all < wide; i++) {
            all += ui.textWidth(knob.words(i), 14) + 28 + 6;
        }
        if (count <= 6 && all <= wide * 0.6f) {
            float x = right;
            for (int i = count - 1; i >= 0; i--) {
                String words = knob.words(i);
                float each = ui.textWidth(words, 14) + 28;
                x -= each;
                if (ui.pill(words, x, middle - 16, each, now == i)) {
                    pick(knob, i);
                }
                x -= 6;
            }
            return;
        }
        float box = Math.min(280, wide * 0.5f);
        float x = right - box;
        boolean hot = ui.over(x, middle - 16, box, 32);
        boolean back = ui.mouseX() < x + box / 3;
        ui.pen.outline(x, middle - 16, box, 32, 16, hot ? 0xE0FFFFFF : 0x48FFFFFF);
        ui.arrow(x + 17, middle, true, hot && back ? Colours.WHITE : Colours.DIM);
        ui.arrow(right - 17, middle, false, hot && !back ? Colours.WHITE : Colours.DIM);
        String words = knob.words(now);
        float size = Math.min(14, 14 * (box - 64) / Math.max(1, ui.textWidth(words, 14)));
        ui.text(words, size, x + box / 2, middle, 0.5f, Colours.WHITE);
        if (hot && ui.input.pressed) {
            pick(knob, (now + (back ? count - 1 : 1)) % count);
        }
    }

    private static List<String> about(Ui ui, Knob knob, float size, float wide, int most) {
        List<String> lines = new ArrayList<>();
        for (String part : knob.about().split("\n")) {
            if (!part.trim().isEmpty() && lines.size() < most) {
                lines.addAll(ui.wrap(part.trim(), size, wide, most - lines.size()));
            }
        }
        return lines;
    }

    /** What a setting does, on the right. */
    private void card(Ui ui, Knob knob, float x) {
        float wide = Math.min(INFO + 40, ui.width - EDGE - x);
        float inner = wide - 44;
        List<String> title = ui.wrap(knob.name, 19, inner, 2);
        List<String> about = about(ui, knob, 15, inner, 12);
        List<String> note = knob.note() == null ? new ArrayList<>() : ui.wrap(knob.note(), 15, inner, 3);
        int usual = knob.usual();
        boolean changed = usual >= 0 && usual != knob.now() && knob.usable();
        boolean effect = knob.effect() != null;
        float height = 22 + title.size() * 26 + about.size() * 21 + (about.isEmpty() ? 0 : 8) + (effect ? 34 : 0)
            + note.size() * 21 + (note.isEmpty() ? 0 : 10) + (changed ? 36 : 0) + 18;
        ui.pen.round(x, TOP, wide, height, 10, Colours.fade(0xD80B0C11, shown));
        ui.pen.outline(x, TOP, wide, height, 10, 0x24FFFFFF);
        x += 22;
        float y = TOP + 22;
        for (String line : title) {
            ui.text(line, 19, x, y + 13, 0, Colours.WHITE);
            y += 26;
        }
        y += about.isEmpty() ? 0 : 8;
        for (String line : about) {
            ui.text(line, 15, x, y + 10, 0, 0xFFC8CBD3);
            y += 21;
        }
        if (effect) {
            y += 13;
            effect(ui, knob.effect(), x, y + 10);
            y += 21;
        }
        y += note.isEmpty() ? 0 : 10;
        for (String line : note) {
            ui.text(line, 15, x, y + 10, 0, ORANGE);
            y += 21;
        }
        if (changed && ui.link("Back to " + knob.words(usual), x, y + 24)) {
            pick(knob, usual);
        }
    }

    private void effect(Ui ui, Knob.Effect effect, float x, float middle) {
        ui.text("Effect on FPS", 14, x, middle, 0, Colours.DIM);
        x += ui.textWidth("Effect on FPS", 14) + 14;
        if (effect != Knob.Effect.VARIES) {
            for (int i = 0; i <= Knob.Effect.BIG.ordinal(); i++) {
                ui.pen.round(x, middle - 4, 8, 8, 4, i <= effect.ordinal() ? ORANGE : 0x38FFFFFF);
                x += 14;
            }
        }
        ui.text(effect.words, 14, x, middle, 0, Colours.WHITE);
    }

    /** The same, in a window that has no room for the card. */
    private void footer(Ui ui, Knob knob, float x, float wide, float top) {
        String about = knob.about().replace('\n', ' ') + (knob.note() == null ? "" : " " + knob.note());
        float y = top + 14;
        for (String line : ui.wrap(about.trim(), 14, wide, 3)) {
            ui.text(line, 14, x, y, 0, Colours.DIM);
            y += 18;
        }
    }
}
