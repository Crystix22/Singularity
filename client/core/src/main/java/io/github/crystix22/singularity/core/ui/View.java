package io.github.crystix22.singularity.core.ui;

import io.github.crystix22.singularity.core.Canvas;
import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.video.Graphics;

/** Everything of ours that opens over the game. */
public abstract class View {
    public final Input input = new Input();
    private boolean closed;
    private long last = System.nanoTime();

    /** The list of mods, their settings and the HUD editor. */
    public static View mods(Client client) {
        Menu menu = new Menu(client);
        Editor editor = new Editor(client);
        return new View() {
            private boolean editing;

            @Override
            boolean draw(Ui ui, Game game) {
                if (editing) {
                    editing = editor.frame(ui, game);
                    return true;
                }
                Menu.Next next = menu.frame(ui, game);
                editing = next == Menu.Next.EDIT;
                return next != Menu.Next.CLOSE;
            }
        };
    }

    public static View video(Graphics graphics) {
        Video video = new Video(graphics);
        return new View() {
            @Override
            boolean draw(Ui ui, Game game) {
                return video.frame(ui, game);
            }
        };
    }

    /** Returns false when it wants to go away. */
    abstract boolean draw(Ui ui, Game game);

    /** Draws one frame. `game` is null when there is no world. */
    public void frame(Canvas canvas, Game game) {
        long now = System.nanoTime();
        float time = Math.min(0.1f, (now - last) / 1e9f);
        last = now;
        closed = !draw(new Ui(canvas, input, time), game);
        input.clear();
    }

    /** Whether it wants to go away. */
    public boolean closed() {
        return closed;
    }
}
