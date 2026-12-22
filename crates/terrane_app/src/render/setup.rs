//! Building the GPU: the adapter and device, the surface, the buffers and shadow map, and every pipeline.
//! Runs once per window (and again only if the window is rebuilt).
use super::shadow::SHADOW_SIZE;
use super::{make_depth, make_pipeline, Globals, Gpu, DEPTH_FORMAT};
use crate::mesh::Vertex;
use crate::{gpu_cull, gpu_time, pacing, pool, startup, water};
use std::sync::{Arc, Mutex};
use terrane_ui::glass::Glass;
use winit::window::Window;

/// The graphics instance being made since launch (see `start_instance`).
static INSTANCE: Mutex<Option<std::thread::JoinHandle<wgpu::Instance>>> = Mutex::new(None);

fn make_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle())
}

/// Starts loading the graphics drivers (the wgpu instance) on a thread, so it overlaps the settings, the world plan and
/// the window. `TERRANE_PIPE_OVERLAP=0` leaves it to `Gpu::new`, as before.
pub(crate) fn start_instance() {
    if std::env::var("TERRANE_PIPE_OVERLAP").as_deref() != Ok("0") {
        if let Ok(mut job) = INSTANCE.lock() {
            *job = Some(std::thread::spawn(make_instance));
        }
    }
}

fn take_instance() -> wgpu::Instance {
    let job = INSTANCE.lock().ok().and_then(|mut job| job.take());
    job.and_then(|job| job.join().ok())
        .unwrap_or_else(make_instance)
}

impl Gpu {
    pub(crate) async fn new(window: Arc<Window>, capture: bool) -> Gpu {
        // The sprite library is meshed while the adapter, device and shaders are set up (see below).
        let lib_job = std::thread::spawn(orvale_core::sprites::world_library);
        let size = window.inner_size();
        let instance = take_instance();
        startup::mark("instance");
        let surface = instance
            .create_surface(window.clone())
            .expect("Orvale could not create a window surface for the GPU. Update the graphics driver and try again.");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("No graphics adapter found. Orvale needs a GPU with Vulkan, Direct3D 12 or Metal, and an up-to-date driver.");
        startup::mark("adapter");
        startup::set_backend(&format!("{:?}", adapter.get_info().backend));
        startup::set_adapter(&adapter.get_info().name);
        // Multi-draw is an optional feature. Ask for it only where the culler will use it.
        let cull_mode = gpu_cull::Mode::from_env();
        // Indirect draws also need a non-zero first instance, which carries the level of detail.
        // wgpu 30 dropped Features::MULTI_DRAW_INDIRECT: multi_draw_indirect is now gated by the
        // INDIRECT_EXECUTION downlevel flag, so that flag decides instead.
        let indirect = !crate::gpu_ab::no_indirect()
            && adapter
                .get_downlevel_capabilities()
                .flags
                .contains(wgpu::DownlevelFlags::INDIRECT_EXECUTION)
            && adapter
                .features()
                .contains(wgpu::Features::INDIRECT_FIRST_INSTANCE);
        let gpu_cull = gpu_cull::use_gpu(cull_mode, indirect, adapter.get_info().backend);
        if crate::leaf_index::enabled() {
            eprintln!(
                "indexed leaf quads on: {} draw path",
                if gpu_cull { "GPU culler" } else { "CPU" }
            );
        }
        let timing =
            gpu_time::enabled(adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY));
        let mut features = if gpu_cull {
            wgpu::Features::INDIRECT_FIRST_INSTANCE
        } else {
            wgpu::Features::empty()
        };
        if timing {
            features |= wgpu::Features::TIMESTAMP_QUERY;
            // Stamps inside the main pass split it into terrain, leaves, props and sky. Not on every adapter.
            features |= adapter.features() & wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES;
        }
        // `TERRANE_PIPE_CACHE=<file>`: keep the driver's compiled pipelines between launches, to time what that saves.
        // Only Vulkan has it in wgpu 30; elsewhere the feature is not offered and nothing changes.
        let cache_file = std::env::var_os("TERRANE_PIPE_CACHE")
            .filter(|_| adapter.features().contains(wgpu::Features::PIPELINE_CACHE));
        if cache_file.is_some() {
            features |= wgpu::Features::PIPELINE_CACHE;
        }
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_features: features,
                    memory_hints: if crate::gpu_ab::memory_usage_hint() {
                        wgpu::MemoryHints::MemoryUsage
                    } else {
                        Default::default()
                    },
                    ..Default::default()
                },
            )
            .await
            .expect("The GPU refused Orvale's device request. Update the graphics driver and try again.");
        startup::mark("device");
        super::set_pipe_cache(cache_file.as_ref().map(|path| {
            let data = std::fs::read(path).ok();
            // Safety: the data only ever comes from `get_data` below, and `fallback` starts empty if the driver or
            // wgpu will not take it.
            unsafe {
                device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
                    label: Some("launch"),
                    data: data.as_deref(),
                    fallback: true,
                })
            }
        }));
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("This window's surface does not support a format Orvale can draw to. Update the graphics driver, or try another display.");
        // Colors are authored as final screen values, so pick a format that does not re-encode them.
        let caps = surface.get_capabilities(&adapter);
        // Capture mode copies each frame out of the surface, and the glass menu copies it to blur it.
        let can_copy = caps.usages.contains(wgpu::TextureUsages::COPY_SRC);
        if capture {
            assert!(can_copy, "this surface cannot be read back for capture");
        }
        if can_copy {
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        if let Some(f) = caps.formats.iter().copied().find(|f| !f.is_srgb()) {
            config.format = f;
        }
        // Vsync on by default: each frame waits for the monitor's refresh, so nothing tears.
        config.present_mode = pacing::present_mode(true, &caps.present_modes);
        if let Some(n) = crate::gpu_ab::frame_latency() {
            config.desired_maximum_frame_latency = n;
        }
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("terrane"),
            source: wgpu::ShaderSource::Wgsl(
                crate::with_atmosphere!("../shader.wgsl", "../rain.wgsl").into(),
            ),
        });
        startup::mark("shader");
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        // Shadow map: the scene's depth as seen from the sun.
        let shadow_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("shadow"),
                size: wgpu::Extent3d {
                    width: SHADOW_SIZE,
                    height: SHADOW_SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
                // The block art table (shader.wgsl `art`): the vertex stage reads a block's base colour, the
                // fragment stage its pattern.
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let art = crate::block_art::upload(&device, orvale_core::block_art::table());
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: art.as_entire_binding(),
                },
            ],
        });
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout), Some(&shadow_layout)],
            immediate_size: 0,
        });
        // The chunk pipelines also read the fringe table of their page (group 2, see `pool::Page`).
        let fringe_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("chunk fringe"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let chunk_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout), Some(&shadow_layout), Some(&fringe_layout)],
            immediate_size: 0,
        });
        let targets = [Some(wgpu::ColorTargetState {
            format: config.format,
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attributes,
        };
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_shadow"),
                buffers: &[Some(vertex_layout.clone())],
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        startup::mark("shadow_pipe");
        // The sprite library was meshed on its own thread from the top of `new`. Every pipeline and layer below is
        // its own driver compile, and `Device` is `Sync`, so they are built side by side on scoped threads. Each
        // result is joined before anything uses it, so the frame never sees a half-built object.
        let lib = lib_job.join().expect("sprite library thread");
        startup::mark("library");
        let blend_targets = [Some(wgpu::ColorTargetState {
            format: config.format,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        // Target outline and crack lines: line lists, one flat colour each. Position only, no vertex colour.
        let outline_attrs = wgpu::vertex_attr_array![0 => Float32x3];
        let line_pipeline = |label: &str, fragment: &str, topology: wgpu::PrimitiveTopology| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_outline"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &outline_attrs,
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: super::pipe_cache().as_ref(),
            })
        };
        let depth = make_depth(&device, &config);
        // The screen passes and the two UI painters. They need no pipeline above, so they are built on one more thread
        // beside those compiles. `TERRANE_PIPE_OVERLAP=0` builds them afterwards, as before.
        let screen_passes = || {
            let godrays = crate::godrays::Pass::new(
                &device,
                config.format,
                &layout,
                &std::env::var("TERRANE_GODRAYS").unwrap_or_default(),
                crate::godrays::half_for(
                    &std::env::var("TERRANE_GODRAYS_HALF").unwrap_or_default(),
                ),
                crate::godrays::cover_for(
                    &std::env::var("TERRANE_GODRAYS_COVER").unwrap_or_else(|_| "1".into()),
                ),
                crate::godrays::v2_for(std::env::var("TERRANE_GODRAYS_V2").ok().as_deref()),
            );
            // Bloom and the colour grade (post.rs): needs the frame to be copyable, like the glass menus.
            let mut post = crate::post::Pass::new(&device, config.format, &layout, can_copy);
            if let Some(p) = post.as_mut() {
                p.resize(&device, config.width, config.height);
            }
            let sky_half = crate::sky_half::enabled_for(
                &std::env::var("TERRANE_SKY_HALF").unwrap_or_default(),
            )
            .then(|| {
                crate::sky_half::Pass::new(
                    &device,
                    config.format,
                    &layout,
                    &depth,
                    config.width,
                    config.height,
                )
            });
            let cloud_cache = crate::cloud_cache::config_for(
                &std::env::var("TERRANE_CLOUD_CACHE").unwrap_or_default(),
            )
            .map(|(size, per_frame)| {
                crate::cloud_cache::Cache::new(&device, &layout, &targets, size, per_frame)
            });
            let culler = gpu_cull.then(|| gpu_cull::Culler::new(&device));
            let painter = terrane_ui::Ui::renderer(&device, config.format);
            let under = terrane_ui::Under::new(&device, config.format);
            let glass = Glass::new(&device, config.format);
            let ring = super::ring::Reveal::new(&device, config.format, can_copy);
            startup::mark("screen_passes");
            (
                godrays,
                post,
                sky_half,
                cloud_cache,
                culler,
                painter,
                under,
                glass,
                ring,
            )
        };
        let overlap = std::env::var("TERRANE_PIPE_OVERLAP").as_deref() != Ok("0");
        let (
            world_pipeline,
            leaf_pipeline,
            sky_pipeline,
            snow_pipeline,
            outline,
            outline_halo,
            crack,
            mut water,
            actors,
            mut props,
            mut sea_props,
            screen,
        ) = std::thread::scope(|s| {
            let screen = overlap.then(|| s.spawn(&screen_passes));
            let world = s.spawn(|| {
                let p = make_pipeline(
                    &device,
                    &chunk_layout,
                    &shader,
                    &targets,
                    "world",
                    "vs_main",
                    "fs_main",
                    std::slice::from_ref(&vertex_layout),
                    true,
                    wgpu::CompareFunction::Less,
                    // Back faces are culled. Every solid face is wound to face out (see mesh.rs), so a back face is
                    // never a real surface; before this, back faces drew over the water as a flat grey ceiling.
                    Some(wgpu::Face::Back),
                );
                startup::mark("world_pipe");
                p
            });
            let leaf = s.spawn(|| {
                let p = make_pipeline(
                    &device,
                    &chunk_layout,
                    &shader,
                    &targets,
                    "leaf",
                    "vs_main",
                    "fs_leaf",
                    std::slice::from_ref(&vertex_layout),
                    true,
                    wgpu::CompareFunction::Less,
                    None,
                );
                startup::mark("leaf_pipe");
                p
            });
            let sky = s.spawn(|| {
                let p = make_pipeline(
                    &device,
                    &pipeline_layout,
                    &shader,
                    &targets,
                    "sky",
                    "vs_sky",
                    "fs_sky",
                    &[],
                    false,
                    // Drawn after the opaque world at the far plane, so only pixels that show sky pay for it.
                    wgpu::CompareFunction::LessEqual,
                    None,
                );
                startup::mark("sky_pipe");
                p
            });
            let snow = s.spawn(|| {
                let p = make_pipeline(
                    &device,
                    &pipeline_layout,
                    &shader,
                    &blend_targets,
                    "weather",
                    "vs_rain",
                    "fs_rain",
                    &[],
                    false,
                    // The world in front hides the rain behind it; the rain writes no depth.
                    wgpu::CompareFunction::LessEqual,
                    None,
                );
                startup::mark("snow_pipe");
                p
            });
            let outline = s.spawn(|| {
                let p = line_pipeline(
                    "outline",
                    "fs_outline",
                    wgpu::PrimitiveTopology::TriangleList,
                );
                startup::mark("outline_pipe");
                p
            });
            let outline_halo = s.spawn(|| {
                line_pipeline(
                    "outline_halo",
                    "fs_outline_halo",
                    wgpu::PrimitiveTopology::TriangleList,
                )
            });
            let crack = s.spawn(|| {
                let p = line_pipeline("crack", "fs_crack", wgpu::PrimitiveTopology::LineList);
                startup::mark("crack_pipe");
                p
            });
            let props = s.spawn(|| {
                let layer = terrane_props::PropLayer::new(
                    &device,
                    config.format,
                    DEPTH_FORMAT,
                    &lib,
                    include_str!("../atmosphere.wgsl"),
                    std::mem::size_of::<Globals>(),
                    &shadow_layout,
                );
                startup::mark("props");
                layer
            });
            let sea_props = s.spawn(|| {
                let layer = terrane_props::PropLayer::new(
                    &device,
                    config.format,
                    DEPTH_FORMAT,
                    &lib,
                    include_str!("../atmosphere.wgsl"),
                    std::mem::size_of::<Globals>(),
                    &shadow_layout,
                );
                startup::mark("sea_props");
                layer
            });
            let water = s.spawn(|| {
                let renderer = water::Renderer::new(
                    &device,
                    config.format,
                    &layout,
                    &shadow_layout,
                    water::high_for(
                        &std::env::var("TERRANE_WATER").unwrap_or_default(),
                        can_copy,
                    ),
                    water::shafts_for(&std::env::var("TERRANE_WATER_SHAFTS").unwrap_or_default()),
                );
                startup::mark("water");
                renderer
            });
            let actors = s.spawn(|| {
                let renderer = crate::actor::Renderer::new(
                    &device,
                    config.format,
                    &pipeline_layout,
                    [&layout, &shadow_layout],
                    DEPTH_FORMAT,
                );
                startup::mark("actors");
                renderer
            });
            (
                world.join().expect("world pipeline thread"),
                leaf.join().expect("leaf pipeline thread"),
                sky.join().expect("sky pipeline thread"),
                snow.join().expect("snow pipeline thread"),
                outline.join().expect("outline pipeline thread"),
                outline_halo.join().expect("outline halo pipeline thread"),
                crack.join().expect("crack pipeline thread"),
                water.join().expect("water thread"),
                actors.join().expect("actor thread"),
                props.join().expect("prop layer thread"),
                sea_props.join().expect("sea prop layer thread"),
                screen.map(|t| t.join().expect("screen pass thread")),
            )
        });
        let outline_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("outline"),
            // Six vertices of 12 bytes per edge, for the halo and for the line.
            size: (super::OUTLINE_VERTS * 12) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // 16 segments on each of 6 faces, two points each.
        let crack_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("crack"),
            size: 6 * 16 * 2 * 12,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        startup::mark("pipelines");
        if let Some((path, data)) = cache_file.zip(super::pipe_cache().and_then(|c| c.get_data())) {
            if let Err(e) = std::fs::write(&path, data) {
                eprintln!("TERRANE_PIPE_CACHE: not saved: {e}");
            }
        }
        let (sway, seasonal) = (
            orvale_core::sprites::world_sway(),
            orvale_core::sprites::world_seasonal(),
        );
        let heavy = orvale_core::sprites::world_heavy();
        let traits: Vec<terrane_props::PropTraits> = sway
            .iter()
            .zip(&seasonal)
            .zip(&heavy)
            .map(|((&sway, &seasonal), &heavy)| terrane_props::PropTraits {
                sway,
                seasonal,
                heavy,
            })
            .collect();
        props.set_traits(&traits);
        sea_props.set_traits(&traits);
        water.resize(&device, &depth, config.width, config.height);
        let (mut godrays, post, sky_half, cloud_cache, culler, painter, under, glass, ring) =
            match screen {
                Some(built) => built,
                None => screen_passes(),
            };
        godrays.set_depth(&device, &depth, config.width, config.height);
        // The input half is joined to its painter here: egui_winit's state is not `Send` on macOS.
        let ui = terrane_ui::Ui::with_renderer(&window, &device, painter);
        let timer = timing.then(|| gpu_time::GpuTimer::new(&device, &queue));
        startup::mark("ui");
        Gpu {
            actors,
            window,
            surface,
            device,
            queue,
            config,
            depth,
            godrays,
            post,
            sky_half,
            cloud_cache,
            world_pipeline,
            leaf_pipeline,
            sky_pipeline,
            snow_pipeline,
            weather_falling: false,
            globals,
            bind,
            shadow_view,
            shadow_bind,
            shadow_pipeline,
            pool: pool::Pool::configured(fringe_layout.clone(), crate::block_art::blend_enabled()),
            culler,
            cpu_draw: false,
            cull_mode,
            calls: 0,
            timer,
            waits: [0.0; 3],
            spans: [0.0; crate::frame_stats::SPANS],
            present_modes: caps.present_modes,
            props,
            sea_props,
            water,
            ui,
            under,
            glass,
            glass_ok: can_copy,
            ring,
            shadow_key: None,
            shadow_dirty: true,
            shadow_near_only: false,
            shadow_light: None,
            rings: [[0.0; 4]; super::RING_SLOTS * 2],
            outline,
            outline_halo,
            outline_buf,
            outline_edges: Vec::new(),
            outline_count: 0,
            outline_halo_count: 0,
            outline_block: None,
            outline_other: None,
            crack,
            crack_buf,
            crack_count: 0,
            clock: 0.0,
        }
    }
}
