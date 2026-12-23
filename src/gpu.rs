use crate::scene::{Frame, Material, Vertex, View};
use std::ops::Range;
use wgpu::{self as w, TextureFormat as Format};

const HDR: Format = Format::Rgba16Float;
const DEPTH: Format = Format::Depth32Float;
const SAMPLES: u32 = 4;
const VERTEX_SIZE: u64 = std::mem::size_of::<Vertex>() as u64;

pub struct Gpu {
    pub adapter: w::Adapter,
    pub device: w::Device,
    pub queue: w::Queue,
}

pub fn extent(w: u32, h: u32) -> w::Extent3d {
    w::Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    }
}

impl Gpu {
    pub async fn new(instance: &w::Instance, surface: &w::Surface<'_>) -> Self {
        let adapter = instance
            .request_adapter(&w::RequestAdapterOptions {
                compatible_surface: Some(surface),
                ..Default::default()
            })
            .await
            .expect("No compatible graphics adapter found");
        let limits = if adapter.get_info().backend == w::Backend::Gl {
            w::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())
        } else {
            w::Limits::default()
        };
        let (device, queue) = adapter
            .request_device(&w::DeviceDescriptor {
                required_limits: limits,
                ..Default::default()
            })
            .await
            .expect("Could not initialize the graphics device");
        Self {
            adapter,
            device,
            queue,
        }
    }

    fn texture(
        &self,
        size: w::Extent3d,
        format: Format,
        samples: u32,
        usage: w::TextureUsages,
    ) -> w::Texture {
        self.device.create_texture(&w::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: samples,
            dimension: w::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    }

    fn target(&self, size: w::Extent3d, format: Format, samples: u32) -> w::TextureView {
        let mut flags = w::TextureUsages::RENDER_ATTACHMENT;
        if samples == 1 {
            flags |= w::TextureUsages::TEXTURE_BINDING;
        }
        self.texture(size, format, samples, flags)
            .create_view(&Default::default())
    }

    fn shader(&self, source: &str) -> w::ShaderModule {
        self.device.create_shader_module(w::ShaderModuleDescriptor {
            label: None,
            source: w::ShaderSource::Wgsl(
                format!("{}\n{}", include_str!("../shaders/base.wgsl"), source).into(),
            ),
        })
    }

    fn pipeline(
        &self,
        module: &w::ShaderModule,
        vs: &str,
        fs: &str,
        format: Format,
        scene: bool,
        blend: Option<w::BlendState>,
    ) -> w::RenderPipeline {
        let attributes = w::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4];
        let buffers = [Some(w::VertexBufferLayout {
            array_stride: VERTEX_SIZE,
            step_mode: w::VertexStepMode::Vertex,
            attributes: &attributes,
        })];
        let solid = fs == "crystal";
        self.device
            .create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(fs),
                layout: None,
                vertex: w::VertexState {
                    module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: if vs == "fullscreen" { &[] } else { &buffers },
                },
                primitive: w::PrimitiveState::default(),
                depth_stencil: scene.then_some(w::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(solid),
                    depth_compare: Some(w::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: w::MultisampleState {
                    count: if scene { SAMPLES } else { 1 },
                    ..Default::default()
                },
                fragment: Some(w::FragmentState {
                    module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(w::ColorTargetState {
                        format,
                        blend,
                        write_mask: w::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
    }

    fn bind(
        &self,
        pipeline: &w::RenderPipeline,
        globals: Option<&w::Buffer>,
        textures: &[&w::TextureView],
    ) -> w::BindGroup {
        let mut entries = Vec::new();
        if let Some(buffer) = globals {
            entries.push(w::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            });
        }
        let sampler = self.device.create_sampler(&w::SamplerDescriptor {
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            ..Default::default()
        });
        if !textures.is_empty() {
            entries.push(w::BindGroupEntry {
                binding: 1,
                resource: w::BindingResource::Sampler(&sampler),
            });
            for (i, t) in textures.iter().enumerate() {
                entries.push(w::BindGroupEntry {
                    binding: 2 + i as u32,
                    resource: w::BindingResource::TextureView(t),
                });
            }
        }
        self.device.create_bind_group(&w::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        })
    }
}

struct Draw {
    pipeline: w::RenderPipeline,
    group: w::BindGroup,
}

impl Draw {
    fn new(
        gpu: &Gpu,
        pipeline: w::RenderPipeline,
        uniform: &w::Buffer,
        tex: &[&w::TextureView],
    ) -> Self {
        let group = gpu.bind(&pipeline, Some(uniform), tex);
        Self { pipeline, group }
    }

    fn render(&self, pass: &mut w::RenderPass<'_>, range: Range<u32>) {
        if range.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(range, 0..1);
    }
}

struct Targets {
    msaa: w::TextureView,
    depth: w::TextureView,
    resolved: w::TextureView,
    levels: Vec<(w::TextureView, w::BindGroup)>,
    composite: w::BindGroup,
}

impl Targets {
    fn new(
        gpu: &Gpu,
        size: w::Extent3d,
        filter: &w::RenderPipeline,
        post: &w::RenderPipeline,
        globals: &w::Buffer,
    ) -> Self {
        let msaa = gpu.target(size, HDR, SAMPLES);
        let depth = gpu.target(size, DEPTH, SAMPLES);
        let resolved = gpu.target(size, HDR, 1);
        let mut levels: Vec<(w::TextureView, w::BindGroup)> = Vec::new();
        for i in 1..=5 {
            let size = extent((size.width >> i).max(1), (size.height >> i).max(1));
            let input = levels.last().map(|l| &l.0).unwrap_or(&resolved);
            levels.push((gpu.target(size, HDR, 1), gpu.bind(filter, None, &[input])));
        }
        let mut textures = vec![&resolved];
        textures.extend(levels.iter().map(|l| &l.0));
        let composite = gpu.bind(post, Some(globals), &textures);
        Self {
            msaa,
            depth,
            resolved,
            levels,
            composite,
        }
    }
}

fn pass<'a>(
    encoder: &'a mut w::CommandEncoder,
    view: &w::TextureView,
    targets: Option<&Targets>,
) -> w::RenderPass<'a> {
    encoder.begin_render_pass(&w::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(w::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: targets.map(|t| &t.resolved),
            ops: w::Operations {
                load: w::LoadOp::Clear(w::Color::BLACK),
                store: if targets.is_some() {
                    w::StoreOp::Discard
                } else {
                    w::StoreOp::Store
                },
            },
        })],
        depth_stencil_attachment: targets.map(|t| w::RenderPassDepthStencilAttachment {
            view: &t.depth,
            depth_ops: Some(w::Operations {
                load: w::LoadOp::Clear(1.),
                store: w::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}

// Paint the nebula once, then sample it under the moving lights.
fn backdrop(gpu: &Gpu, shader: &w::ShaderModule, size: w::Extent3d) -> w::TextureView {
    let paint = gpu.pipeline(
        shader,
        "fullscreen",
        "paint",
        Format::Rgba8Unorm,
        false,
        None,
    );
    let tex = gpu.target(size, Format::Rgba8Unorm, 1);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    {
        let mut p = pass(&mut encoder, &tex, None);
        p.set_pipeline(&paint);
        p.draw(0..3, 0..1);
    }
    gpu.queue.submit([encoder.finish()]);
    tex
}

pub struct Renderer {
    pub gpu: Gpu,
    globals: w::Buffer,
    ice: Draw,
    sky: Draw,
    crystal: Draw,
    luminous: Draw,
    filter: w::RenderPipeline,
    post: w::RenderPipeline,
    srgb: bool,
    vertices: w::Buffer,
    targets: Targets,
}

impl Renderer {
    pub fn new(gpu: Gpu, size: w::Extent3d, format: Format) -> Self {
        let sky_shader = gpu.shader(include_str!("../shaders/sky.wgsl"));
        let crystal_shader = gpu.shader(include_str!("../shaders/crystal.wgsl"));
        let sprite = gpu.shader(include_str!("../shaders/light.wgsl"));
        let bloom = gpu.shader(include_str!("../shaders/post.wgsl"));
        let globals = gpu.device.create_buffer(&w::BufferDescriptor {
            label: Some("view"),
            size: 48,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vertices = gpu.device.create_buffer(&w::BufferDescriptor {
            label: Some("geometry"),
            size: 65536 * VERTEX_SIZE,
            usage: w::BufferUsages::VERTEX | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let nebula = backdrop(&gpu, &sky_shader, extent(2880, 1600));

        let add = w::BlendState {
            color: w::BlendComponent {
                src_factor: w::BlendFactor::One,
                dst_factor: w::BlendFactor::One,
                operation: w::BlendOperation::Add,
            },
            alpha: w::BlendComponent::REPLACE,
        };
        let sky = Draw::new(
            &gpu,
            gpu.pipeline(&sky_shader, "fullscreen", "sky", HDR, true, None),
            &globals,
            &[&nebula],
        );
        let crystal = Draw::new(
            &gpu,
            gpu.pipeline(&crystal_shader, "project", "crystal", HDR, true, None),
            &globals,
            &[],
        );
        let luminous = Draw::new(
            &gpu,
            gpu.pipeline(&sprite, "sprite", "shine", HDR, true, Some(add)),
            &globals,
            &[],
        );
        // Prepare both materials before the first frame to keep the transition smooth.
        let ice_shader = gpu.shader(include_str!("../shaders/ice.wgsl"));
        let ice = Draw::new(
            &gpu,
            gpu.pipeline(&ice_shader, "project", "crystal", HDR, true, None),
            &globals,
            &[],
        );
        let filter = gpu.pipeline(&bloom, "fullscreen", "downsample", HDR, false, None);
        let post = gpu.pipeline(&bloom, "fullscreen", "composite", format, false, None);
        let targets = Targets::new(&gpu, size, &filter, &post, &globals);
        Self {
            gpu,
            globals,
            vertices,
            ice,
            sky,
            crystal,
            luminous,
            filter,
            post,
            targets,
            srgb: format.is_srgb(),
        }
    }

    pub fn resize(&mut self, size: w::Extent3d) {
        self.targets = Targets::new(&self.gpu, size, &self.filter, &self.post, &self.globals);
    }

    pub fn render(&self, target: &w::TextureView, view: View, material: Material, frame: &Frame) {
        let (solid, time, fold, halo) = match material {
            Material::Crystal { fold } => (&self.crystal, 0., fold, 1.),
            Material::Ice { time } => (&self.ice, time, 0., 0.),
        };
        let data = [
            view.size.x,
            view.size.y,
            time,
            view.unit,
            view.center.x,
            view.center.y,
            view.radius,
            fold,
            halo,
            u32::from(self.srgb) as f32,
            0.,
            0., // Align the uniform block to 16 bytes.
        ];
        self.gpu
            .queue
            .write_buffer(&self.globals, 0, bytemuck::cast_slice(&data));
        let mut start = 0;
        let [sky, crystal, lights] = [&frame.sky, &frame.crystal, &frame.lights].map(|v| {
            let n = v.len() as u32;
            let range = start..start + n;
            if n > 0 {
                self.gpu.queue.write_buffer(
                    &self.vertices,
                    start as u64 * VERTEX_SIZE,
                    bytemuck::cast_slice(v),
                );
            }
            start += n;
            range
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let t = &self.targets;
        {
            let mut p = pass(&mut encoder, &t.msaa, Some(t));
            p.set_vertex_buffer(0, self.vertices.slice(..));
            self.sky.render(&mut p, 0..3);
            self.luminous.render(&mut p, sky);
            solid.render(&mut p, crystal);
            self.luminous.render(&mut p, lights);
        }
        for (dst, group) in &t.levels {
            let mut p = pass(&mut encoder, dst, None);
            p.set_pipeline(&self.filter);
            p.set_bind_group(0, group, &[]);
            p.draw(0..3, 0..1);
        }
        {
            let mut p = pass(&mut encoder, target, None);
            p.set_pipeline(&self.post);
            p.set_bind_group(0, &t.composite, &[]);
            p.draw(0..3, 0..1);
        }
        self.gpu.queue.submit([encoder.finish()]);
    }
}
