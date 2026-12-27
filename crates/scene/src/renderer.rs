//! Draws a [`Frame`] on the GPU: the scene in HDR, then bloom, light shafts and the film look.

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use wgpu::util::DeviceExt;

use crate::mesh::{self, Vertex};

/// Matches `Uniforms` in `common.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Uniforms {
    pub size: [f32; 2],
    pub centre: [f32; 2],
    pub radius: f32,
    pub zoom: f32,
    pub elev: f32,
    pub roll: f32,
    pub time: f32,
    pub az: f32,
    pub mass: f32,
    pub grow: f32,
    pub jet: f32,
    pub flare: f32,
    pub hover: f32,
    pub ign: f32,
    pub iga: f32,
    pub win: f32,
    pub neb: f32,
    pub fall: f32,
    pub left: f32,
    pub top: f32,
    pub low: f32,
    pub expo: f32,
    pub flash: f32,
    pub film: f32,
    pub hr: f32,
    pub blink: f32,
    pub out_size: [f32; 2],
    pub srgb: f32,
    /// How far the camera has turned away from the hole, in radians.
    pub yaw: f32,
    /// Where the hole appears on screen once the camera has turned.
    pub seen: [f32; 2],
    pub spare: [f32; 2],
    pub palette: [[f32; 4]; 4],
}

/// A soft glowing dot.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Point {
    pub pos: [f32; 3],
    pub size: f32,
    pub tint: [f32; 4],
}

/// One floating rock or probe: three rotation columns (the first also holds the fade), then position and scale.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Rock {
    pub turn: [[f32; 4]; 3],
    pub at: [f32; 4],
}

/// Everything needed to draw one moment of the scene.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub uniforms: Uniforms,
    /// Size of the scene picture in pixels, which can be smaller than the window.
    pub size: [u32; 2],
    pub points: Vec<Point>,
    /// Rocks for each of the [`mesh::COUNT`] shapes.
    pub rocks: [Vec<Rock>; mesh::COUNT],
    pub dust: bool,
}

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const LEVELS: usize = 6;
const DUST: u32 = 620;
const MAX_POINTS: usize = 7000;
const MAX_ROCKS: usize = 32;

type Buffers<'a> = &'a [Option<wgpu::VertexBufferLayout<'a>>];

struct Target {
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

struct Targets {
    size: [u32; 2],
    scene: Target,
    depth: wgpu::TextureView,
    blur: Vec<Target>,
    rays: Target,
    film: wgpu::BindGroup,
}

struct Pipelines {
    hole: wgpu::RenderPipeline,
    dust: wgpu::RenderPipeline,
    point: wgpu::RenderPipeline,
    rock: wgpu::RenderPipeline,
    bright: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    rays: wgpu::RenderPipeline,
    film: wgpu::RenderPipeline,
}

pub struct Renderer {
    pipes: Pipelines,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    one_texture: wgpu::BindGroupLayout,
    film_textures: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    points: wgpu::Buffer,
    rocks: wgpu::Buffer,
    meshes: Vec<(wgpu::Buffer, u32)>,
    targets: Option<Targets>,
    srgb: bool,
}

struct Pipe<'a> {
    shader: &'a wgpu::ShaderModule,
    vs: &'a str,
    fs: &'a str,
    buffers: Buffers<'a>,
    format: wgpu::TextureFormat,
    /// Add light on top of what is there instead of replacing it.
    add: bool,
    /// `None`: no depth buffer. `Some(true)`: test and write. `Some(false)`: ignore it.
    depth: Option<bool>,
}

fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    p: Pipe<'_>,
) -> wgpu::RenderPipeline {
    let one = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(p.fs),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: p.shader,
            entry_point: Some(p.vs),
            compilation_options: Default::default(),
            buffers: p.buffers,
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: p.depth.map(|on| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(on),
            depth_compare: Some(if on {
                wgpu::CompareFunction::LessEqual
            } else {
                wgpu::CompareFunction::Always
            }),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: p.shader,
            entry_point: Some(p.fs),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: p.format,
                blend: p.add.then_some(wgpu::BlendState {
                    color: one,
                    alpha: one,
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Renderer {
    /// `format` is the format of the window that [`Self::paint`] draws into.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = |name: &str, body: &str| {
            let code = format!("{}\n{body}", include_str!("../shaders/common.wgsl"));
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(name),
                source: wgpu::ShaderSource::Wgsl(code.into()),
            })
        };
        let hole = module("hole", include_str!("../shaders/hole.wgsl"));
        let things = module("things", include_str!("../shaders/things.wgsl"));
        let post = module("post", include_str!("../shaders/post.wgsl"));
        let film = module("film", include_str!("../shaders/film.wgsl"));

        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let texture = |binding| {
            let ty = wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            };
            entry(binding, wgpu::ShaderStages::FRAGMENT, ty)
        };
        let sampler_entry = entry(
            0,
            wgpu::ShaderStages::FRAGMENT,
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        );
        let uniform_type = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let group = |label: &str, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let base = group(
            "uniforms",
            &[entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, uniform_type)],
        );
        let one_texture = group("one texture", &[sampler_entry, texture(1)]);
        let film_textures = group(
            "film textures",
            &[
                sampler_entry,
                texture(1),
                texture(2),
                texture(3),
                texture(4),
            ],
        );
        let layout = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let world_layout = layout(&[Some(&base)]);
        let post_layout = layout(&[Some(&base), Some(&one_texture)]);
        let film_layout = layout(&[Some(&base), Some(&film_textures)]);

        let point_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x4];
        let mesh_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
        let rock_attrs = wgpu::vertex_attr_array![3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4];
        let point_buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<Point>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &point_attrs,
        })];
        let rock_buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &mesh_attrs,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Rock>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &rock_attrs,
            }),
        ];
        let world = |shader: &wgpu::ShaderModule,
                     vs: &str,
                     fs: &str,
                     buffers: Buffers<'_>,
                     add: bool,
                     depth: bool| {
            pipeline(
                device,
                &world_layout,
                Pipe {
                    shader,
                    vs,
                    fs,
                    buffers,
                    format: HDR,
                    add,
                    depth: Some(depth),
                },
            )
        };
        let after = |fs: &str, add: bool| {
            pipeline(
                device,
                &post_layout,
                Pipe {
                    shader: &post,
                    vs: "vs_full",
                    fs,
                    buffers: &[],
                    format: HDR,
                    add,
                    depth: None,
                },
            )
        };
        let pipes = Pipelines {
            hole: world(&hole, "vs_full", "fs_hole", &[], false, false),
            dust: world(&things, "vs_dust", "fs_glow", &[], true, false),
            point: world(&things, "vs_point", "fs_glow", &point_buffers, true, false),
            rock: world(&things, "vs_rock", "fs_rock", &rock_buffers, false, true),
            bright: after("fs_bright", false),
            down: after("fs_down", false),
            up: after("fs_up", true),
            rays: after("fs_rays", false),
            film: pipeline(
                device,
                &film_layout,
                Pipe {
                    shader: &film,
                    vs: "vs_full",
                    fs: "fs_film",
                    buffers: &[],
                    format,
                    add: false,
                    depth: None,
                },
            ),
        };

        let buffer = |label: &str, size: usize, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: size as u64,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniforms = buffer(
            "uniforms",
            size_of::<Uniforms>(),
            wgpu::BufferUsages::UNIFORM,
        );
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uniforms"),
            layout: &base,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let meshes = mesh::all()
            .iter()
            .map(|m| {
                let contents = cast_slice(m);
                let init = wgpu::util::BufferInitDescriptor {
                    label: Some("rock mesh"),
                    contents,
                    usage: wgpu::BufferUsages::VERTEX,
                };
                (device.create_buffer_init(&init), m.len() as u32)
            })
            .collect();
        Self {
            points: buffer(
                "points",
                MAX_POINTS * size_of::<Point>(),
                wgpu::BufferUsages::VERTEX,
            ),
            rocks: buffer(
                "rocks",
                MAX_ROCKS * size_of::<Rock>(),
                wgpu::BufferUsages::VERTEX,
            ),
            pipes,
            uniforms,
            bind,
            one_texture,
            film_textures,
            sampler,
            meshes,
            targets: None,
            srgb: format.is_srgb(),
        }
    }

    fn texture(
        device: &wgpu::Device,
        size: [u32; 2],
        format: wgpu::TextureFormat,
    ) -> wgpu::TextureView {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene target"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        texture.create_view(&Default::default())
    }

    fn textures(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        views: &[&wgpu::TextureView],
    ) -> wgpu::BindGroup {
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Sampler(&self.sampler),
        }];
        for (binding, view) in (1..).zip(views) {
            entries.push(wgpu::BindGroupEntry {
                binding,
                resource: wgpu::BindingResource::TextureView(view),
            });
        }
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("textures"),
            layout,
            entries: &entries,
        })
    }

    fn resize(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let target = |shrink: usize| {
            let view = Self::texture(
                device,
                [(size[0] >> shrink).max(2), (size[1] >> shrink).max(2)],
                HDR,
            );
            Target {
                bind: self.textures(device, &self.one_texture, &[&view]),
                view,
            }
        };
        let scene = target(0);
        let blur: Vec<_> = (1..=LEVELS).map(target).collect();
        let rays = target(2);
        let film = self.textures(
            device,
            &self.film_textures,
            &[&scene.view, &blur[0].view, &blur[3].view, &rays.view],
        );
        self.targets = Some(Targets {
            size,
            depth: Self::texture(device, size, DEPTH),
            scene,
            blur,
            rays,
            film,
        });
    }

    /// Records every pass except the last one, which [`Self::paint`] draws into the window.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &Frame,
    ) {
        self.resize(device, frame.size);
        let Some(targets) = &self.targets else { return };
        let mut uniforms = frame.uniforms;
        uniforms.srgb = if self.srgb { 1.0 } else { 0.0 };
        queue.write_buffer(&self.uniforms, 0, bytes_of(&uniforms));
        let points = &frame.points[..frame.points.len().min(MAX_POINTS)];
        if !points.is_empty() {
            queue.write_buffer(&self.points, 0, cast_slice(points));
        }
        let rocks: Vec<Rock> = frame
            .rocks
            .iter()
            .flatten()
            .copied()
            .take(MAX_ROCKS)
            .collect();
        if !rocks.is_empty() {
            queue.write_buffer(&self.rocks, 0, cast_slice(&rocks));
        }

        {
            let clear = wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &targets.scene.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: clear,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &targets.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_pipeline(&self.pipes.hole);
            pass.draw(0..3, 0..1);
            if frame.dust {
                pass.set_pipeline(&self.pipes.dust);
                pass.draw(0..6, 0..DUST);
            }
            if !points.is_empty() {
                pass.set_pipeline(&self.pipes.point);
                pass.set_vertex_buffer(0, self.points.slice(..));
                pass.draw(0..6, 0..points.len() as u32);
            }
            if !rocks.is_empty() {
                pass.set_pipeline(&self.pipes.rock);
                pass.set_vertex_buffer(1, self.rocks.slice(..));
                let mut first = 0;
                for (shape, (mesh, vertices)) in frame.rocks.iter().zip(&self.meshes) {
                    let end = (first + shape.len() as u32).min(rocks.len() as u32);
                    if end > first {
                        pass.set_vertex_buffer(0, mesh.slice(..));
                        pass.draw(0..*vertices, first..end);
                    }
                    first = end;
                }
            }
        }

        let mut post = |pipe: &wgpu::RenderPipeline, from: &Target, to: &Target, keep: bool| {
            let load = if keep {
                wgpu::LoadOp::Load
            } else {
                wgpu::LoadOp::Clear(wgpu::Color::BLACK)
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &to.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &from.bind, &[]);
            pass.draw(0..3, 0..1);
        };
        let blur = &targets.blur;
        post(&self.pipes.bright, &targets.scene, &blur[0], false);
        for i in 1..LEVELS {
            post(&self.pipes.down, &blur[i - 1], &blur[i], false);
        }
        for i in (1..LEVELS).rev() {
            post(&self.pipes.up, &blur[i], &blur[i - 1], true);
        }
        post(&self.pipes.rays, &blur[1], &targets.rays, false);
    }

    /// Draws the finished picture into the window. Shows nothing until [`Self::prepare`] has run once.
    pub fn paint(&self, pass: &mut wgpu::RenderPass<'static>) {
        let Some(targets) = &self.targets else { return };
        pass.set_pipeline(&self.pipes.film);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_bind_group(1, &targets.film, &[]);
        pass.draw(0..3, 0..1);
    }
}
