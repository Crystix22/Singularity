package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.core.Game;

/** Everything that opens over the game: the menu and the HUD editor. */
public final class View {
    public final Input input = new Input();
    private final Menu menu;
    private final Editor editor;
    private boolean editing;
    private boolean closed;
    private long last = System.nanoTime();

    public View(Client client) {
        menu = new Menu(client);
        editor = new Editor(client);
    }

    /** Draws one frame. `game` is null when there is no world. */
    public void frame(Canvas canvas, Game game) {
        long now = System.nanoTime();
        float time = Math.min(0.1f, (now - last) / 1e9f);
        last = now;
        Ui ui = new Ui(canvas, input, time);
        if (editing) {
            editing = editor.frame(ui, game);
        } else {
            Menu.Next next = menu.frame(ui, game);
            editing = next == Menu.Next.EDIT;
            closed = next == Menu.Next.CLOSE;
        }
        input.clear();
    }

    /** Whether it wants to go away. */
    public boolean closed() {
        return closed;
    }
}
