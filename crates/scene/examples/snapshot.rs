//! Renders moments of the scene to PNG files without opening a window.
//!
//! ```text
//! cargo run --release -p singularity-scene --example snapshot -- <folder> [intro:<seconds> | menu | star:<seconds> | cinema:<seconds> | away:<seconds>]...
//! ```

use singularity_scene::{Event, Frame, Layout, Renderer, Scene};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 800;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const STEP: f32 = 1.0 / 60.0;

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().expect("give a folder to save into");
    let gpu = Gpu::new();
    let mut renderer = Renderer::new(&gpu.device, FORMAT);
    for moment in args {
        let started = std::time::Instant::now();
        let frame = simulate(&moment);
        let pixels = gpu.draw(&mut renderer, &frame);
        let path = format!("{folder}/{}.png", moment.replace([':', '.'], "-"));
        let mut encoder = png::Encoder::new(
            std::io::BufWriter::new(std::fs::File::create(&path).unwrap()),
            WIDTH,
            HEIGHT,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
        println!("{path} in {:?}", started.elapsed());
    }
}

fn simulate(moment: &str) -> Frame {
    let layout = Layout {
        size: [WIDTH as f32, HEIGHT as f32],
        hole: [WIDTH as f32 * 0.5, HEIGHT as f32 * 0.5],
        hole_radius: HEIGHT as f32 * 0.1275,
        pixels_per_point: 1.0,
        words: false,
        grid: false,
        pointer: [0.0; 2],
    };
    let (kind, seconds) = moment.split_once(':').unwrap_or((moment, "3"));
    let seconds: f32 = seconds.parse().expect("seconds should be a number");
    let mut scene = Scene::new(4);
    scene.fire(Event::Rocks, &layout);
    match kind {
        "intro" => scene.play_intro(false),
        "star" => scene.fire(Event::Star, &layout),
        "cinema" => scene.set_cinema(true),
        "away" => scene.look_away(true),
        "supernova" => scene.fire(Event::Supernova, &layout),
        "jets" => scene.fire(Event::Jets, &layout),
        _ => {}
    }
    for _ in 0..(seconds / STEP) as usize {
        if kind == "dive" {
            scene.dive(scene.fall + STEP / 7.0);
        }
        scene.update(STEP, &layout);
    }
    scene.frame(&layout)
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    fn new() -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        };
        let adapter =
            pollster::block_on(instance.request_adapter(&options)).expect("no graphics card found");
        println!(
            "drawing with {} ({:?})",
            adapter.get_info().name,
            adapter.get_info().backend
        );
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .expect("could not use the graphics card");
        Self { device, queue }
    }

    fn draw(&self, renderer: &mut Renderer, frame: &Frame) -> Vec<u8> {
        let size = wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(WIDTH * HEIGHT * 4),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        renderer.prepare(&self.device, &self.queue, &mut encoder, frame);
        {
            let ops = wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            };
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops,
                })],
                ..Default::default()
            });
            renderer.paint(&mut pass.forget_lifetime());
        }
        // Rows are 1280 * 4 = 5120 bytes, already a multiple of the 256 the GPU needs
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(WIDTH * 4),
            rows_per_image: None,
        };
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout,
            },
            size,
        );
        self.queue.submit([encoder.finish()]);
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        data.to_vec()
    }
}
