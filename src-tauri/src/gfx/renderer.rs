use super::context::GfxContext;
use super::shader_manager::{ShaderManager, FULLSCREEN_VS};
use super::uniforms::GpuUniforms;
use crate::config::EffectParams;
use crate::error::AppResult;

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    uniform_bgl: wgpu::BindGroupLayout,
    capture_bgl: wgpu::BindGroupLayout,
    capture_sampler: wgpu::Sampler,
    capture_texture: Option<wgpu::Texture>,
    capture_bind_group: Option<wgpu::BindGroup>,
}

impl Renderer {
    pub fn new(ctx: &GfxContext, custom_shader: Option<&str>) -> AppResult<Self> {
        let device = &ctx.device;

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniforms"),
            size: std::mem::size_of::<GpuUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let uniform_bgl =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("uniform-bgl"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uniform-bg"),
            layout: &uniform_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let capture_bgl =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("capture-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let capture_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("capture-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let pipeline = Self::build_pipeline(ctx, &uniform_bgl, &capture_bgl, custom_shader)?;

        Ok(Self {
            pipeline,
            uniform_buffer,
            uniform_bind_group,
            uniform_bgl,
            capture_bgl,
            capture_sampler,
            capture_texture: None,
            capture_bind_group: None,
        })
    }

    fn build_pipeline(
        ctx: &GfxContext,
        uniform_bgl: &wgpu::BindGroupLayout,
        capture_bgl: &wgpu::BindGroupLayout,
        custom_shader: Option<&str>,
    ) -> AppResult<wgpu::RenderPipeline> {
        let device = &ctx.device;

        let vs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fullscreen-vs"),
            source: wgpu::ShaderSource::Wgsl(FULLSCREEN_VS.into()),
        });

        let fs_src = ShaderManager::resolve_fragment(custom_shader);
        let fs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("effect-fs"),
            source: wgpu::ShaderSource::Wgsl(fs_src),
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline-layout"),
            bind_group_layouts: &[uniform_bgl, capture_bgl],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("effect-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &vs,
                entry_point: "vs_main",
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fs,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: ctx.config.format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Ok(pipeline)
    }

    pub fn rebuild_shader(
        &mut self,
        ctx: &GfxContext,
        custom_shader: Option<&str>,
    ) -> AppResult<()> {
        self.pipeline = Self::build_pipeline(ctx, &self.uniform_bgl, &self.capture_bgl, custom_shader)?;
        Ok(())
    }

    pub fn update_params(
        &self,
        ctx: &GfxContext,
        params: &EffectParams,
        time: f32,
        window_pos: [f32; 2],
        capture_size: [f32; 2],
    ) {
        let u = GpuUniforms::from_params(
            params,
            [ctx.config.width as f32, ctx.config.height as f32],
            window_pos,
            time,
            capture_size,
        );
        ctx.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&u));
    }

    pub fn update_capture_frame(
        &mut self,
        ctx: &GfxContext,
        data: &[u8],
        width: u32,
        height: u32,
    ) {
        let recreate = match self.capture_texture.as_ref() {
            Some(t) => t.width() != width || t.height() != height,
            None => true,
        };

        if recreate {
            let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("capture-frame"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("capture-bg"),
                layout: &self.capture_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.capture_sampler),
                    },
                ],
            });
            self.capture_texture = Some(texture);
            self.capture_bind_group = Some(bind_group);
        }

        let texture = self.capture_texture.as_ref().unwrap();
        ctx.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn render(&self, ctx: &GfxContext) -> AppResult<()> {
        let frame = ctx.surface.get_current_texture()?;
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame-encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("effect-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            if let Some(ref bg) = self.capture_bind_group {
                pass.set_bind_group(1, bg, &[]);
            }
            pass.draw(0..3, 0..1);
        }
        ctx.queue.submit(std::iter::once(encoder.finish()));
        frame.present();
        Ok(())
    }
}
