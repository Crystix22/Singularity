//! Puts the black hole behind the interface.

use std::sync::Mutex;

use eframe::egui;
use egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor};
use singularity_scene::{Frame, Renderer};

/// `None` shows the last frame again without redrawing it, which costs almost nothing.
struct Picture(Mutex<Option<Frame>>);

impl CallbackTrait for Picture {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let frame = self.0.lock().ok().and_then(|mut frame| frame.take());
        if let (Some(frame), Some(renderer)) = (frame, resources.get_mut::<Renderer>()) {
            renderer.prepare(device, queue, encoder, &frame);
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(renderer) = resources.get::<Renderer>() {
            renderer.paint(pass);
        }
    }
}

/// Call once at startup.
pub fn install(cc: &eframe::CreationContext<'_>) {
    let state = cc
        .wgpu_render_state
        .as_ref()
        .expect("the launcher always runs on wgpu");
    let renderer = Renderer::new(&state.device, state.target_format);
    state.renderer.write().callback_resources.insert(renderer);
}

pub fn show(painter: &egui::Painter, rect: egui::Rect, frame: Option<Frame>) {
    painter.add(egui_wgpu::Callback::new_paint_callback(
        rect,
        Picture(Mutex::new(frame)),
    ));
}
