use crate::animation::Pose;
use remains_import::player::sprites::SpriteImage;
use remains_import::player::{ANCHOR, Player, SIZE};
use remains_import::{Grid, Textures};
use remains_sim::Point;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

pub const WEAPON_TEX_SIZE: u32 = 96;
pub const RAIDER_FRAME_SIZE: u32 = 120;
pub const RAIDER_SHEET_COLS: u32 = 24;
pub const RAIDER_SHEET_ROWS: u32 = 6;
pub const RAIDER_SHEET_W: u32 = RAIDER_FRAME_SIZE * RAIDER_SHEET_COLS;
pub const RAIDER_SHEET_H: u32 = RAIDER_FRAME_SIZE * RAIDER_SHEET_ROWS;

pub struct Graphics {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    panel: Vec<String>,
    tiles: wgpu::Buffer,
    params: wgpu::Buffer,
    layer: wgpu::Texture,
    sprite: wgpu::Texture,
    water: wgpu::Texture,
    boxes: wgpu::Texture,
    fog: wgpu::Texture,
    weapon_tex: wgpu::Texture,
    raider_tex: wgpu::Texture,
    ui_tex: wgpu::Texture,
    pub has_weapon_tex: bool,
    pub has_raider_tex: bool,
    pose: Option<(Pose, bool)>,
    pub textured: bool,
    pub rtx: bool,
    pub adapter: String,
}

impl Graphics {
    pub async fn new(window: Arc<Window>, grid: &Grid, label: &str) -> Result<Self, String> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let surface = instance.create_surface(window).map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .ok_or("Не найден совместимый графический адаптер")?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .map_err(|e| e.to_string())?;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("Не удалось настроить поверхность окна")?;
        let caps = surface.get_capabilities(&adapter);
        config.present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else if caps.present_modes.contains(&wgpu::PresentMode::AutoNoVsync) {
            wgpu::PresentMode::AutoNoVsync
        } else {
            wgpu::PresentMode::Fifo
        };
        config.desired_maximum_frame_latency = 1;
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::include_wgsl!("room.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Room preview"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                targets: &[Some(config.format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let tiles = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Room tiles"),
            contents: bytemuck::cast_slice(&crate::hud::scene_data(grid, label)),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        let layer = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Room materials"),
            size: wgpu::Extent3d {
                width: Textures::WIDTH,
                height: Textures::HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let sprite = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("visualPlayer"),
            size: wgpu::Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let water = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("tileVoda"),
            size: wgpu::Extent3d {
                width: 40,
                height: 80,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let boxes = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Room objects"),
            size: wgpu::Extent3d {
                width: 1024,
                height: 512,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let fog = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Fog of war (lightBmp)"),
            size: wgpu::Extent3d {
                width: remains_sim::lighting::LIGHT_WIDTH as u32,
                height: remains_sim::lighting::LIGHT_HEIGHT as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let weapon_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Weapon sprite"),
            size: wgpu::Extent3d {
                width: WEAPON_TEX_SIZE,
                height: WEAPON_TEX_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let raider_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Raider sprite sheet"),
            size: wgpu::Extent3d {
                width: RAIDER_SHEET_W,
                height: RAIDER_SHEET_H,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let ui_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("PipBuck/HUD UI overlay"),
            size: wgpu::Extent3d {
                width: crate::ui::UI_W as u32,
                height: crate::ui::UI_H as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        });
        let ui_view = ui_tex.create_view(&Default::default());
        let weapon_view = weapon_tex.create_view(&Default::default());
        let raider_view = raider_tex.create_view(&Default::default());
        let fog_view = fog.create_view(&Default::default());
        let props = boxes.create_view(&Default::default());
        let liquid = water.create_view(&Default::default());
        let avatar = sprite.create_view(&Default::default());
        let view = layer.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Frame data"),
            size: 80,
            mapped_at_creation: false,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: tiles.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&avatar),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(&props),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&liquid),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(&fog_view),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: wgpu::BindingResource::TextureView(&weapon_view),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::TextureView(&raider_view),
                },
                wgpu::BindGroupEntry {
                    binding: 10,
                    resource: wgpu::BindingResource::TextureView(&ui_view),
                },
            ],
        });
        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            bindings,
            panel: Vec::new(),
            tiles,
            params,
            layer,
            sprite,
            water,
            boxes,
            fog,
            weapon_tex,
            raider_tex,
            ui_tex,
            has_weapon_tex: false,
            has_raider_tex: false,
            pose: None,
            textured: true,
            rtx: false,
            adapter: adapter.get_info().name,
        })
    }

    // @as3 partial fe.unit.Unit.setVisPos | Foot anchor and facing, without camera effects.
    pub fn set_pose(&mut self, player: &Player, pose: Pose, magic: bool) {
        if self.pose == Some((pose, magic)) {
            return;
        }
        self.queue.write_texture(
            self.sprite.as_image_copy(),
            player.pixels(pose.clip, pose.index, pose.left, pose.blink),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SIZE * 4),
                rows_per_image: Some(SIZE),
            },
            self.sprite.size(),
        );
        self.pose = Some((pose, magic));
    }
    pub fn update_panel(&mut self, lines: Vec<String>) {
        if lines != self.panel {
            self.queue.write_buffer(
                &self.tiles,
                (crate::hud::PANEL_OFFSET * 4) as u64,
                bytemuck::cast_slice(&crate::hud::panel_data(&lines)),
            );
            self.panel = lines;
        }
    }
    pub fn update_objects(&self, objects: &remains_sim::objects::Objects, alpha: f64) {
        let mut words = [0f32; 1 + 32 * 4];
        words[0] = objects.bodies.len() as f32;
        for (i, b) in objects.bodies.iter().enumerate() {
            let x = b.prev.x + (b.pos.x - b.prev.x) * alpha;
            let y = b.prev.y + (b.pos.y - b.prev.y) * alpha;
            words[1 + i * 4..5 + i * 4].copy_from_slice(&[
                x as f32,
                y as f32,
                b.spec.width as f32,
                b.spec.height as f32,
            ]);
        }
        self.queue.write_buffer(
            &self.tiles,
            (crate::hud::OBJECT_OFFSET * 4) as u64,
            bytemuck::cast_slice(&words),
        );
    }
    pub fn update_fog(&self, pixels: &[u8]) {
        self.queue.write_texture(
            self.fog.as_image_copy(),
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(remains_sim::lighting::LIGHT_WIDTH as u32),
                rows_per_image: Some(remains_sim::lighting::LIGHT_HEIGHT as u32),
            },
            self.fog.size(),
        );
    }

    pub fn set_weapon_sprite(&mut self, img: &SpriteImage) {
        if img.width != WEAPON_TEX_SIZE || img.height != WEAPON_TEX_SIZE {
            return;
        }
        self.queue.write_texture(
            self.weapon_tex.as_image_copy(),
            &img.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(WEAPON_TEX_SIZE * 4),
                rows_per_image: Some(WEAPON_TEX_SIZE),
            },
            self.weapon_tex.size(),
        );
        self.has_weapon_tex = true;
    }

    pub fn set_raider_sprite(&mut self, img: &SpriteImage) {
        if img.width != RAIDER_SHEET_W || img.height != RAIDER_SHEET_H {
            return;
        }
        self.queue.write_texture(
            self.raider_tex.as_image_copy(),
            &img.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(RAIDER_SHEET_W * 4),
                rows_per_image: Some(RAIDER_SHEET_H),
            },
            self.raider_tex.size(),
        );
        self.has_raider_tex = true;
    }

    pub fn update_ui(&self, rgba: &[u8]) {
        self.queue.write_texture(
            self.ui_tex.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(crate::ui::UI_W as u32 * 4),
                rows_per_image: Some(crate::ui::UI_H as u32),
            },
            self.ui_tex.size(),
        );
    }

    pub fn update_combat(&self, words: &[u32]) {
        debug_assert_eq!(words.len(), crate::hud::COMBAT_SIZE);
        self.queue.write_buffer(
            &self.tiles,
            (crate::hud::COMBAT_OFFSET * 4) as u64,
            bytemuck::cast_slice(words),
        );
    }

    pub fn set_room(&self, grid: &Grid, label: &str, textures: &Textures) {
        self.queue.write_texture(
            self.boxes.as_image_copy(),
            &textures.object_atlas(grid),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4096),
                rows_per_image: Some(512),
            },
            self.boxes.size(),
        );
        self.queue.write_texture(
            self.water.as_image_copy(),
            &textures.water(grid),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(160),
                rows_per_image: Some(80),
            },
            self.water.size(),
        );
        self.queue.write_texture(
            self.layer.as_image_copy(),
            &textures.compose(grid),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(Textures::WIDTH * 4),
                rows_per_image: Some(Textures::HEIGHT),
            },
            self.layer.size(),
        );
        self.queue.write_buffer(
            &self.tiles,
            0,
            bytemuck::cast_slice(&crate::hud::scene_data(grid, label)[..crate::hud::PANEL_OFFSET]),
        );
        let lights = textures.light_emitters(grid);
        let mut words = [0f32; 1 + crate::hud::MAX_LIGHTS * 6];
        let count = lights.len().min(crate::hud::MAX_LIGHTS);
        words[0] = count as f32;
        for (i, l) in lights.iter().take(count).enumerate() {
            let base = 1 + i * 6;
            words[base..base + 6]
                .copy_from_slice(&[l.x, l.y, l.radius, l.color[0], l.color[1], l.color[2]]);
        }
        self.queue.write_buffer(
            &self.tiles,
            (crate::hud::LIGHTS_OFFSET * 4) as u64,
            bytemuck::cast_slice(&words),
        );
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn draw(
        &self,
        point: Point,
        height: f32,
        time: f32,
        paused: bool,
        view: (&crate::camera::Camera, f64),
        platform: [f32; 4],
    ) -> Result<bool, String> {
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(false);
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(false),
            Err(e) => return Err(e.to_string()),
        };
        let [x, y, scale, _] = view.0.view(view.1, self.config.width, self.config.height);
        let data = [
            self.config.width as f32,
            self.config.height as f32,
            point.x as f32,
            point.y as f32,
            time,
            paused as u32 as f32,
            self.config.format.is_srgb() as u32 as f32,
            height,
            self.textured as u32 as f32,
            if self.pose.is_some_and(|(p, _)| p.left) {
                -1.
            } else {
                1.
            },
            ANCHOR[0],
            ANCHOR[1],
            x,
            y,
            scale,
            f32::from(self.rtx),
            platform[0],
            platform[1],
            platform[2],
            platform[3],
        ];
        self.queue
            .write_buffer(&self.params, 0, bytemuck::cast_slice(&data));
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        frame.present();
        Ok(true)
    }
}
