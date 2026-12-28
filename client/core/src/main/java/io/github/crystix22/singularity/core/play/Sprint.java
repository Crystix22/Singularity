package io.github.crystix22.singularity.core.play;

import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Pen;
import io.github.crystix22.singularity.core.hud.HudModule;
import io.github.crystix22.singularity.core.hud.Place;
import io.github.crystix22.singularity.core.setting.Switch;

/** Press sprint or sneak once instead of holding it. */
public final class Sprint extends HudModule {
    private final Switch sprint = new Switch("sprint", "Toggle sprint", true);
    private final Switch sneak = new Switch("sneak", "Toggle sneak", false);
    private final Switch words = new Switch("words", "Show it on the screen", true);

    private boolean sprinting;
    private boolean sneaking;
    /** Whether the key is still held, because Minecraft repeats a press while it is. */
    private boolean sprintHeld;
    private boolean sneakHeld;

    public Sprint(Place place) {
        super("sprint", "Toggle sprint", "Press sprint or sneak once instead of holding it", true, place);
        add(sprint, sneak, words);
    }

    /** The sprint key went down or up. */
    public void sprintKey(boolean down) {
        sprinting ^= down && !sprintHeld;
        sprintHeld = down;
    }

    public void sneakKey(boolean down) {
        sneaking ^= down && !sneakHeld;
        sneakHeld = down;
    }

    /** Before the game reads its keys. A key let go in a menu is only noticed here. */
    public void check(Game game) {
        sprintHeld &= game.isDown(game.key(Game.Bind.SPRINT));
        sneakHeld &= game.isDown(game.key(Game.Bind.SNEAK));
        sprinting &= on && sprint.on;
        sneaking &= on && sneak.on;
    }

    public boolean sprinting() {
        return sprinting;
    }

    public boolean sneaking() {
        return sneaking;
    }

    @Override
    public void leave() {
        sprinting = false;
        sneaking = false;
    }

    private String shown(boolean example) {
        if (words.on && sneaking) {
            return "Sneaking";
        }
        return words.on && (sprinting || example) ? "Sprinting" : "";
    }

    @Override
    protected float[] measure(Pen pen, Game game, boolean example) {
        String shown = shown(example);
        return shown.isEmpty() ? new float[]{0, 0} : new float[]{width(pen, shown), ROW - 3};
    }

    @Override
    protected void paint(Pen pen, Game game, boolean example, float width, float height) {
        write(pen, shown(example), 0, height / 2, 0, colour.argb());
    }
}
