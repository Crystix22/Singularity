package io.github.crystix22.singularity.fabric.video;

import io.github.crystix22.singularity.core.video.Knob;
import io.github.crystix22.singularity.core.video.Own;
import io.github.crystix22.singularity.core.video.Page;
import io.github.crystix22.singularity.fabric.Singularity;
import net.caffeinemc.mods.sodium.api.config.option.OptionFlag;
import net.caffeinemc.mods.sodium.api.config.option.SteppedValidator;
import net.caffeinemc.mods.sodium.client.config.ConfigManager;
import net.caffeinemc.mods.sodium.client.config.structure.BooleanOption;
import net.caffeinemc.mods.sodium.client.config.structure.Config;
import net.caffeinemc.mods.sodium.client.config.structure.EnumOption;
import net.caffeinemc.mods.sodium.client.config.structure.ExternalButtonOption;
import net.caffeinemc.mods.sodium.client.config.structure.ExternalPage;
import net.caffeinemc.mods.sodium.client.config.structure.IntegerOption;
import net.caffeinemc.mods.sodium.client.config.structure.ModOptions;
import net.caffeinemc.mods.sodium.client.config.structure.Option;
import net.caffeinemc.mods.sodium.client.config.structure.OptionGroup;
import net.caffeinemc.mods.sodium.client.config.structure.StatefulOption;
import net.minecraft.client.Minecraft;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;

/** The settings of Sodium, which has most of Minecraft's too, and of every mod that adds its own to Sodium's menu. */
final class SodiumSource implements Source {
    private final Config config = ConfigManager.CONFIG;
    private final Runnable original;
    private final List<Page> pages = new ArrayList<>();
    private final List<StatefulOption<?>> stateful = new ArrayList<>();
    private boolean restart;

    SodiumSource(Runnable original) {
        this.original = original;
        for (ModOptions mod : config.getModOptions()) {
            for (net.caffeinemc.mods.sodium.client.config.structure.Page page : mod.pages()) {
                if (page instanceof ExternalPage external) {
                    pages.add(new Page(page.name().getString(), mod.name(),
                        () -> external.currentScreenConsumer().accept(Minecraft.getInstance().gui.screen())));
                    continue;
                }
                Page ours = new Page(page.name().getString(), mod.name());
                for (OptionGroup group : page.groups()) {
                    List<Knob> knobs = group.options().stream().map(this::knob).toList();
                    if (!knobs.isEmpty()) {
                        ours.groups.add(new Page.Group(group.name() == null ? "" : group.name().getString(), knobs));
                    }
                }
                pages.add(ours);
            }
        }
        pages.add(Own.page(Singularity.CLIENT));
        // If this Sodium works differently, it's better to find out now than in the middle of drawing
        for (Page page : pages) {
            for (Page.Group group : page.groups) {
                for (Knob knob : group.knobs) {
                    knob.usable();
                    knob.words(knob.now());
                    knob.usual();
                    knob.about();
                    knob.effect();
                    knob.note();
                }
            }
        }
    }

    private Knob knob(Option option) {
        if (option instanceof StatefulOption<?> it) {
            stateful.add(it);
        }
        return switch (option) {
            case BooleanOption it -> new SwitchKnob(it);
            case IntegerOption it -> new NumberKnob(it);
            case EnumOption<?> it -> new EnumKnob<>(it);
            case ExternalButtonOption it -> new ButtonKnob(it);
            default -> throw new IllegalStateException("No idea what " + option.getClass() + " is");
        };
    }

    private static boolean flagged(Option option, OptionFlag flag) {
        // Null when it has none
        return option.getFlags() != null && option.getFlags().contains(flag.getId());
    }

    @Override
    public List<Page> pages() {
        return pages;
    }

    @Override
    public void open() {
        config.resetAllOptionsFromBindings();
        config.invalidateGlobalRebuildDependents();
    }

    /** Everything but the textures, because loading those again takes a while. They wait until the menu closes. */
    @Override
    public void apply() {
        Map<StatefulOption<?>, Object> later = new IdentityHashMap<>();
        for (StatefulOption<?> option : stateful) {
            if (flagged(option, OptionFlag.REQUIRES_ASSET_RELOAD) && option.hasChanged()) {
                later.put(option, hold(option));
            }
        }
        applyAll();
        later.forEach(SodiumSource::release);
    }

    private static <V> V hold(StatefulOption<V> option) {
        V wanted = option.getValidatedValue();
        option.modifyValue(option.getAppliedValue());
        return wanted;
    }

    @SuppressWarnings("unchecked")
    private static <V> void release(StatefulOption<V> option, Object wanted) {
        option.modifyValue((V) wanted);
    }

    private void applyAll() {
        for (StatefulOption<?> option : stateful) {
            // Also replaces a value that isn't allowed any more
            option.getValidatedValue();
            restart |= flagged(option, OptionFlag.REQUIRES_GAME_RESTART) && option.hasChanged();
        }
        if (config.anyOptionChanged()) {
            config.applyAllOptions();
        }
    }

    @Override
    public void close() {
        applyAll();
    }

    @Override
    public String warning() {
        return restart || Minecraft.getInstance().options.isRestartRequiredToApplyVideoSettings()
            ? "Restart Minecraft to finish this change" : null;
    }

    @Override
    public String original() {
        return "Sodium";
    }

    @Override
    public void openOriginal() {
        original.run();
    }

    private abstract static class SodiumKnob<O extends Option> extends Knob {
        final O option;

        SodiumKnob(O option, Look look) {
            super(option.getName().getString(), look);
            this.option = option;
        }

        @Override
        public String about() {
            return option.getTooltip().getString();
        }

        @Override
        public Effect effect() {
            return option.getImpact() == null ? null : switch (option.getImpact()) {
                case LOW -> Effect.SMALL;
                case MEDIUM -> Effect.MEDIUM;
                case HIGH -> Effect.BIG;
                case VARIES -> Effect.VARIES;
            };
        }

        @Override
        public String note() {
            return flagged(option, OptionFlag.REQUIRES_ASSET_RELOAD) && option.hasChanged()
                ? "The textures load again when you leave this menu." : null;
        }

        @Override
        public boolean usable() {
            return option.isEnabled();
        }
    }

    private final class SwitchKnob extends SodiumKnob<BooleanOption> {
        SwitchKnob(BooleanOption option) {
            super(option, Look.SWITCH);
        }

        @Override
        public int count() {
            return 2;
        }

        @Override
        public int now() {
            return option.getValidatedValue() ? 1 : 0;
        }

        @Override
        public void pick(int at) {
            option.modifyValue(at == 1);
        }

        @Override
        public String words(int at) {
            return at == 1 ? "On" : "Off";
        }

        @Override
        public int usual() {
            return option.getDefaultValue().get(config) ? 1 : 0;
        }
    }

    private final class NumberKnob extends SodiumKnob<IntegerOption> {
        NumberKnob(IntegerOption option) {
            super(option, count(option) > 6 ? Look.SLIDER : Look.CHOICE);
        }

        private static int count(IntegerOption option) {
            SteppedValidator range = option.getSteppedValidator();
            return Math.max(1, (range.max() - range.min()) / range.step() + 1);
        }

        private int place(int value) {
            SteppedValidator range = option.getSteppedValidator();
            return Math.max(0, Math.min(count() - 1, (value - range.min()) / range.step()));
        }

        private int value(int at) {
            SteppedValidator range = option.getSteppedValidator();
            return range.min() + at * range.step();
        }

        @Override
        public int count() {
            return count(option);
        }

        @Override
        public int now() {
            return place(option.getValidatedValue());
        }

        @Override
        public void pick(int at) {
            option.modifyValue(value(at));
        }

        @Override
        public String words(int at) {
            return option.formatValue(value(at)).getString();
        }

        @Override
        public int usual() {
            return place(option.getDefaultValue().get(config));
        }
    }

    private final class EnumKnob<E extends Enum<E>> extends SodiumKnob<EnumOption<E>> {
        EnumKnob(EnumOption<E> option) {
            super(option, Look.CHOICE);
        }

        private List<E> values() {
            return Arrays.stream(option.getEnumClass().getEnumConstants()).filter(option::isValueAllowed).toList();
        }

        @Override
        public int count() {
            return values().size();
        }

        @Override
        public int now() {
            return Math.max(0, values().indexOf(option.getValidatedValue()));
        }

        @Override
        public void pick(int at) {
            option.modifyValue(values().get(at));
        }

        @Override
        public String words(int at) {
            return option.getElementName(values().get(at)).getString();
        }

        @Override
        public int usual() {
            return values().indexOf(option.getDefaultValue().get(config));
        }
    }

    private static final class ButtonKnob extends SodiumKnob<ExternalButtonOption> {
        ButtonKnob(ExternalButtonOption option) {
            super(option, Look.BUTTON);
        }

        @Override
        public int count() {
            return 1;
        }

        @Override
        public int now() {
            return 0;
        }

        @Override
        public void pick(int at) {
            option.getCurrentScreenConsumer().accept(Minecraft.getInstance().gui.screen());
        }

        @Override
        public String words(int at) {
            return "Open";
        }
    }
}
