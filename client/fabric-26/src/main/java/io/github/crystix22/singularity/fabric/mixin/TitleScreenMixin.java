package io.github.crystix22.singularity.fabric.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import com.mojang.realmsclient.gui.screens.RealmsNotificationsScreen;
import io.github.crystix22.singularity.fabric.Singularity;
import io.github.crystix22.singularity.fabric.TitleLook;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.LogoRenderer;
import net.minecraft.client.gui.components.SplashRenderer;
import net.minecraft.client.gui.screens.TitleScreen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(TitleScreen.class)
abstract class TitleScreenMixin {
    @WrapOperation(method = "extractRenderState", at = @At(value = "INVOKE", target =
        "Lnet/minecraft/client/gui/components/LogoRenderer;extractRenderState(Lnet/minecraft/client/gui/GuiGraphicsExtractor;IF)V"))
    private void singularity$name(LogoRenderer logo, GuiGraphicsExtractor graphics, int width, float alpha, Operation<Void> original) {
        if (TitleLook.ours()) {
            TitleLook.name(graphics, alpha);
        } else {
            original.call(logo, graphics, width, alpha);
        }
    }

    @WrapOperation(method = "extractRenderState", at = @At(value = "INVOKE", target =
        "Lnet/minecraft/client/gui/components/SplashRenderer;extractRenderState(Lnet/minecraft/client/gui/GuiGraphicsExtractor;ILnet/minecraft/client/gui/Font;F)V"))
    private void singularity$splash(SplashRenderer splash, GuiGraphicsExtractor graphics, int width, Font font, float alpha, Operation<Void> original) {
        if (!TitleLook.ours()) {
            original.call(splash, graphics, width, font, alpha);
        } else if (Singularity.CLIENT.title.splash.now != 2) {
            TitleLook.splash(graphics, splash, alpha);
        }
    }

    @WrapOperation(method = "extractRenderState", at = @At(value = "INVOKE", target =
        "Lnet/minecraft/client/gui/GuiGraphicsExtractor;text(Lnet/minecraft/client/gui/Font;Ljava/lang/String;III)V"))
    private void singularity$version(GuiGraphicsExtractor graphics, Font font, String version, int x, int y, int colour, Operation<Void> original) {
        if (TitleLook.ours()) {
            TitleLook.version(graphics, version, (colour >>> 24) / 255f);
        } else {
            original.call(graphics, font, version, x, y, colour);
        }
    }

    /** The little icons on the Realms button. */
    @WrapOperation(method = "extractRenderState", at = @At(value = "INVOKE", target =
        "Lcom/mojang/realmsclient/gui/screens/RealmsNotificationsScreen;extractRenderState(Lnet/minecraft/client/gui/GuiGraphicsExtractor;)V"))
    private void singularity$realms(RealmsNotificationsScreen realms, GuiGraphicsExtractor graphics, Operation<Void> original) {
        graphics.pose().pushMatrix();
        if (TitleLook.ours()) {
            graphics.pose().translate(TitleLook.movedX, TitleLook.movedY);
        }
        original.call(realms, graphics);
        graphics.pose().popMatrix();
    }
}
