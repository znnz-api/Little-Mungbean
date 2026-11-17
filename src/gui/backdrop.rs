//! Background-only render pass for CSS-like glass surfaces in eframe/WGPU.
//!
//! Replaying the existing picture/connection meshes avoids framebuffer readback and
//! excludes text, icons and popups from the filter. The resulting texture is drawn
//! with egui's rounded, antialiased rectangles, before each control's foreground.
use backdrop_blur_core::{
    BackdropBlur, BlurRadius, BlurRequest, CornerRadius, Presence, Region, Scale, Tint,
};
use backdrop_blur_wgpu::{SourceColorSpace, SourceView, WgpuBlur};
use eframe::{
    egui::{self, Color32, Rect, TextureId, TextureOptions, epaint},
    egui_wgpu::{
        self, CallbackTrait, RenderState, Renderer, RendererOptions, ScreenDescriptor, wgpu,
    },
};
use std::sync::{Arc, Mutex};

const STATE_ID: &str = "mungbean-backdrop-renderer";
const FRAME_ID: &str = "mungbean-backdrop-frame";
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
// Blur at quarter resolution: sigma 20 becomes 5 pixels, allowing the backend
// to use its Gaussian path (15-pixel support) at every monitor DPI. Foreground
// controls are still rendered at native resolution.
const FILTER_PIXELS_PER_POINT: f32 = 0.25;
const CSS_BLUR_SIGMA: f32 = 20.0;

#[derive(Clone)]
struct Handle {
    render: RenderState,
    gpu: Arc<Mutex<GlassRenderer>>,
    texture: TextureId,
}

#[derive(Clone)]
struct FrameTexture {
    texture: TextureId,
    viewport: Rect,
    frame: u64,
}

pub(super) fn initialize(ctx: &egui::Context, render: Option<&RenderState>) {
    let Some(render) = render else { return };
    let gpu = GlassRenderer::new(&render.device, &render.queue);
    let texture = render.renderer.write().register_native_texture(
        &render.device,
        &gpu.targets.filtered,
        wgpu::FilterMode::Linear,
    );
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::new(STATE_ID),
            Handle {
                render: render.clone(),
                gpu: Arc::new(Mutex::new(gpu)),
                texture,
            },
        );
    });
}

pub(super) fn shape_count(ui: &egui::Ui) -> usize {
    ui.ctx().graphics(|graphics| {
        graphics
            .get(ui.layer_id())
            .map_or(0, |list| list.all_entries().len())
    })
}

pub(super) fn prepare_frame(ui: &egui::Ui, start: usize, background: TextureId) {
    let Some(handle) = ui
        .ctx()
        .data(|data| data.get_temp::<Handle>(egui::Id::new(STATE_ID)))
    else {
        return;
    };
    let viewport = ui.ctx().viewport_rect();
    let scale = FILTER_PIXELS_PER_POINT;
    let size = [
        (viewport.width() * scale).round().max(1.0) as u32,
        (viewport.height() * scale).round().max(1.0) as u32,
    ];
    {
        let mut gpu = handle.gpu.lock().unwrap_or_else(|error| error.into_inner());
        if gpu.targets.size != size {
            gpu.resize(&handle.render.device, size);
            handle
                .render
                .renderer
                .write()
                .update_egui_texture_from_wgpu_texture(
                    &handle.render.device,
                    &gpu.targets.filtered,
                    wgpu::FilterMode::Linear,
                    handle.texture,
                );
        }
    }
    let shapes = ui.ctx().graphics(|graphics| {
        graphics.get(ui.layer_id()).map_or_else(Vec::new, |list| {
            list.all_entries().skip(start).cloned().collect()
        })
    });
    // Tessellate at native DPI so thin connection strokes retain their original
    // coverage before the GPU downsamples the backdrop.
    let jobs = ui.ctx().tessellate(shapes, ui.ctx().pixels_per_point());
    ui.painter().add(egui_wgpu::Callback::new_paint_callback(
        viewport,
        BackgroundPass {
            gpu: handle.gpu,
            jobs,
            background,
        },
    ));
    let frame_number = ui.ctx().cumulative_frame_nr();
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            egui::Id::new(FRAME_ID),
            FrameTexture {
                texture: handle.texture,
                viewport,
                frame: frame_number,
            },
        );
    });
}

pub(super) fn paint_surface(
    ui: &egui::Ui,
    rect: Rect,
    radius: egui::CornerRadius,
    tint: Color32,
) -> bool {
    let frame = ui
        .ctx()
        .data(|data| data.get_temp::<FrameTexture>(egui::Id::new(FRAME_ID)));
    let Some(frame) = frame.filter(|frame| frame.frame == ui.ctx().cumulative_frame_nr()) else {
        return false;
    };
    let uv = Rect::from_min_max(
        ((rect.min - frame.viewport.min) / frame.viewport.size()).to_pos2(),
        ((rect.max - frame.viewport.min) / frame.viewport.size()).to_pos2(),
    );
    ui.painter().add(
        epaint::RectShape::filled(rect, radius, Color32::WHITE).with_texture(frame.texture, uv),
    );
    ui.painter().rect_filled(rect, radius, tint);
    true
}

struct BackgroundPass {
    gpu: Arc<Mutex<GlassRenderer>>,
    jobs: Vec<epaint::ClippedPrimitive>,
    background: TextureId,
}

impl CallbackTrait for BackgroundPass {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        _resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        self.gpu
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .render(device, queue, encoder, &self.jobs, self.background);
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        _pass: &mut wgpu::RenderPass<'static>,
        _resources: &egui_wgpu::CallbackResources,
    ) {
        // Filtering was encoded in prepare; ordinary egui meshes display the result.
    }
}

struct Targets {
    size: [u32; 2],
    source: wgpu::TextureView,
    blurred: wgpu::TextureView,
    filtered: wgpu::TextureView,
    saturation_bind: wgpu::BindGroup,
}

struct GlassRenderer {
    renderer: Renderer,
    background: TextureId,
    blur: WgpuBlur,
    saturation_layout: wgpu::BindGroupLayout,
    saturation_sampler: wgpu::Sampler,
    saturation_pipeline: wgpu::RenderPipeline,
    targets: Targets,
}

impl GlassRenderer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let mut renderer = Renderer::new(device, FORMAT, RendererOptions::PREDICTABLE);
        // Only white primitives and the embedded background occur in this replay.
        renderer.update_texture(
            device,
            queue,
            TextureId::default(),
            &epaint::ImageDelta::full(
                egui::ColorImage::filled([1, 1], Color32::WHITE),
                TextureOptions::LINEAR,
            ),
        );
        let image = resvg::tiny_skia::Pixmap::decode_png(include_bytes!("../../assets/gui/bg.png"))
            .expect("embedded background PNG");
        let background = TextureId::Managed(1);
        renderer.update_texture(
            device,
            queue,
            background,
            &epaint::ImageDelta::full(
                egui::ColorImage::from_rgba_premultiplied(
                    [image.width() as usize, image.height() as usize],
                    image.data(),
                ),
                TextureOptions::LINEAR,
            ),
        );
        let saturation_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glass saturation layout"),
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
        let saturation_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glass saturation sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("backdrop_saturation.wgsl"));
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("glass saturation pipeline layout"),
            bind_group_layouts: &[Some(&saturation_layout)],
            immediate_size: 0,
        });
        let saturation_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("glass saturation 140%"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let targets = Targets::new(device, [1, 1], &saturation_layout, &saturation_sampler);
        Self {
            renderer,
            background,
            blur: WgpuBlur::new(device),
            saturation_layout,
            saturation_sampler,
            saturation_pipeline,
            targets,
        }
    }

    fn resize(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        self.targets = Targets::new(
            device,
            size,
            &self.saturation_layout,
            &self.saturation_sampler,
        );
    }

    fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        jobs: &[epaint::ClippedPrimitive],
        background: TextureId,
    ) {
        let screen = ScreenDescriptor {
            size_in_pixels: self.targets.size,
            pixels_per_point: FILTER_PIXELS_PER_POINT,
        };
        let mut jobs = jobs.to_vec();
        for job in &mut jobs {
            if let epaint::Primitive::Mesh(mesh) = &mut job.primitive {
                mesh.texture_id = if mesh.texture_id == background {
                    self.background
                } else {
                    TextureId::default()
                };
            }
        }
        let callbacks = self
            .renderer
            .update_buffers(device, queue, encoder, &jobs, &screen);
        debug_assert!(
            callbacks.is_empty(),
            "background replay cannot include callbacks"
        );
        {
            let mut pass = begin_pass(
                encoder,
                "glass picture and live connections",
                &self.targets.source,
                wgpu::Color {
                    r: 48.0 / 255.0,
                    g: 48.0 / 255.0,
                    b: 48.0 / 255.0,
                    a: 1.0,
                },
            )
            .forget_lifetime();
            self.renderer.render(&mut pass, &jobs, &screen);
        }
        let region = Region {
            origin: [0, 0],
            size: self.targets.size,
            scale: Scale::new(screen.pixels_per_point),
        };
        let request = BlurRequest {
            source_region: region,
            target_rect: region,
            blur_radius: BlurRadius::new(CSS_BLUR_SIGMA * 3.0),
            tint: Tint::from_srgb_unmultiplied([0, 0, 0, 0]),
            corner_radius: CornerRadius::new(0.0),
            presence: Presence::FULL,
        };
        let source = SourceView {
            view: self.targets.source.clone(),
            size: self.targets.size,
            color_space: SourceColorSpace::GammaSrgb,
        };
        // The backend composites with Load, so initialize its attachment first.
        drop(begin_pass(
            encoder,
            "glass clear blur target",
            &self.targets.blurred,
            wgpu::Color::TRANSPARENT,
        ));
        match self.blur.prepare(device, queue, &source, FORMAT, &request) {
            Ok(Some(prepared)) => {
                if let Err(error) = self.blur.record(encoder, &self.targets.blurred, prepared) {
                    tracing::warn!("Background blur failed: {error}");
                }
            }
            Ok(None) => {}
            Err(error) => tracing::warn!("Background blur unavailable: {error}"),
        }
        let mut pass = begin_pass(
            encoder,
            "glass saturation",
            &self.targets.filtered,
            wgpu::Color::TRANSPARENT,
        );
        pass.set_pipeline(&self.saturation_pipeline);
        pass.set_bind_group(0, &self.targets.saturation_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

impl Targets {
    fn new(
        device: &wgpu::Device,
        size: [u32; 2],
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
    ) -> Self {
        let view = |label| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let source = view("glass background");
        let blurred = view("glass blurred background");
        let filtered = view("glass saturated background");
        let saturation_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glass saturation bind"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&blurred),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Self {
            size,
            source,
            blurred,
            filtered,
            saturation_bind,
        }
    }
}

fn begin_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    clear: wgpu::Color,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

#[cfg(test)]
#[path = "backdrop_tests.rs"]
mod tests;
