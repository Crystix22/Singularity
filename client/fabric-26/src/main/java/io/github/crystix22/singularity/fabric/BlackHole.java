package io.github.crystix22.singularity.fabric;

import com.mojang.blaze3d.buffers.Std140Builder;
import com.mojang.blaze3d.pipeline.RenderPipeline;
import com.mojang.blaze3d.pipeline.TextureTarget;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.systems.TimerQuery;
import com.mojang.renderpearl.api.GpuFormat;
import com.mojang.renderpearl.api.buffers.GpuBuffer;
import com.mojang.renderpearl.api.buffers.GpuBufferSlice;
import com.mojang.renderpearl.api.commands.RenderPass;
import com.mojang.renderpearl.api.pipeline.BindGroupLayout;
import com.mojang.renderpearl.api.pipeline.BlendFunction;
import com.mojang.renderpearl.api.pipeline.ColorTargetState;
import com.mojang.renderpearl.api.pipeline.PrimitiveTopology;
import com.mojang.renderpearl.api.pipeline.RenderPassLayout;
import com.mojang.renderpearl.api.pipeline.UniformType;
import com.mojang.renderpearl.api.textures.FilterMode;
import com.mojang.renderpearl.api.textures.GpuTextureView;
import io.github.crystix22.singularity.core.look.Space;
import io.github.crystix22.singularity.fabric.mixin.LevelLoadingScreenAccess;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.LevelLoadingScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.renderer.MappableRingBuffer;
import net.minecraft.client.renderer.RenderPassLayouts;
import net.minecraft.resources.Identifier;

import java.util.Arrays;

/** Draws the launcher's black hole where Minecraft's panorama would be. The same steps as crates/scene/src/renderer.rs. */
public final class BlackHole {
    private static final RenderPassLayout LIGHT = RenderPassLayout.simple("Singularity light", GpuFormat.RGBA16_FLOAT);
    private static final ColorTargetState ADD = new ColorTargetState(BlendFunction.ADDITIVE);
    private static final Identifier TRIANGLE = Identifier.withDefaultNamespace("core/screentriangle");
    private static final RenderPipeline SCENE = pipeline("scene", TRIANGLE, ColorTargetState.DEFAULT, true);
    private static final RenderPipeline DUST = pipeline("dust", Singularity.id("hole/dust"), ADD, true);
    private static final RenderPipeline BRIGHT = pipeline("bright", TRIANGLE, ColorTargetState.DEFAULT, true, "InSampler");
    private static final RenderPipeline DOWN = pipeline("down", TRIANGLE, ColorTargetState.DEFAULT, false, "InSampler");
    private static final RenderPipeline UP = pipeline("up", TRIANGLE, ADD, false, "InSampler");
    private static final RenderPipeline RAYS = pipeline("rays", TRIANGLE, ColorTargetState.DEFAULT, true, "InSampler");
    private static final RenderPipeline FILM = pipeline("film", TRIANGLE, ColorTargetState.DEFAULT, true,
        "SceneSampler", "BloomSampler", "WideSampler", "RaysSampler");
    private static final int SPECKS = 620;
    private static final int BLURS = 6;

    /** Null while there is nothing to draw, so that a world gets all the memory. */
    private static BlackHole now;
    private static boolean broken;
    private static long drawn;

    private final MappableRingBuffer values = new MappableRingBuffer(() -> "Singularity black hole",
        GpuBuffer.USAGE_UNIFORM | GpuBuffer.USAGE_MAP_WRITE, Space.VALUES * Float.BYTES);
    private final TimerQuery timer = new TimerQuery();
    private int timed;
    private TextureTarget scene;
    private final TextureTarget[] blur = new TextureTarget[BLURS];
    private TextureTarget rays;
    /** What is in the pictures above. */
    private float[] shown;

    private static RenderPipeline pipeline(String name, Identifier vertex, ColorTargetState target, boolean hole, String... samplers) {
        BindGroupLayout.Builder inputs = BindGroupLayout.builder();
        if (hole) {
            inputs.withUniform("Hole", UniformType.UNIFORM_BUFFER);
        }
        for (String sampler : samplers) {
            inputs.withUniform(sampler, UniformType.COMBINED_IMAGE_SAMPLER);
        }
        return RenderPipeline.builder()
            .withLocation(Singularity.id("pipeline/hole_" + name))
            .withVertexShader(vertex)
            .withFragmentShader(Singularity.id("hole/" + name))
            .withBindGroupLayout(inputs.build())
            .withPrimitiveTopology(PrimitiveTopology.TRIANGLES)
            .withColorTargetState(target)
            .withCull(false)
            .build();
    }

    /** Whether the black hole takes the place of the panorama. */
    public static boolean on() {
        return Singularity.CLIENT.space.on && !broken;
    }

    /** Draws it over the whole window. When something is wrong, Minecraft's panorama has to do it. */
    public static boolean draw() {
        if (!on()) {
            return false;
        }
        try {
            if (!ready()) {
                throw new IllegalStateException("A shader did not load");
            }
            if (now == null) {
                now = new BlackHole();
            }
            now.paint();
            drawn = System.nanoTime();
            return true;
        } catch (RuntimeException e) {
            Singularity.LOG.error("Could not draw the black hole, so Minecraft's own background is used", e);
            broken = true;
            close();
            return false;
        }
    }

    private static boolean ready() {
        for (RenderPipeline each : new RenderPipeline[]{SCENE, DUST, BRIGHT, DOWN, UP, RAYS}) {
            if (RenderSystem.getCompiledPipelineNullable(each, LIGHT.subpasses().getFirst()) == null) {
                return false;
            }
        }
        return RenderSystem.getCompiledPipelineNullable(FILM, RenderPassLayouts.COLOR_ONLY.subpasses().getFirst()) != null;
    }

    /** Lets go of the memory a while after the last menu. */
    static void tick() {
        if (now != null && System.nanoTime() - drawn > 10_000_000_000L) {
            close();
        }
    }

    static void close() {
        if (now != null) {
            now.values.close();
            now.timer.close();
            now.forget();
            now = null;
        }
    }

    private void forget() {
        if (scene != null) {
            scene.destroyBuffers();
            rays.destroyBuffers();
            for (TextureTarget each : blur) {
                each.destroyBuffers();
            }
            scene = null;
        }
        shown = null;
    }

    private static TextureTarget target(String name, int width, int height) {
        return new TextureTarget("Singularity " + name, Math.max(1, width), Math.max(1, height), GpuFormat.RGBA16_FLOAT, null);
    }

    private void size(int width, int height) {
        if (scene != null && scene.width == width && scene.height == height) {
            return;
        }
        forget();
        scene = target("scene", width, height);
        for (int i = 0; i < BLURS; i++) {
            blur[i] = target("blur " + i, width >> i + 1, height >> i + 1);
        }
        rays = target("rays", width / 4, height / 4);
    }

    private static Space.Where where(Screen screen) {
        if (screen instanceof TitleScreen) {
            return Singularity.CLIENT.title.on ? Space.Where.TITLE : Space.Where.MENU;
        }
        return screen instanceof LevelLoadingScreen ? Space.Where.LOADING : Space.Where.MENU;
    }

    private void paint() {
        Minecraft minecraft = Minecraft.getInstance();
        Space space = Singularity.CLIENT.space;
        var window = minecraft.gameRenderer.gameRenderState().windowRenderState;
        int width = Math.max(1, window.width);
        int height = Math.max(1, window.height);
        Screen screen = minecraft.gui.screen();
        space.frame(System.nanoTime(), where(screen),
            half(minecraft.mouseHandler.getScaledXPos(minecraft.getWindow()) / minecraft.getWindow().getGuiScaledWidth()),
            half(minecraft.mouseHandler.getScaledYPos(minecraft.getWindow()) / minecraft.getWindow().getGuiScaledHeight()),
            screen instanceof LevelLoadingScreen ? ((LevelLoadingScreenAccess) screen).singularity$progress() : 0);
        size(Math.max(64, Math.round(width * space.scale())), Math.max(64, Math.round(height * space.scale())));

        boolean timing = timer.getStatus() == TimerQuery.Status.NOT_RECORDING;
        if (timing) {
            // The first few are averages with nothing in them
            if (++timed > 4) {
                space.took(timer.get() / 1e6);
            }
            timer.beginProfile();
        }
        float[] all = space.values(scene.width, scene.height, width, height);
        try (var mapped = values.currentBuffer().map(false, true)) {
            Std140Builder into = Std140Builder.intoBuffer(mapped.data());
            for (float each : all) {
                into.putFloat(each);
            }
        }
        if (!Arrays.equals(all, shown)) {
            light();
            shown = all;
        }
        try (RenderPass pass = pass("film", RenderPassLayouts.COLOR_ONLY, minecraft.gameRenderer.mainRenderTarget().getColorTextureView())) {
            full(pass, FILM, true, "SceneSampler", scene, "BloomSampler", blur[0], "WideSampler", blur[3], "RaysSampler", rays);
        }
        values.rotate();
        if (timing) {
            timer.endProfile();
        }
    }

    private static float half(double part) {
        return (float) Math.clamp(part, 0, 1) - 0.5f;
    }

    /** Everything but the final picture. */
    private void light() {
        try (RenderPass pass = pass("scene", LIGHT, scene.getColorTextureView())) {
            full(pass, SCENE, true);
            use(pass, DUST, true);
            pass.draw(SPECKS * 6, 1, 0, 0);
        }
        try (RenderPass pass = pass("bright", LIGHT, blur[0].getColorTextureView())) {
            full(pass, BRIGHT, true, "InSampler", scene);
        }
        for (int i = 1; i < BLURS; i++) {
            try (RenderPass pass = pass("down", LIGHT, blur[i].getColorTextureView())) {
                full(pass, DOWN, false, "InSampler", blur[i - 1]);
            }
        }
        for (int i = BLURS - 1; i > 0; i--) {
            try (RenderPass pass = pass("up", LIGHT, blur[i - 1].getColorTextureView())) {
                full(pass, UP, false, "InSampler", blur[i]);
            }
        }
        try (RenderPass pass = pass("rays", LIGHT, rays.getColorTextureView())) {
            full(pass, RAYS, true, "InSampler", blur[1]);
        }
    }

    private static RenderPass pass(String name, RenderPassLayout layout, GpuTextureView into) {
        return RenderSystem.getDevice().createCommandEncoder().createRenderPass(() -> "Singularity " + name, layout, into);
    }

    private void use(RenderPass pass, RenderPipeline pipeline, boolean hole, Object... samplers) {
        pass.setPipeline(RenderSystem.getCompiledPipeline(pipeline, pass.activeSubpass()));
        if (hole) {
            pass.setUniform("Hole", values.currentBuffer());
        }
        for (int i = 0; i < samplers.length; i += 2) {
            pass.setUniform((String) samplers[i], ((TextureTarget) samplers[i + 1]).getColorTextureView(),
                RenderSystem.getSamplerCache().getClampToEdge(FilterMode.LINEAR));
        }
    }

    private void full(RenderPass pass, RenderPipeline pipeline, boolean hole, Object... samplers) {
        use(pass, pipeline, hole, samplers);
        pass.draw(3, 1, 0, 0);
    }
}
