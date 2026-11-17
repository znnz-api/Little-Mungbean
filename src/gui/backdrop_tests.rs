//! Explicit GPU integration test; regular CI does not require a graphics adapter.
use super::super::GuiAssets;
use super::*;
use resvg::tiny_skia::Pixmap;

#[test]
#[ignore = "requires a GPU; also writes glass previews under target/glass-preview"]
fn gpu_glass_preserves_foreground_and_tracks_scale_and_background() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = runtime
        .block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        .expect("GPU adapter");
    println!("Glass preview adapter: {:?}", adapter.get_info());
    let (device, queue) = runtime
        .block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .expect("GPU device");
    let render = RenderState {
        adapter,
        available_adapters: Vec::new(),
        renderer: Arc::new(egui::mutex::RwLock::new(Renderer::new(
            &device,
            FORMAT,
            RendererOptions::PREDICTABLE,
        ))),
        device,
        queue,
        target_format: FORMAT,
        surface_config: egui_wgpu::SurfaceConfig::LOW_LATENCY,
    };
    let ctx = egui::Context::default();
    super::super::install_fonts(&ctx);
    super::super::configure_style(&ctx);
    initialize(&ctx, Some(&render));
    let assets = GuiAssets::load(&ctx);
    let directory = std::path::Path::new("target/glass-preview");
    std::fs::create_dir_all(directory).unwrap();
    let mut reference: Option<Vec<[u8; 3]>> = None;
    for scale in [1.0, 1.5, 2.0] {
        let first = frame(&ctx, &render, &assets, scale, false, false);
        let next = frame(&ctx, &render, &assets, scale, false, true);
        let pixel = |image: &Pixmap, x: f32, y: f32| {
            image.pixel((x * scale) as u32, (y * scale) as u32).unwrap()
        };
        // Text and icons are painted after the capture: a white foreground marker
        // stays white, and cannot leak into the next frame's filtered background.
        for image in [&first, &next] {
            let white = pixel(image, 202.0, 90.0);
            assert!(white.red() > 250 && white.green() > 250 && white.blue() > 250);
            let values: Vec<_> = (180..240)
                .map(|x| pixel(image, x as f32, 98.0).red())
                .collect();
            let variation = values.iter().max().unwrap() - values.iter().min().unwrap();
            assert!(
                variation < 15,
                "stripes must be blurred at {scale}x: {variation}"
            );
            let glass = pixel(image, 210.0, 98.0);
            assert!(
                glass.red() > 20 && glass.red() < 190,
                "dark tint: {glass:?}"
            );
        }
        // A changed backdrop must be reflected immediately, rather than a stale
        // screenshot or a texture with the wrong viewport/DPI dimensions.
        let old = pixel(&first, 210.0, 98.0);
        let new = pixel(&next, 210.0, 98.0);
        assert!(
            old.red().abs_diff(new.red()) > 12,
            "live background at {scale}x"
        );
        let preview = frame(&ctx, &render, &assets, scale, true, false);
        let colors: Vec<_> = [(250.0, 98.0), (250.0, 142.0), (190.0, 278.0)]
            .into_iter()
            .map(|(x, y)| {
                let color = pixel(&preview, x, y);
                [color.red(), color.green(), color.blue()]
            })
            .collect();
        if let Some(reference) = &reference {
            for (color, expected) in colors.iter().zip(reference) {
                for channel in 0..3 {
                    assert!(
                        color[channel].abs_diff(expected[channel]) <= 4,
                        "consistent blur across DPI at {scale}x: {color:?} vs {expected:?}"
                    );
                }
            }
        } else {
            reference = Some(colors);
        }
        preview
            .save_png(directory.join(format!("glass-{scale}x.png")))
            .unwrap();
    }
}

fn frame(
    ctx: &egui::Context,
    render: &RenderState,
    assets: &GuiAssets,
    scale: f32,
    actual: bool,
    changed: bool,
) -> Pixmap {
    use super::super::*;
    let screen = Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
    );
    let mut input = egui::RawInput {
        screen_rect: Some(screen),
        time: Some(if changed { 1.6 } else { 0.5 }),
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .native_pixels_per_point = Some(scale);
    let output = ctx.run_ui(input, |ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        paint_window_background(ui, screen);
        let header = Rect::from_min_size(
            screen.min,
            egui::vec2(screen.width(), layout::HEADER_HEIGHT),
        );
        render_header(ui, assets, header);
        let content = Rect::from_min_max(
            egui::pos2(0.0, header.bottom() + layout::DIVIDER_HEIGHT),
            egui::pos2(
                screen.right(),
                screen.bottom() - layout::STATUS_HEIGHT - layout::DIVIDER_HEIGHT,
            ),
        );
        let start = shape_count(ui);
        let background = Rect::from_min_max(
            content.min + egui::vec2(0.0, layout::CONTENT_BACKGROUND_MARGIN_TOP),
            content.max,
        );
        if actual {
            paint_content_background(ui, background, background, &assets.background);
        } else {
            for x in (0..380).step_by(4) {
                let color = if (x / 4) % 2 == 0 {
                    Color32::BLACK
                } else if changed {
                    Color32::from_rgb(100, 150, 220)
                } else {
                    Color32::WHITE
                };
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        egui::pos2(x as f32, content.top()),
                        egui::vec2(4.0, content.height()),
                    ),
                    0,
                    color,
                );
            }
        }
        let first = Rect::from_min_size(
            content.min + egui::vec2(15.0, 12.0),
            egui::vec2(350.0, layout::INPUT_ROW_HEIGHT),
        );
        let second = first.translate(egui::vec2(
            0.0,
            layout::INPUT_ROW_HEIGHT + layout::INPUT_ROWS_VERTICAL_GAP,
        ));
        let cascade = Rect::from_center_size(
            egui::pos2(190.0, second.bottom() + layout::CASCADE_FLOW_HEIGHT / 2.0),
            egui::vec2(layout::CASCADE_FLOW_WIDTH, layout::CASCADE_FLOW_HEIGHT),
        );
        let cards = Rect::from_min_size(
            egui::pos2(15.0, cascade.bottom()),
            egui::vec2(350.0, layout::CLIENT_CARDS_BLOCK_HEIGHT),
        );
        paint_input_connection_flow(ui, first, second, true);
        paint_cascade_flow(ui, cascade, cards, [false, true, false, false]);
        prepare_frame(ui, start, assets.background.id());
        render_input_row_at(
            ui,
            first,
            &assets.url,
            &mut "OpenAI".to_owned(),
            "",
            false,
            None,
            None,
            true,
            "Endpoint".into(),
            &assets.convert,
            None,
            egui::Vec2::splat(16.0),
            "Conversion",
            true,
            false,
            &assets.spinner,
        );
        render_input_row_at(
            ui,
            second,
            &assets.key,
            &mut "sk-test-preview-xxxxxxxxxxxxxxxxxxxx".to_owned(),
            "",
            true,
            None,
            None,
            false,
            "API Key".into(),
            &assets.models,
            None,
            egui::Vec2::splat(16.0),
            "Models",
            true,
            false,
            &assets.spinner,
        );
        paint_glass_surface(
            ui,
            cards,
            egui::CornerRadius::same(layout::CLIENT_PANEL_CORNER_RADIUS as u8),
            Color32::from_white_alpha(13),
            secondary_surface_bg_color(),
        );
        for (index, target) in ClientTarget::ALL.into_iter().enumerate() {
            let rect = Rect::from_min_size(
                cards.min
                    + egui::vec2(
                        15.0 + index as f32
                            * (layout::CLIENT_CARD_WIDTH + layout::CLIENT_CARD_HORIZONTAL_GAP),
                        15.0,
                    ),
                egui::vec2(layout::CLIENT_CARD_WIDTH, layout::CLIENT_CARD_HEIGHT),
            );
            render_client_card_at(
                ui,
                rect,
                target,
                index == 1,
                index == 1 || index == 3,
                true,
                index == 1,
                None,
                assets,
            );
        }
        if !actual {
            ui.painter().rect_filled(
                Rect::from_min_max(egui::pos2(198.0, 86.0), egui::pos2(207.0, 94.0)),
                0,
                Color32::WHITE,
            );
        }
    });
    assert!((output.pixels_per_point - scale).abs() < 0.01);
    let jobs = ctx.tessellate(output.shapes, output.pixels_per_point);
    let size = [
        (screen.width() * scale).round() as u32,
        (screen.height() * scale).round() as u32,
    ];
    let target = render.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("glass test output"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let mut encoder = render.device.create_command_encoder(&Default::default());
    {
        let mut renderer = render.renderer.write();
        for (id, delta) in &output.textures_delta.set {
            renderer.update_texture(&render.device, &render.queue, *id, delta);
        }
        let descriptor = ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: scale,
        };
        let callbacks = renderer.update_buffers(
            &render.device,
            &render.queue,
            &mut encoder,
            &jobs,
            &descriptor,
        );
        assert!(callbacks.is_empty());
        let mut pass = begin_pass(
            &mut encoder,
            "glass test final",
            &target.create_view(&Default::default()),
            wgpu::Color::TRANSPARENT,
        )
        .forget_lifetime();
        renderer.render(&mut pass, &jobs, &descriptor);
    }
    let row_bytes = (size[0] * 4).div_ceil(256) * 256;
    let buffer = render.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("glass test readback"),
        size: u64::from(row_bytes) * u64::from(size[1]),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(size[1]),
            },
        },
        target.size(),
    );
    render.queue.submit([encoder.finish()]);
    let (send, receive) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |result| {
        send.send(result).unwrap()
    });
    render
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    receive.recv().unwrap().unwrap();
    let mapped = buffer.get_mapped_range(..);
    let mut bytes = Vec::with_capacity((size[0] * size[1] * 4) as usize);
    for row in mapped.chunks_exact(row_bytes as usize) {
        bytes.extend_from_slice(&row[..size[0] as usize * 4]);
    }
    drop(mapped);
    buffer.unmap();
    for id in &output.textures_delta.free {
        render.renderer.write().free_texture(id);
    }
    Pixmap::from_vec(
        bytes,
        resvg::tiny_skia::IntSize::from_wh(size[0], size[1]).unwrap(),
    )
    .unwrap()
}
