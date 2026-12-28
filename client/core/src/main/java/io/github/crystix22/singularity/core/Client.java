package io.github.crystix22.singularity.core;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import io.github.crystix22.singularity.core.hud.Clicks;
import io.github.crystix22.singularity.core.hud.Compass;
import io.github.crystix22.singularity.core.hud.Gear;
import io.github.crystix22.singularity.core.hud.Hits;
import io.github.crystix22.singularity.core.hud.HudModule;
import io.github.crystix22.singularity.core.hud.Hud;
import io.github.crystix22.singularity.core.hud.Keys;
import io.github.crystix22.singularity.core.hud.Place;
import io.github.crystix22.singularity.core.hud.Position;
import io.github.crystix22.singularity.core.hud.Potions;
import io.github.crystix22.singularity.core.hud.Speed;
import io.github.crystix22.singularity.core.hud.TextModule;
import io.github.crystix22.singularity.core.look.Space;
import io.github.crystix22.singularity.core.look.Title;
import io.github.crystix22.singularity.core.play.Boost;
import io.github.crystix22.singularity.core.play.Crosshair;
import io.github.crystix22.singularity.core.play.Outline;
import io.github.crystix22.singularity.core.play.Simple;
import io.github.crystix22.singularity.core.play.Sprint;
import io.github.crystix22.singularity.core.play.Zoom;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Hotkey;
import io.github.crystix22.singularity.core.setting.Setting;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Locale;

/** Every module, and the file their settings are saved in. */
public final class Client {
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();

    private final Hits hits = new Hits();
    private final Clicks clicks = new Clicks(new Place(0, 0, 4, 22));
    public final Potions potions = new Potions(new Place(1, 0, -4, 4));
    public final Sprint sprint = new Sprint(new Place(0, 1, 4, -4));
    public final Zoom zoom = new Zoom();
    public final Boost boost = new Boost();
    public final Crosshair crosshair = new Crosshair();
    public final Outline outline = new Outline();
    public final Module fullbright = new Simple("fullbright", "Fullbright",
        "See in the dark. Some servers don't allow it, so check their rules", Module.Kind.LOOK);
    public final Slider hour = new Slider("hour", "Hour", 0, 23, 1, ":00", 12);
    public final Module time = new Simple("time", "Time changer",
        "Choose the time of day you see. Nobody else notices", Module.Kind.LOOK, hour);
    public final Switch hideScores = new Switch("hide", "Hide it completely", false);
    public final Slider scoreSize = new Slider("size", "Size", 0.5f, 1.5f, 0.05f, "%", 0.8f);
    public final Module scoreboard = new Simple("scoreboard", "Scoreboard",
        "Shrink or hide the list at the side of the screen", Module.Kind.LOOK, scoreSize, hideScores);
    public final Space space = new Space();
    public final Title title = new Title();
    public final Module theme = new Simple("theme", "Menu style",
        "Dark glass buttons, sliders and text in all of Minecraft's menus", Module.Kind.MENUS, true);
    public final Module video = new Simple("video", "Video settings",
        "Every graphics setting in one menu, Sodium's too", Module.Kind.MENUS, true);

    private final List<Module> modules;
    private final List<HudModule> hud = new ArrayList<>();

    public final Hotkey menuKey = new Hotkey("menu", "Open this menu", "key.keyboard.right.shift");
    public final Choice font = new Choice("font", "Text on the screen", "Singularity", "Minecraft");
    private final List<Setting> settings = Arrays.asList(menuKey, font);

    private Path file;
    private long joined = System.nanoTime();
    /** Whether the menu's key is still held, because Minecraft repeats a press while it is. */
    private boolean menuHeld;

    public Client() {
        DateTimeFormatter clock = DateTimeFormatter.ofPattern("HH:mm", Locale.ROOT);
        modules = Collections.unmodifiableList(Arrays.asList(
            text("fps", "FPS", "Your frames per second", true, new Place(0, 0, 4, 4), "FPS", "144",
                game -> Integer.toString(game.fps())),
            new Position(new Place(0, 0, 4, 94)),
            new Keys(new Place(0, 0.5f, 4, 20)),
            clicks,
            new Gear(new Place(1, 1, -4, -4)),
            potions,
            text("ping", "Ping", "The delay between you and the server", false, new Place(0, 0, 4, 40), "ms", "24",
                game -> game.ping() < 0 ? null : Integer.toString(game.ping())),
            new Compass(new Place(0.5f, 0, 0, 4)),
            sprint,
            zoom,
            boost,
            crosshair,
            outline,
            fullbright,
            time,
            scoreboard,
            space,
            title,
            theme,
            video,
            new Speed(new Place(0, 0, 4, 58)),
            text("combo", "Combo", "Hits in a row without being hit back", false, new Place(0, 0, 96, 4), "combo", "3",
                game -> hits.combo()),
            text("reach", "Reach", "How far away your last hit was", false, new Place(0, 0, 96, 22), "blocks", "2.84",
                game -> hits.reach()),
            text("clock", "Clock", "The time in the real world", false, new Place(0, 0, 96, 40), "", "18:30",
                game -> LocalTime.now().format(clock)),
            text("playtime", "Play time", "How long you have been in this world", false, new Place(0, 0, 96, 58), "played", "1:24:03",
                game -> played()),
            text("day", "Day", "How many days old the world is", false, new Place(0, 0, 96, 76), "", "Day 12",
                game -> "Day " + (game.worldTime() / 24000 + 1)),
            text("server", "Server", "The address of the server you are on", false, new Place(0.5f, 0, 0, 30), "", "play.example.net",
                Game::server),
            text("memory", "Memory", "How much memory Minecraft uses", false, new Place(0, 0, 4, 76), "memory", "42%",
                game -> memory())
        ));
        for (Module module : modules) {
            if (module instanceof HudModule) {
                hud.add((HudModule) module);
            }
        }
    }

    private static TextModule text(String id, String name, String about, boolean on, Place place, String unit, String sample,
                                   java.util.function.Function<Game, String> value) {
        return new TextModule(id, name, about, on, place, unit, sample, value);
    }

    private String played() {
        long seconds = (System.nanoTime() - joined) / 1_000_000_000L;
        return String.format(Locale.ROOT, "%d:%02d:%02d", seconds / 3600, seconds / 60 % 60, seconds % 60);
    }

    private static String memory() {
        Runtime runtime = Runtime.getRuntime();
        return (runtime.totalMemory() - runtime.freeMemory()) * 100 / runtime.maxMemory() + "%";
    }

    public List<Module> modules() {
        return modules;
    }

    public List<HudModule> hud() {
        return Collections.unmodifiableList(hud);
    }

    public List<Setting> settings() {
        return settings;
    }

    // What the game tells us

    public void join() {
        joined = System.nanoTime();
    }

    public void leave() {
        hits.leave();
        modules.forEach(Module::leave);
    }

    public void tick(Game game) {
        modules.forEach(module -> module.tick(game));
    }

    public void click(boolean right) {
        clicks.click(right, System.nanoTime());
    }

    public void hit(double distance) {
        hits.hit(distance);
    }

    public void hurt() {
        hits.hurt();
    }

    /** Once a frame. `free` is whether the keys belong to the game and not to a menu. */
    public void frame(Game game, boolean free) {
        zoom.frame(game, free);
        boost.frame(zoom.power());
        menuHeld &= game.isDown(menuKey.key);
    }

    /** A key went down or up in the game. Whether that opens the menu. */
    public boolean opensMenu(String key, boolean down) {
        if (!key.equals(menuKey.key)) {
            return false;
        }
        boolean opens = down && !menuHeld;
        menuHeld = down;
        return opens;
    }

    public void drawHud(Canvas canvas, Game game) {
        Hud.font(hud, font.now == 1 ? Face.GAME : Face.BODY);
        for (HudModule module : hud) {
            if (module.on) {
                module.draw(canvas, game, false);
            }
        }
    }

    // Saving

    /** Reads the settings. Whatever is missing or damaged keeps its usual value. */
    public void load(Path from) throws IOException {
        file = from;
        if (!Files.exists(from)) {
            return;
        }
        JsonObject saved;
        try {
            saved = GSON.fromJson(new String(Files.readAllBytes(from), StandardCharsets.UTF_8), JsonObject.class);
        } catch (com.google.gson.JsonParseException e) {
            saved = null;
        }
        if (saved == null) {
            Files.move(from, from.resolveSibling(from.getFileName() + ".damaged"), StandardCopyOption.REPLACE_EXISTING);
            return;
        }
        load(settings, saved);
        JsonObject all = object(saved, "modules");
        for (Module module : modules) {
            JsonObject mine = object(all, module.id);
            attempt(() -> module.on = mine.get("on").getAsBoolean());
            load(module.settings(), mine);
            if (module instanceof HudModule) {
                Place place = ((HudModule) module).place;
                attempt(() -> {
                    com.google.gson.JsonArray at = mine.getAsJsonArray("place");
                    Place read = new Place(at.get(0).getAsFloat(), at.get(1).getAsFloat(), at.get(2).getAsFloat(), at.get(3).getAsFloat());
                    if (!Float.isNaN(read.sideX + read.sideY + read.x + read.y)) {
                        place.copy(read);
                    }
                });
            }
        }
    }

    private static JsonObject object(JsonObject in, String name) {
        JsonElement found = in.get(name);
        return found != null && found.isJsonObject() ? found.getAsJsonObject() : new JsonObject();
    }

    private static void load(List<Setting> settings, JsonObject saved) {
        for (Setting setting : settings) {
            attempt(() -> setting.load(saved.get(setting.id)));
        }
    }

    /** One bad value must not lose the others. */
    private static void attempt(Runnable load) {
        try {
            load.run();
        } catch (RuntimeException e) {
            // Missing or damaged, so it keeps what it had
        }
    }

    public void save() throws IOException {
        if (file == null) {
            return;
        }
        JsonObject saved = new JsonObject();
        settings.forEach(setting -> saved.add(setting.id, setting.save()));
        JsonObject all = new JsonObject();
        for (Module module : modules) {
            JsonObject mine = new JsonObject();
            mine.addProperty("on", module.on);
            module.settings().forEach(setting -> mine.add(setting.id, setting.save()));
            if (module instanceof HudModule) {
                Place place = ((HudModule) module).place;
                mine.add("place", GSON.toJsonTree(new float[]{place.sideX, place.sideY, place.x, place.y}));
            }
            all.add(module.id, mine);
        }
        saved.add("modules", all);
        Files.createDirectories(file.toAbsolutePath().getParent());
        Path part = file.resolveSibling(file.getFileName() + ".part");
        Files.write(part, GSON.toJson(saved).getBytes(StandardCharsets.UTF_8));
        Files.move(part, file, StandardCopyOption.REPLACE_EXISTING);
    }
}
