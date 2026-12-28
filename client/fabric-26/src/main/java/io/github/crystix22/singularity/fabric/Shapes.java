package io.github.crystix22.singularity.fabric;

import com.mojang.blaze3d.vertex.VertexConsumer;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.client.gui.navigation.ScreenRectangle;
import net.minecraft.client.gui.render.TextureSetup;
import net.minecraft.client.renderer.state.gui.GuiElementRenderState;
import org.joml.Matrix3x2fc;
import org.jspecify.annotations.Nullable;

/** Many rectangles in one go. Each takes five numbers: left, top, right, bottom and colour. */
record Shapes(int[] all, Matrix3x2fc pose, @Nullable ScreenRectangle scissorArea, @Nullable ScreenRectangle bounds)
    implements GuiElementRenderState {

    static Shapes of(int[] all, Matrix3x2fc pose, @Nullable ScreenRectangle clip) {
        int left = all[0];
        int top = all[1];
        int right = all[2];
        int bottom = all[3];
        for (int i = 5; i < all.length; i += 5) {
            left = Math.min(left, all[i]);
            top = Math.min(top, all[i + 1]);
            right = Math.max(right, all[i + 2]);
            bottom = Math.max(bottom, all[i + 3]);
        }
        ScreenRectangle bounds = new ScreenRectangle(left, top, right - left, bottom - top).transformMaxBounds(pose);
        return new Shapes(all, pose, clip, clip == null ? bounds : clip.intersection(bounds));
    }

    @Override
    public void buildVertices(VertexConsumer to) {
        for (int i = 0; i < all.length; i += 5) {
            int colour = all[i + 4];
            to.addVertexWith2DPose(pose, all[i], all[i + 1]).setColor(colour);
            to.addVertexWith2DPose(pose, all[i], all[i + 3]).setColor(colour);
            to.addVertexWith2DPose(pose, all[i + 2], all[i + 3]).setColor(colour);
            to.addVertexWith2DPose(pose, all[i + 2], all[i + 1]).setColor(colour);
        }
    }

    @Override
    public GuiPipeline pipeline() {
        return GuiPipeline.DEFAULT;
    }

    @Override
    public TextureSetup textureSetup() {
        return TextureSetup.noTexture();
    }
}
