package io.github.crystix22.singularity.fabric;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.crystix22.singularity.core.ui.Input;
import io.github.crystix22.singularity.core.ui.View;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;

/** Passes the mouse and keyboard on to the core's menu. */
public final class MenuScreen extends Screen {
    private final View view = new View(Singularity.CLIENT);

    public MenuScreen() {
        super(Component.literal("Singularity"));
    }

    @Override
    public void extractBackground(GuiGraphicsExtractor graphics) {
        // The menu draws its own
    }

    @Override
    public void extractRenderState(GuiGraphicsExtractor graphics) {
        Minecraft minecraft = Minecraft.getInstance();
        float scale = minecraft.getWindow().getGuiScale();
        view.input.x = (float) minecraft.mouseHandler.getScaledXPos(minecraft.getWindow()) * scale;
        view.input.y = (float) minecraft.mouseHandler.getScaledYPos(minecraft.getWindow()) * scale;
        McCanvas canvas = new McCanvas(graphics);
        view.frame(canvas, minecraft.player == null ? null : Singularity.GAME);
        canvas.close();
        if (view.closed()) {
            minecraft.execute(this::onClose);
        }
    }

    @Override
    public boolean mouseClicked(MouseButtonEvent event, boolean twice) {
        Input input = view.input;
        if (event.isLeftMouse()) {
            input.pressed = true;
            input.down = true;
        } else if (event.isRightMouse()) {
            input.rightPressed = true;
        }
        return true;
    }

    @Override
    public boolean mouseReleased(MouseButtonEvent event) {
        if (event.isLeftMouse()) {
            view.input.down = false;
        }
        return true;
    }

    @Override
    public boolean mouseScrolled(double x, double y, double across, double amount) {
        view.input.scroll += (float) amount;
        return true;
    }

    @Override
    public boolean keyPressed(KeyEvent event) {
        view.input.keys.add(InputConstants.getKey(event).getName());
        return true;
    }

    @Override
    public boolean charTyped(CharacterEvent event) {
        if (event.isAllowedChatCharacter()) {
            view.input.typed += event.codepointAsString();
        }
        return true;
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }

    @Override
    public void removed() {
        Singularity.save();
    }
}
