package io.github.crystix22.singularity.fabric.video;

import com.mojang.blaze3d.platform.Monitor;
import com.mojang.blaze3d.platform.VideoMode;
import com.mojang.blaze3d.platform.Window;
import io.github.crystix22.singularity.core.video.Hint;
import io.github.crystix22.singularity.core.video.Knob;
import io.github.crystix22.singularity.core.video.Own;
import io.github.crystix22.singularity.core.video.Page;
import io.github.crystix22.singularity.fabric.Singularity;
import io.github.crystix22.singularity.fabric.mixin.OptionInstanceAccess;
import io.github.crystix22.singularity.fabric.mixin.TooltipAccess;
import net.minecraft.client.Minecraft;
import net.minecraft.client.OptionInstance;
import net.minecraft.client.Options;
import net.minecraft.client.TextureFilteringMethod;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.contents.TranslatableContents;
import net.minecraft.util.Util;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Optional;
import java.util.function.BooleanSupplier;
import java.util.stream.Collectors;

/** The settings of Minecraft itself, in the same order as in its own menu. */
final class VanillaSource implements Source {
    private static final int MOST_VALUES = 400;

    private final Minecraft minecraft = Minecraft.getInstance();
    private final Options options = minecraft.options;
    private final Runnable original;
    private final List<Page> pages;
    private final List<OptionKnob<?>> waiting = new ArrayList<>();
    private List<Object> textures;

    VanillaSource(Runnable original) {
        this.original = original;
        List<Knob> display = new ArrayList<>(knobs(options.framerateLimit(), options.enableVsync(), options.inactivityFpsLimit(),
            options.guiScale(), options.gamma()));
        List<Knob> window = new ArrayList<>(knobs(options.fullscreen(), options.exclusiveFullscreen()));
        Monitor monitor = minecraft.getWindow().findBestMonitor();
        if (monitor != null) {
            window.add(new ModeKnob(monitor));
        }
        window.addAll(knobs(options.preferredGraphicsBackend()));
        if (Util.getPlatform() == Util.OS.WINDOWS) {
            window.addAll(knobs(options.preferDXGIPresent()));
        }
        pages = List.of(
            page("display", new Page.Group("", display), new Page.Group("Window", window)),
            page("quality",
                new Page.Group("", knobs(options.graphicsPreset(), options.renderDistance(), options.simulationDistance())),
                new Page.Group("World", knobs(options.ambientOcclusion(), options.biomeBlendRadius(), options.cutoutLeaves(),
                    options.cloudStatus(), options.cloudRange(), options.weatherRadius(), options.improvedFog(),
                    options.improvedTransparency(), options.prioritizeChunkUpdates())),
                new Page.Group("Things that move", knobs(options.particles(), options.entityShadows(), options.entityDistanceScaling())),
                new Page.Group("Textures", texturesGroup())),
            page("preferences", new Page.Group("", knobs(options.showAutosaveIndicator(), options.vignette(), options.attackIndicator(),
                options.chunkSectionFadeInTime(), options.menuBackgroundBlurriness()))),
            Own.page(Singularity.CLIENT));
        textures = textureValues();
    }

    private static Page page(String name, Page.Group... groups) {
        return new Page(Component.translatable("options.video." + name + ".header").getString(), "Minecraft", groups);
    }

    private List<Knob> knobs(OptionInstance<?>... all) {
        return Arrays.stream(all).map(option -> (Knob) knob(option, () -> true)).toList();
    }

    private List<Knob> texturesGroup() {
        return List.of(knob(options.mipmapLevels(), () -> true), knob(options.textureFiltering(), () -> true),
            knob(options.maxAnisotropyBit(), () -> options.textureFiltering().get() == TextureFilteringMethod.ANISOTROPIC));
    }

    private <T> OptionKnob<T> knob(OptionInstance<T> option, BooleanSupplier usable) {
        List<T> values = new ArrayList<>(values(option.values()));
        Knob.Look look = Knob.Look.CHOICE;
        if (option.get() instanceof Boolean) {
            // Minecraft puts "on" first
            values.sort(null);
            look = Knob.Look.SWITCH;
        } else if (!(option.values() instanceof OptionInstance.CycleableValueSet) && values.size() > 6) {
            look = Knob.Look.SLIDER;
        }
        return new OptionKnob<>(option, look, values, usable);
    }

    private static <T> List<T> values(OptionInstance.ValueSet<T> set) {
        if (set instanceof OptionInstance.CycleableValueSet<T> cycle) {
            return cycle.valueListSupplier().getSelectedList();
        }
        OptionInstance.SliderableValueSet<T> slider = (OptionInstance.SliderableValueSet<T>) set;
        List<T> values = new ArrayList<>();
        Optional<T> next = Optional.of(slider.fromSliderValue(0));
        // Some stop after the last one, some give an invalid one, and some repeat it forever
        while (next.isPresent() && values.size() < MOST_VALUES && slider.validateValue(next.get()).equals(next)
            && (values.isEmpty() || !values.get(values.size() - 1).equals(next.get()))) {
            values.add(next.get());
            next = slider.next(next.get());
        }
        if (values.size() == 1) {
            // It has no steps, so make some
            for (int percent = 1; percent <= 100; percent++) {
                values.add(slider.fromSliderValue(percent / 100.0));
            }
        }
        return values;
    }

    private List<Object> textureValues() {
        return List.of(options.mipmapLevels().get(), options.maxAnisotropyBit().get(), options.textureFiltering().get());
    }

    @Override
    public List<Page> pages() {
        return pages;
    }

    @Override
    public void open() {
        textures = textureValues();
    }

    @Override
    public void apply() {
        // Setting one can make others wait, so go through a copy
        List<OptionKnob<?>> all = new ArrayList<>(waiting);
        waiting.clear();
        all.forEach(OptionKnob::set);
        options.save();
    }

    @Override
    public void close() {
        apply();
        minecraft.getWindow().changeFullscreenVideoMode();
        if (!textureValues().equals(textures)) {
            textures = textureValues();
            minecraft.updateMaxMipLevel(options.mipmapLevels().get());
            minecraft.delayTextureReload();
        }
    }

    @Override
    public String warning() {
        return options.isRestartRequiredToApplyVideoSettings() ? "Restart Minecraft to finish this change" : null;
    }

    @Override
    public String original() {
        return "Minecraft";
    }

    @Override
    public void openOriginal() {
        original.run();
    }

    /** "Render Distance: 12 chunks" becomes "12 chunks". */
    static String withoutName(String words, String name) {
        if (!words.startsWith(name)) {
            return words;
        }
        String rest = words.substring(name.length()).replaceFirst("^[\\s:\uFF1A]+", "");
        return rest.isEmpty() ? words : rest;
    }

    private final class OptionKnob<T> extends Knob {
        private final OptionInstance<T> option;
        private final OptionInstanceAccess<T> inside;
        private final List<T> values;
        private final BooleanSupplier usable;
        private final Hint hint;
        /** Picked, but Minecraft doesn't know yet. */
        private T picked;

        @SuppressWarnings("unchecked")
        OptionKnob(OptionInstance<T> option, Look look, List<T> values, BooleanSupplier usable) {
            super(((OptionInstanceAccess<T>) (Object) option).singularity$name().getString(), look);
            this.option = option;
            this.inside = (OptionInstanceAccess<T>) (Object) option;
            this.values = values;
            this.usable = usable;
            this.hint = inside.singularity$name().getContents() instanceof TranslatableContents words ? Hint.of(words.getKey()) : null;
        }

        private int place(T value) {
            int at = values.indexOf(value);
            if (at < 0 && option.values() instanceof OptionInstance.SliderableValueSet<T> slider) {
                double wanted = slider.toSliderValue(value);
                at = 0;
                for (int i = 1; i < values.size(); i++) {
                    if (Math.abs(slider.toSliderValue(values.get(i)) - wanted) < Math.abs(slider.toSliderValue(values.get(at)) - wanted)) {
                        at = i;
                    }
                }
            }
            return at;
        }

        @Override
        public int count() {
            if (option.values() instanceof OptionInstance.ClampingLazyMaxIntRange) {
                // How many there are depends on the size of the window
                values.clear();
                values.addAll(VanillaSource.values(option.values()));
            }
            return values.size();
        }

        @Override
        public int now() {
            return Math.max(0, place(picked != null ? picked : option.get()));
        }

        @Override
        public void pick(int at) {
            T value = values.get(at);
            if (option.values() instanceof OptionInstance.SliderableValueSet<T> slider && !slider.applyValueImmediately()) {
                picked = value;
                if (!waiting.contains(this)) {
                    waiting.add(this);
                }
            } else {
                option.set(value);
            }
        }

        void set() {
            if (picked != null) {
                T value = picked;
                picked = null;
                option.set(value);
            }
        }

        @Override
        public String words(int at) {
            return withoutName(inside.singularity$words().apply(values.get(at)).getString(), name);
        }

        @Override
        public int usual() {
            return place(inside.singularity$usual());
        }

        @Override
        public String about() {
            Tooltip tooltip = inside.singularity$tooltip().apply(picked != null ? picked : option.get());
            // Ours are shorter, but only in English
            if (hint != null && (tooltip == null || options.languageCode.startsWith("en"))) {
                return hint.about;
            }
            return tooltip == null ? "" : ((TooltipAccess) tooltip).singularity$messages().stream()
                .map(Component::getString).collect(Collectors.joining("\n"));
        }

        @Override
        public Effect effect() {
            return hint == null ? null : hint.effect;
        }

        @Override
        public String note() {
            boolean texture = option == options.mipmapLevels() || option == (Object) options.textureFiltering()
                || option == options.maxAnisotropyBit();
            return texture && !textureValues().equals(textures) ? "The textures load again when you leave this menu." : null;
        }

        @Override
        public boolean usable() {
            return usable.getAsBoolean();
        }
    }

    /** The resolution in exclusive fullscreen. The first one is what the screen has now. */
    private final class ModeKnob extends Knob {
        private final Monitor monitor;

        ModeKnob(Monitor monitor) {
            super(Component.translatable("options.fullscreen.resolution").getString(), Look.CHOICE);
            this.monitor = monitor;
        }

        private Window window() {
            return minecraft.getWindow();
        }

        @Override
        public int count() {
            return monitor.modeCount() + 1;
        }

        @Override
        public int now() {
            return window().getPreferredFullscreenVideoMode().map(monitor::indexOfMode).orElse(-1) + 1;
        }

        @Override
        public void pick(int at) {
            window().setPreferredFullscreenVideoMode(at == 0 ? Optional.empty() : Optional.of(monitor.mode(at - 1)));
        }

        @Override
        public String words(int at) {
            if (at == 0) {
                return Component.translatable("options.fullscreen.current").getString();
            }
            VideoMode mode = monitor.mode(at - 1);
            return mode.getWidth() + " x " + mode.getHeight() + ", " + mode.refreshRateLabel() + " Hz";
        }

        @Override
        public int usual() {
            return 0;
        }

        @Override
        public String about() {
            return "Changes when you leave this menu.";
        }

        @Override
        public boolean usable() {
            return options.exclusiveFullscreen().get();
        }
    }
}
