package io.github.crystix22.singularity.core.video;

import io.github.crystix22.singularity.core.Client;
import io.github.crystix22.singularity.core.Module;
import io.github.crystix22.singularity.core.setting.Choice;
import io.github.crystix22.singularity.core.setting.Slider;
import io.github.crystix22.singularity.core.setting.Switch;

import java.util.Arrays;

/** Our own settings that matter for the FPS. */
public final class Own {
    private Own() {
    }

    public static Page page(Client client) {
        return new Page("FPS boost", "Singularity",
            new Page.Group("", Arrays.asList(
                of(client.boost),
                of(client.boost.auto, "Works only as hard as it has to. Turn this off to always use the full strength."),
                of(client.boost.goal, "It starts to leave things out when the game is slower than this."),
                of(client.boost.strength, "Strength", "How soon something is too small to draw. Zooming in brings it back."),
                of(client.boost.particles, "Shows fewer particles while your FPS is low."))),
            new Page.Group("Behind the menus", Arrays.asList(
                of(client.space),
                of(client.space.detail, "Black hole detail", "How sharp it is. Automatic looks at how fast your graphics card is. It's never drawn while you play."),
                of(client.space.motion, "Black hole motion", "A still hole costs next to nothing."))));
    }

    private static Knob of(Module module) {
        return new Knob(module.name, Knob.Look.SWITCH) {
            @Override
            public int count() {
                return 2;
            }

            @Override
            public int now() {
                return module.on ? 1 : 0;
            }

            @Override
            public void pick(int at) {
                module.on = at == 1;
            }

            @Override
            public String words(int at) {
                return at == 1 ? "On" : "Off";
            }

            @Override
            public String about() {
                return module.about + ".";
            }
        };
    }

    private static Knob of(Switch setting, String about) {
        return new Knob(setting.name, Knob.Look.SWITCH) {
            @Override
            public int count() {
                return 2;
            }

            @Override
            public int now() {
                return setting.on ? 1 : 0;
            }

            @Override
            public void pick(int at) {
                setting.on = at == 1;
            }

            @Override
            public String words(int at) {
                return at == 1 ? "On" : "Off";
            }

            @Override
            public String about() {
                return about;
            }
        };
    }

    private static Knob of(Choice setting, String name, String about) {
        return new Knob(name, Knob.Look.CHOICE) {
            @Override
            public int count() {
                return setting.options.size();
            }

            @Override
            public int now() {
                return setting.now;
            }

            @Override
            public void pick(int at) {
                setting.now = at;
            }

            @Override
            public String words(int at) {
                return setting.options.get(at);
            }

            @Override
            public String about() {
                return about;
            }
        };
    }

    private static Knob of(Slider setting, String about) {
        return new Knob(setting.name, Knob.Look.SLIDER) {
            @Override
            public int count() {
                return Math.round((setting.most - setting.least) / setting.step) + 1;
            }

            @Override
            public int now() {
                return Math.round((setting.get() - setting.least) / setting.step);
            }

            @Override
            public void pick(int at) {
                setting.set(setting.least + at * setting.step);
            }

            @Override
            public String words(int at) {
                return setting.words();
            }

            @Override
            public String about() {
                return about;
            }
        };
    }
}
