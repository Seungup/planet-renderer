pub mod line_pipeline;
pub mod point_pipeline;

use line_pipeline::LinePipeline;
use point_pipeline::{PointInstance, PointPipeline};

use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, OffscreenCanvas};
use wgpu::util::DeviceExt;

use crate::projection::{ProjectionManager, ProjectionType};

const TRANSITION_DURATION_MS: f64 = 400.0;
const ROTATION_SENSITIVITY: f64 = 2.5;
const MIN_ZOOM: f64 = 50.0;
const MAX_ZOOM: f64 = 1_000_000.0;

/// wgpu state for rendering
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    rotation_matrix: [f32; 16], // 0-64 bytes
    scale: f32,                 // 64-68
    proj_a: f32,                // 68-72
    proj_b: f32,                // 72-76
    proj_c: f32,                // 76-80
    blend_ab: f32,              // 80-84
    blend_abc: f32,             // 84-88
    resolution: [f32; 2],       // 88-96
    center: [f32; 2],           // 96-104
    tilt: f32,                  // 104-108
    flags: f32,                 // 108-112. Bitmask: 1.0 = Cylindrical
}

#[derive(Debug)]
struct WgpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,
    render_pipeline_depth_only: wgpu::RenderPipeline, // New pipeline for invisible background
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    msaa_texture_view: wgpu::TextureView,
    depth_texture_view: wgpu::TextureView,
    background_vertex_buffer: wgpu::Buffer,
    // background_index_buffer removed
    background_vertex_count: u32,
}

/// Main planet renderer using wgpu
#[wasm_bindgen]
pub struct PlanetRenderer {
    wgpu_state: Option<WgpuState>,
    projection_manager: ProjectionManager,

    // Layout
    width: u32,
    height: u32,

    // Camera
    lat: f64,
    lon: f64,
    zoom: f64,  // Logarithmic (0-22)
    scale: f64, // Derived from zoom (cached)
    transform: glam::DMat4,
    roll: f64,
    tilt: f64,
    orientation: glam::DQuat, // Direct quaternion orientation for smooth pole crossing
    show_background: bool,
    point_pipeline: Option<PointPipeline>,
    line_pipeline: Option<LinePipeline>,
    points: Vec<PointInstance>,
    line_vertices: Vec<crate::renderer::line_pipeline::LineVertex>,
    bounds: Option<[f64; 4]>, // [min_lat, max_lat, min_lon, max_lon]
}

#[wasm_bindgen]
impl PlanetRenderer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let width = 800;
        let height = 600;
        let zoom = 1.0;
        let scale = Self::zoom_to_scale(zoom);

        Self {
            wgpu_state: None,
            projection_manager: ProjectionManager::new(ProjectionType::Orthographic),
            width,
            height,
            lat: 0.0,
            lon: 0.0,
            zoom,
            scale,
            transform: glam::DMat4::IDENTITY,
            roll: 0.0,
            tilt: 0.0,
            orientation: glam::DQuat::IDENTITY,
            bounds: None,
            point_pipeline: None,
            line_pipeline: None,
            points: Vec::new(),
            line_vertices: Vec::new(),
            show_background: true,
        }
    }

    fn zoom_to_scale(zoom: f64) -> f64 {
        // Base scale at zoom 0 is ~50.0 (fit world)
        // Scale doubles every zoom level
        MIN_ZOOM * 2.0_f64.powf(zoom)
    }

    fn scale_to_zoom(scale: f64) -> f64 {
        (scale / MIN_ZOOM).log2().max(0.0)
    }

    pub fn set_zoom(&mut self, zoom: f64) {
        self.zoom = zoom.clamp(0.0, 22.0);
        self.scale = Self::zoom_to_scale(self.zoom);
        // self.update_transform(); // This method is not yet defined, so commenting out for now.
    }

    /// Initialize the renderer with an OffscreenCanvas
    #[wasm_bindgen]
    pub async fn init(&mut self, canvas: OffscreenCanvas) -> Result<(), JsValue> {
        self.width = canvas.width();
        self.height = canvas.height();
        self.scale = (self.width.min(self.height) as f64) * 0.4;

        #[cfg(target_arch = "wasm32")]
        {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends: wgpu::Backends::BROWSER_WEBGPU,
                ..Default::default()
            });
            let surface_target = wgpu::SurfaceTarget::OffscreenCanvas(canvas);
            let surface = instance
                .create_surface(surface_target)
                .map_err(|e| JsValue::from_str(&format!("Failed to create surface: {:?}", e)))?;
            self.finish_init(instance, surface).await
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = canvas;
            Err(JsValue::from_str(
                "OffscreenCanvas is only supported on WASM",
            ))
        }
    }

    /// Initialize the renderer with an HtmlCanvasElement
    #[wasm_bindgen]
    pub async fn init_with_canvas(&mut self, canvas: HtmlCanvasElement) -> Result<(), JsValue> {
        self.width = canvas.width();
        self.height = canvas.height();
        self.scale = (self.width.min(self.height) as f64) * 0.4;

        #[cfg(target_arch = "wasm32")]
        {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends: wgpu::Backends::BROWSER_WEBGPU,
                ..Default::default()
            });
            let surface_target = wgpu::SurfaceTarget::Canvas(canvas);
            let surface = instance
                .create_surface(surface_target)
                .map_err(|e| JsValue::from_str(&format!("Failed to create surface: {:?}", e)))?;
            self.finish_init(instance, surface).await
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = canvas;
            Err(JsValue::from_str("Canvas is only supported on WASM"))
        }
    }

    /// Get list of available projections dynamically
    #[wasm_bindgen]
    pub fn get_projections(&self) -> JsValue {
        let projs = crate::projection::catalog::get_available_projections();
        serde_wasm_bindgen::to_value(&projs).unwrap()
    }

    #[cfg(target_arch = "wasm32")]
    async fn finish_init(
        &mut self,
        instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
    ) -> Result<(), JsValue> {
        // Request adapter
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .map_err(|_| JsValue::from_str("Failed to get adapter"))?;

        crate::console_log!("Adapter: {:?}", adapter.get_info().name);

        // Request device with default settings
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor::default(),
                // trace_path removed
            )
            .await
            .map_err(|e| JsValue::from_str(&format!("Failed to get device: {:?}", e)))?;

        // Configure surface
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: self.width,
            height: self.height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        surface.configure(&device, &surface_config);

        // Create MSAA texture for antialiasing (4x sampling)
        let msaa_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("MSAA Texture"),
            size: wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 4,
            dimension: wgpu::TextureDimension::D2,
            format: surface_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let msaa_texture_view = msaa_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Create Depth Texture
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 4, // Match MSAA count
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_texture_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Create Uniform Buffer
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Uniform Buffer"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let uniform_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Uniform Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Uniform Bind Group"),
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        // Create shader module

        // Create shader module
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Globe Shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../shaders/generated/background.wgsl").into(),
            ),
        });

        // Create render pipeline
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Pipeline Layout"),
            bind_group_layouts: &[&uniform_bind_group_layout],
            immediate_size: 0,
        });

        // Generate Background Sphere Mesh (Triangle List with Neighbors)
        let bg_verts = crate::geometry::sphere::generate_triangle_sphere_mesh(256);

        let background_vertex_buffer =
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Background Vertex Buffer"),
                contents: bytemuck::cast_slice(&bg_verts),
                usage: wgpu::BufferUsages::VERTEX,
            });

        // No index buffer needed for triangle list
        let background_vertex_count = bg_verts.len() as u32;

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Globe Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<crate::geometry::sphere::TriangleVertex>()
                        as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        // position
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        // p2
                        wgpu::VertexAttribute {
                            offset: 8,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        // p3
                        wgpu::VertexAttribute {
                            offset: 16,
                            shader_location: 2,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2, // Push background back by 2 units
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            multisample: wgpu::MultisampleState {
                count: 4,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        // Create Depth-Only Pipeline (for when show_background is false)
        // This is identical to the main pipeline but with ColorWrites::NONE
        let render_pipeline_depth_only =
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Globe Depth Only Pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<crate::geometry::sphere::TriangleVertex>()
                            as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            // position
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 0,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                            // p2
                            wgpu::VertexAttribute {
                                offset: 8,
                                shader_location: 1,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                            // p3
                            wgpu::VertexAttribute {
                                offset: 16,
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                        ],
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: surface_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::empty(), // NO COLOR WRITE
                    })],
                    compilation_options: Default::default(),
                }),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState {
                        constant: 2, // Must match the main pipeline to prevent Z-fighting artifacts
                        slope_scale: 2.0,
                        clamp: 0.0,
                    },
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None, // Disable culling
                    ..Default::default()
                },
                multisample: wgpu::MultisampleState {
                    count: 4,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            });

        self.wgpu_state = Some(WgpuState {
            device: device.clone(),
            queue,
            surface,
            surface_config,
            render_pipeline,
            render_pipeline_depth_only,
            uniform_buffer,
            uniform_bind_group,
            msaa_texture_view,
            depth_texture_view,
            background_vertex_buffer,
            background_vertex_count,
        });

        self.point_pipeline = Some(PointPipeline::new(
            &device,
            surface_format,
            wgpu::TextureFormat::Depth32Float,
            &uniform_bind_group_layout,
        ));
        self.line_pipeline = Some(LinePipeline::new(
            &device,
            surface_format,
            wgpu::TextureFormat::Depth32Float,
            &uniform_bind_group_layout,
        ));

        crate::console_log!(
            "PlanetRenderer initialized with wgpu: {}x{}",
            self.width,
            self.height
        );

        Ok(())
    }

    /// Update the renderer state (animations, etc.)
    #[wasm_bindgen]
    pub fn update(&mut self, dt: f64) {
        self.projection_manager.update(dt);
    }

    /// Render a frame
    #[wasm_bindgen]
    pub fn render(&mut self) -> Result<(), JsValue> {
        let state = self
            .wgpu_state
            .as_ref()
            .ok_or_else(|| JsValue::from_str("Renderer not initialized"))?;

        // Update uniforms
        let (proj_a, proj_b, blend_ab, proj_c, blend_abc) =
            self.projection_manager.get_render_state();

        // Log every 100 frames to avoid spam
        static mut FRAME_COUNT: u32 = 0;
        unsafe {
            FRAME_COUNT += 1;
            if FRAME_COUNT % 100 == 0 {
                crate::console_log!(
                    "[Renderer] render: proj_a={:.2}, proj_b={:.2}, blend_ab={:.2}, proj_c={:.2}, blend_abc={:.2}, scale={:.2}",
                    proj_a,
                    proj_b,
                    blend_ab,
                    proj_c,
                    blend_abc,
                    self.scale
                );
            }
        }

        let uniforms = Uniforms {
            rotation_matrix: self.transform.as_mat4().to_cols_array(),
            scale: self.scale as f32,
            proj_a,
            proj_b,
            blend_ab,
            proj_c,
            blend_abc,
            resolution: [self.width as f32, self.height as f32],
            center: [self.lon as f32, self.lat as f32],
            tilt: self.tilt as f32,
            flags: if self.projection_manager.target().is_cylindrical() {
                1.0
            } else {
                0.0
            },
        };

        state
            .queue
            .write_buffer(&state.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));

        let output = state
            .surface
            .get_current_texture()
            .map_err(|e| JsValue::from_str(&format!("Surface error: {:?}", e)))?;

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = state
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &state.msaa_texture_view, // Render to MSAA texture
                    resolve_target: Some(&view),    // Resolve to surface
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0, // Black background
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &state.depth_texture_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            // Draw Background (Always draw to ensure depth occlusion)
            // If show_background is true, we use the normal pipeline (Color + Depth).
            // If show_background is false, we use the depth-only pipeline (Depth Only).

            let pipeline = if self.show_background {
                &state.render_pipeline
            } else {
                &state.render_pipeline_depth_only
            };

            render_pass.set_pipeline(pipeline);
            render_pass.set_bind_group(0, &state.uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, state.background_vertex_buffer.slice(..));
            // No index buffer
            render_pass.draw(0..state.background_vertex_count, 0..1);

            if let Some(point_pipeline) = &self.point_pipeline {
                point_pipeline.render(&mut render_pass, &state.uniform_bind_group);
            }

            if let Some(line_pipeline) = &self.line_pipeline {
                line_pipeline.render(&mut render_pass, &state.uniform_bind_group);
            }
        }

        state.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    /// Set projection type
    #[wasm_bindgen]
    pub fn set_projection(&mut self, projection: &str) {
        crate::console_log!("[Renderer] set_projection: {}", projection);
        let proj_type = match projection {
            "orthographic" => ProjectionType::Orthographic,
            "mercator" => ProjectionType::Mercator,
            "stereographic" => ProjectionType::Stereographic,
            "equal_earth" => ProjectionType::EqualEarth,
            "winkel_tripel" => ProjectionType::WinkelTripel,
            "miller" => ProjectionType::Miller,
            "mollweide" => ProjectionType::Mollweide,
            "sinusoidal" => ProjectionType::Sinusoidal,
            "equirectangular" => ProjectionType::Equirectangular,
            "gall_peters" => ProjectionType::GallPeters,
            "eckert_iv" => ProjectionType::EckertIV,
            "robinson" => ProjectionType::Robinson,
            "aitoff" => ProjectionType::Aitoff,
            "hammer" => ProjectionType::Hammer,
            "kavrayskiy_vii" => ProjectionType::KavrayskiyVII,
            "wagner_vi" => ProjectionType::WagnerVI,
            "bonne" => ProjectionType::Bonne,
            _ => {
                crate::console_log!("[Renderer] Unknown projection: {}", projection);
                return;
            }
        };
        self.projection_manager
            .transition_to(proj_type, TRANSITION_DURATION_MS);
    }

    #[wasm_bindgen]
    pub fn rotate(&mut self, dx: f64, dy: f64) {
        // Pixel-to-radians conversion factor based on current scale ONLY.
        // Increased sensitivity to 2.5x to feel snappier (closer to original feel)
        // while maintaining independence from window width.
        let base_rad_per_pixel = 2.5 / self.scale.max(1.0);

        // Projection-specific sensitivity adjustment (interpolated)
        let adjustment = self.projection_manager.get_sensitivity_adjustment();
        let rad_per_pixel = base_rad_per_pixel * adjustment;

        let flatness = self.projection_manager.get_flatness() as f64;

        // Compensate for view roll: dragging mouse "up" should move the map "up"
        let cos_roll = self.roll.cos();
        let sin_roll = self.roll.sin();
        let world_dx = dx * cos_roll + dy * sin_roll;
        let world_dy = -dx * sin_roll + dy * cos_roll;

        // Update Latitude and Longitude (Panning/Rotation)
        // We allow basically the full range +/- 90 degrees in both 2D and 3D.
        // Clamping to 89.9 degrees (1.569 rad) avoids singularities at the poles.
        let lat_limit = 1.56;

        self.lon += world_dx * rad_per_pixel;
        self.lat = (self.lat + world_dy * rad_per_pixel).clamp(-lat_limit, lat_limit);

        // Normalize longitude to +/- PI
        self.lon = ((self.lon + std::f64::consts::PI) % (2.0 * std::f64::consts::PI))
            - std::f64::consts::PI;
        if self.lon < -std::f64::consts::PI {
            self.lon += 2.0 * std::f64::consts::PI;
        }

        // Synchronize quaternion orientation (Maintains North-up)
        let q_lon = glam::DQuat::from_rotation_y(self.lon);
        let q_lat = glam::DQuat::from_rotation_x(self.lat);
        self.orientation = q_lat * q_lon;

        // Guided Interaction: Level the view (Roll/Tilt) when moving toward flat maps
        // We do NOT restrict PANNING (lat/lon), only the camera "tilt" relative to the map.
        if flatness > 0.01 {
            self.roll *= 1.0 - (flatness * 0.1);
            self.tilt *= 1.0 - (flatness * 0.1);
        }

        self.update_transform();
    }

    /// Rotate the view (Pitch and Heading) - Cesium/Mapbox style
    #[wasm_bindgen]
    pub fn rotate_view(&mut self, dx: f64, dy: f64) {
        // Base sensitivity: radians per pixel based on scale
        let base_rad_per_pixel = 2.5 / self.scale.max(1.0);

        // Projection-specific adjustment (interpolated during transition)
        let adjustment = self.projection_manager.get_sensitivity_adjustment();

        let rad_per_pixel = base_rad_per_pixel * adjustment;

        // dx changes heading (roll)
        self.roll += dx * rad_per_pixel;

        // dy changes tilt (pitch)
        // Clamp tilt to prevent going underground or upside down
        self.tilt = (self.tilt + dy * rad_per_pixel).max(0.0).min(1.2); // ~70 degrees max tilt

        let q_roll = glam::DQuat::from_rotation_z(self.roll);
        let q_tilt = glam::DQuat::from_rotation_x(-self.tilt);
        let view_adjust = q_tilt * q_roll;

        self.transform = glam::DMat4::from_quat(view_adjust * self.orientation);
    }

    #[wasm_bindgen]
    pub fn rotate_roll(&mut self, dr: f64) {
        let sensitivity = 1.0 / self.scale.max(1.0);
        self.roll += dr * sensitivity;

        let q_roll = glam::DQuat::from_rotation_z(self.roll);
        let q_tilt = glam::DQuat::from_rotation_x(-self.tilt);
        let view_adjust = q_tilt * q_roll;

        self.transform = glam::DMat4::from_quat(view_adjust * self.orientation);
    }

    /// Handle zoom
    #[wasm_bindgen]
    pub fn zoom(&mut self, delta: f64) {
        // Exponential zoom: more natural at all scales
        // delta is typically +/- 100 per wheel notch
        let zoom_speed = 0.001;
        let factor = (-delta * zoom_speed).exp();

        // Practically unlimited: 10 to 1,000,000
        self.scale = (self.scale * factor).max(10.0).min(1_000_000.0);
    }

    pub fn get_tilt(&self) -> f64 {
        self.tilt
    }

    pub fn set_show_background(&mut self, show: bool) {
        self.show_background = show;
    }

    /// Programmatically set the camera view (for scenarios)
    #[wasm_bindgen]
    pub fn set_view(&mut self, lat_deg: f64, lon_deg: f64, scale: f64) {
        self.lat = lat_deg.to_radians();
        self.lon = lon_deg.to_radians();
        self.scale = scale.clamp(10.0, 1_000_000.0);

        // Reset view roll/tilt to 0 for scenarios
        self.roll = 0.0;
        self.tilt = 0.0;

        let q_lon = glam::DQuat::from_rotation_y(self.lon);
        let q_lat = glam::DQuat::from_rotation_x(self.lat);
        self.orientation = q_lat * q_lon;

        self.update_transform();
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        // Preserve relative scale (zoom level)
        let old_min_dim = (self.width.min(self.height) as f64).max(1.0);
        let new_min_dim = (width.min(height) as f64).max(1.0);
        let zoom_ratio = self.scale / (old_min_dim * 0.4);

        self.width = width;
        self.height = height;

        // If we were at default zoom (ratio ~ 1.0), this keeps it at default for new size.
        // If we were zoomed in (ratio > 1.0), this keeps us zoomed in relative to new size.
        self.scale = new_min_dim * 0.4 * zoom_ratio;

        if let Some(state) = &mut self.wgpu_state {
            state.surface_config.width = width;
            state.surface_config.height = height;
            state
                .surface
                .configure(&state.device, &state.surface_config);

            // Recreate MSAA texture with new size
            let msaa_texture = state.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("MSAA Texture"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 4,
                dimension: wgpu::TextureDimension::D2,
                format: state.surface_config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            state.msaa_texture_view =
                msaa_texture.create_view(&wgpu::TextureViewDescriptor::default());

            // Recreate Depth Texture
            let depth_texture = state.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Depth Texture"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 4, // Match MSAA count
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            state.depth_texture_view =
                depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        }
    }

    /// Add a point to the globe
    #[wasm_bindgen]
    pub fn add_point(&mut self, lat: f64, lon: f64, r: f32, g: f32, b: f32) {
        self.update_bounds(lat, lon);
        self.points.push(PointInstance {
            position: [lat as f32, lon as f32],
            color: [r, g, b, 1.0],
        });

        if let Some(state) = &self.wgpu_state {
            if let Some(pipeline) = &mut self.point_pipeline {
                pipeline.update_points(&state.device, &self.points);
            }
        }
    }

    /// Clear all lines from the globe
    #[wasm_bindgen]
    pub fn clear_lines(&mut self) {
        self.line_vertices.clear();
        if let Some(state) = &self.wgpu_state {
            if let Some(pipeline) = &mut self.line_pipeline {
                pipeline.update_lines_raw(&state.device, &self.line_vertices);
            }
        }
    }

    /// Add lines to the globe (flat array of lat,lon pairs)
    #[wasm_bindgen]
    pub fn add_lines(&mut self, coords: &[f32], style: f32) {
        for i in (0..coords.len()).step_by(2) {
            self.update_bounds(coords[i] as f64, coords[i + 1] as f64);
        }

        let point_count = coords.len() / 2;
        if point_count % 2 != 0 {
            crate::console_log!(
                "Warning: add_lines expects even number of points (pairs for segments)"
            );
        }

        for i in (0..point_count).step_by(2) {
            let p1 = [coords[i * 2], coords[i * 2 + 1]];
            let p2 = [coords[(i + 1) * 2], coords[(i + 1) * 2 + 1]];

            // Vertex for P1
            self.line_vertices
                .push(crate::renderer::line_pipeline::LineVertex {
                    position: p1,
                    other: p2,
                    style,
                });
            // Vertex for P2
            self.line_vertices
                .push(crate::renderer::line_pipeline::LineVertex {
                    position: p2,
                    other: p1,
                    style,
                });
        }

        if let Some(state) = &self.wgpu_state {
            if let Some(pipeline) = &mut self.line_pipeline {
                pipeline.update_lines_raw(&state.device, &self.line_vertices);
            }
        }
    }

    fn update_bounds(&mut self, lat: f64, lon: f64) {
        if let Some(b) = &mut self.bounds {
            b[0] = b[0].min(lat);
            b[1] = b[1].max(lat);
            b[2] = b[2].min(lon);
            b[3] = b[3].max(lon);
        } else {
            self.bounds = Some([lat, lat, lon, lon]);
        }
    }

    #[wasm_bindgen]
    pub fn get_bounds(&self) -> Option<Vec<f64>> {
        self.bounds.as_ref().map(|b| b.to_vec())
    }

    #[wasm_bindgen]
    pub fn fit_to_data(&mut self) {
        if let Some([min_lat, max_lat, min_lon, max_lon]) = self.bounds {
            let center_lat = (min_lat + max_lat) / 2.0;
            let center_lon = (min_lon + max_lon) / 2.0;

            // 1. Reset rotation to look at center
            self.lon = -center_lon.to_radians();
            self.lat = center_lat.to_radians();
            self.roll = 0.0;
            self.tilt = 0.0;

            let q_lon = glam::DQuat::from_rotation_y(self.lon);
            let q_lat = glam::DQuat::from_rotation_x(self.lat);
            let q_roll = glam::DQuat::from_rotation_z(self.roll);
            let q_tilt = glam::DQuat::from_rotation_x(-self.tilt);

            let orientation = q_lat * q_lon;
            let view_adjust = q_tilt * q_roll;
            self.transform = glam::DMat4::from_quat(view_adjust * orientation);

            // 2. Adjust scale
            let d_lat = (max_lat - min_lat).abs().max(1.0);
            let d_lon = (max_lon - min_lon).abs().max(1.0);

            // Padding factor (80% of screen)
            let padding = 0.8;

            // Degrees to radians for scale calculation
            let rad_lat = d_lat.to_radians();
            let rad_lon = d_lon.to_radians() * center_lat.to_radians().cos().abs().max(0.1);

            let scale_y = (self.height as f64 * padding) / rad_lat.max(0.01);
            let scale_x = (self.width as f64 * padding) / rad_lon.max(0.01);

            self.scale = scale_x.min(scale_y).max(50.0).min(1_000_000.0);
        }
    }

    #[wasm_bindgen]
    pub fn zoom_in(&mut self) {
        self.set_zoom(self.zoom + 1.0);
    }

    #[wasm_bindgen]
    pub fn zoom_out(&mut self) {
        self.set_zoom(self.zoom - 1.0);
    }

    #[wasm_bindgen]
    pub fn set_zoom_level(&mut self, zoom: f64) {
        self.set_zoom(zoom);
    }

    fn update_transform(&mut self) {
        let q_roll = glam::DQuat::from_rotation_z(self.roll);
        let q_tilt = glam::DQuat::from_rotation_x(-self.tilt);
        let view_adjust = q_tilt * q_roll;

        self.transform = glam::DMat4::from_quat(view_adjust * self.orientation);
    }
}

impl Default for PlanetRenderer {
    fn default() -> Self {
        Self::new()
    }
}
