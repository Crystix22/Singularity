package io.github.crystix22.singularity.fabric;

import com.mojang.blaze3d.platform.InputConstants;
import com.mojang.blaze3d.platform.VideoMode;
import io.github.crystix22.singularity.core.Effect;
import io.github.crystix22.singularity.core.Game;
import io.github.crystix22.singularity.core.Stack;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Options;
import net.minecraft.client.gui.Hud;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.network.chat.Component;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Answers the core's questions about the game. Only asked while there is a player. */
public final class Bridge implements Game {
    private static final EquipmentSlot[] SLOTS = {
        EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET, EquipmentSlot.MAINHAND, EquipmentSlot.OFFHAND,
    };

    private final Minecraft minecraft = Minecraft.getInstance();
    /** Mouse buttons that are held. Minecraft only keeps this for keys. */
    public final Set<Integer> buttons = new HashSet<>();

    private LocalPlayer player() {
        return minecraft.player;
    }

    @Override
    public int fps() {
        return minecraft.getFps();
    }

    @Override
    public int mostFps() {
        if (!minecraft.isWindowActive()) {
            // Slowed down on purpose
            return 0;
        }
        int most = minecraft.options.framerateLimit().get();
        if (most >= Options.UNLIMITED_FRAMERATE_CUTOFF) {
            most = Integer.MAX_VALUE;
        }
        VideoMode screen = minecraft.getWindow().getActiveVideoMode();
        boolean waits = minecraft.options.enableVsync().get() && screen != null;
        return waits ? Math.min(most, Math.round(screen.getRefreshRate())) : most;
    }

    @Override
    public int ping() {
        PlayerInfo me = minecraft.isLocalServer() ? null : player().connection.getPlayerInfo(player().getUUID());
        return me == null ? -1 : me.getLatency();
    }

    @Override
    public String server() {
        ServerData server = minecraft.getCurrentServer();
        return server == null ? null : server.ip;
    }

    @Override
    public double x() {
        return player().getX();
    }

    @Override
    public double y() {
        return player().getY();
    }

    @Override
    public double z() {
        return player().getZ();
    }

    @Override
    public float yaw() {
        return player().getYRot();
    }

    @Override
    public String biome() {
        return player().level().getBiome(player().blockPosition()).unwrapKey()
            .map(key -> Component.translatable(key.identifier().toLanguageKey("biome")).getString())
            .orElse("");
    }

    @Override
    public long worldTime() {
        return player().level().getDefaultClockTime();
    }

    @Override
    public List<Stack> gear() {
        List<Stack> gear = new ArrayList<>();
        for (EquipmentSlot slot : SLOTS) {
            ItemStack item = player().getItemBySlot(slot);
            if (!item.isEmpty()) {
                boolean wears = item.isDamageableItem();
                int most = item.getMaxDamage();
                gear.add(new Stack(item, item.getCount(), wears ? most - item.getDamageValue() : -1, most));
            }
        }
        return gear;
    }

    @Override
    public List<Effect> effects() {
        List<Effect> effects = new ArrayList<>();
        for (MobEffectInstance effect : player().getActiveEffects().stream().sorted().toList().reversed()) {
            if (effect.showIcon()) {
                effects.add(new Effect(
                    Hud.getMobEffectSprite(effect.getEffect()),
                    effect.getEffect().value().getDisplayName().getString(),
                    effect.getAmplifier() + 1,
                    effect.isInfiniteDuration() ? -1 : effect.getDuration()));
            }
        }
        return effects;
    }

    private KeyMapping mapping(Bind bind) {
        Options options = minecraft.options;
        return switch (bind) {
            case FORWARD -> options.keyUp;
            case LEFT -> options.keyLeft;
            case BACK -> options.keyDown;
            case RIGHT -> options.keyRight;
            case JUMP -> options.keyJump;
            case SNEAK -> options.keyShift;
            case SPRINT -> options.keySprint;
            case ATTACK -> options.keyAttack;
            case USE -> options.keyUse;
        };
    }

    @Override
    public String key(Bind bind) {
        return mapping(bind).saveString();
    }

    private static InputConstants.Key find(String key) {
        try {
            return InputConstants.getKey(key);
        } catch (IllegalArgumentException e) {
            // A key this version doesn't have
            return InputConstants.UNKNOWN;
        }
    }

    @Override
    public boolean isDown(String name) {
        InputConstants.Key key = find(name);
        if (key.equals(InputConstants.UNKNOWN)) {
            return false;
        }
        return switch (key.getType()) {
            case MOUSE -> buttons.contains(key.getValue());
            case KEYBOARD -> InputConstants.isKeyDown(key.getValue());
            default -> false;
        };
    }

    @Override
    public String label(String key) {
        return find(key).getDisplayName().getString();
    }
}
