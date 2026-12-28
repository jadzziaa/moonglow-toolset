//! The GPU: a wgpu device and queue, either shared with the window (egui's)
//! or made headless for offscreen rendering and tests.

use crate::backend::AdapterChoice;
use std::collections::HashMap;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mg_image::Rgba;

/// Cached immutable built-in WGSL render pipelines and layouts for a device,
/// keyed by `(color_format, sample_count)`. Shared across fresh [`Gpu`]
/// handles on the same device so tests and renderer rebuilds do not recompile
/// all 36 built-in pipelines repeatedly.
#[derive(Debug, Default)]
pub struct BuiltinCache {
    entries: Mutex<HashMap<(wgpu::TextureFormat, u32), Arc<crate::renderer::BuiltinPipelines>>>,
    pub(crate) post_depth: std::sync::OnceLock<wgpu::RenderPipeline>,
    pub(crate) selection: [std::sync::OnceLock<wgpu::RenderPipeline>; 2],
}

impl BuiltinCache {
    pub(crate) fn get_or_build(
        &self,
        key: (wgpu::TextureFormat, u32),
        build: impl FnOnce() -> crate::renderer::BuiltinPipelines,
    ) -> Arc<crate::renderer::BuiltinPipelines> {
        if let Some(found) = self.entries.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return found.clone();
        }
        let built = Arc::new(build());
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(key)
            .or_insert_with(|| built)
            .clone()
    }
}

/// The features a device is asked for where its adapter has them: BC
/// textures (the game's are mostly BC-compressed: uploaded as they are),
/// 32-bit float depth with a stencil (the shadow volumes' depth copy as
/// exact as the scene's; 24 bits without), and the adapter's own format
/// features (without them a target takes 1 or 4 samples a pixel, never
/// 2: Options › Area › Anti-aliasing, [`Gpu::sample_counts`]), and
/// timestamps (how long the GPU takes over an area's picture, which its
/// animations' step follows).
pub const OPTIONAL_FEATURES: wgpu::Features = wgpu::Features::TEXTURE_COMPRESSION_BC
    .union(wgpu::Features::DEPTH32FLOAT_STENCIL8)
    .union(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
    .union(wgpu::Features::TIMESTAMP_QUERY);

/// The samples a pixel a 3D view may be drawn with: none (1), 2, 4, 8
/// and 16, those the adapter takes ([`Gpu::sample_counts`]).
pub const SAMPLE_COUNTS: [u32; 5] = [1, 2, 4, 8, 16];

/// A device and queue.
#[derive(Debug, Clone)]
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Where the meshes uploaded through it lie (`pool.rs`).
    pub(crate) pool: std::sync::Arc<crate::pool::MeshPool>,
    /// The largest side a texture is uploaded at, pixels (0: as it is):
    /// [`Gpu::set_texture_limit`].
    texture_limit: std::sync::Arc<std::sync::atomic::AtomicU32>,
    /// Whether the textures read as RGBA (TGA, PLT) are kept so, not
    /// compressed as they are read: [`Gpu::set_compress_read_textures`].
    keep_rgba: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// How many submissions went through [`Gpu::submit`] (this device's
    /// clones share them).
    submits: std::sync::Arc<std::sync::atomic::AtomicU64>,
    /// Immutable built-in WGSL pipelines cached per `(color_format, sample_count)`.
    pub(crate) builtins: Arc<BuiltinCache>,
}

pub(crate) fn software_gl(device: &wgpu::Device) -> bool {
    let info = device.adapter_info();
    info.backend == wgpu::Backend::Gl && info.device_type == wgpu::DeviceType::Cpu
}

/// A 2D texture read by a fragment shader (the scene's color, depth or mask).
pub(crate) fn texture_2d(
    binding: u32,
    sample_type: wgpu::TextureSampleType,
    multisampled: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled,
        },
        count: None,
    }
}

/// A full-screen triangle with no vertex buffer. Its shader supplies both
/// entry points and the pass chooses its attachments and sample count.
pub(crate) fn fullscreen_pipeline(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    targets: &[Option<wgpu::ColorTargetState>],
    depth_stencil: Option<wgpu::DepthStencilState>,
    multisample: wgpu::MultisampleState,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets,
        }),
        primitive: Default::default(),
        depth_stencil,
        multisample,
        multiview_mask: None,
        cache: None,
    })
}

impl Gpu {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Gpu {
        Gpu::with_builtins(device, queue, Arc::new(BuiltinCache::default()))
    }

    /// Creates a [`Gpu`] handle sharing an existing [`BuiltinCache`] for
    /// `device` (all mutable state — mesh pool, texture limits, and submission
    /// counts — starts fresh).
    pub fn with_builtins(
        device: wgpu::Device,
        queue: wgpu::Queue,
        builtins: Arc<BuiltinCache>,
    ) -> Gpu {
        Gpu {
            device,
            queue,
            pool: Default::default(),
            texture_limit: Default::default(),
            keep_rgba: Default::default(),
            submits: Default::default(),
            builtins,
        }
    }

    /// Returns a fresh [`Gpu`] handle on the same device and queue, sharing
    /// only the immutable built-in pipeline cache (mesh pool, texture limits,
    /// compression setting, and submission counter are isolated).
    pub fn fresh(&self) -> Gpu {
        Gpu::with_builtins(self.device.clone(), self.queue.clone(), self.builtins.clone())
    }

    /// Submits `buffers` to the queue, counted: the submission of an
    /// encoder a scene was drawn into ([`crate::Renderer::render_targets_encoded`])
    /// goes through it (or through [`crate::present::Frame::present_encoded`],
    /// which takes it), so that the renderer can tell it was submitted.
    pub fn submit<I: IntoIterator<Item = wgpu::CommandBuffer>>(
        &self,
        buffers: I,
    ) -> wgpu::SubmissionIndex {
        let index = self.queue.submit(buffers);
        self.submits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        index
    }

    /// How many submissions went through [`Gpu::submit`].
    pub(crate) fn submits(&self) -> u64 {
        self.submits.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Textures uploaded from now on through this device (and its
    /// clones) are at most `limit` pixels a side: the levels of their
    /// mip chain larger than that are left out, as a game's lower texture
    /// quality leaves them (a quarter of the memory a level). `None`: as
    /// they are. A BC texture without the smaller levels is uploaded as
    /// it is (made smaller, as RGBA8, it would take more). Those uploaded
    /// before stay as they are: read them again (`Renderer::clear_textures`).
    pub fn set_texture_limit(&self, limit: Option<u32>) {
        let limit = limit.unwrap_or(0);
        self.texture_limit.store(limit, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether the textures the 3D views read as RGBA (TGA and PLT) are
    /// compressed to BC as they are read from now on, through this device
    /// and its clones (`texture::compressed`): on unless switched off,
    /// where the device reads BC ([`Gpu::bc_textures`]). Those uploaded
    /// before stay as they are.
    pub fn set_compress_read_textures(&self, on: bool) {
        self.keep_rgba.store(!on, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether textures read as RGBA are compressed as they are read
    /// ([`Gpu::set_compress_read_textures`]): never without BC.
    pub fn compresses_read_textures(&self) -> bool {
        !self.keep_rgba.load(std::sync::atomic::Ordering::Relaxed) && self.bc_textures()
    }

    /// What the meshes uploaded through this device take of its memory
    /// (their chunks, `pool.rs`), and what of it they use.
    pub fn mesh_memory(&self) -> crate::MeshMemory {
        self.pool.memory()
    }

    /// The meshes uploaded through this device (and its clones) from now
    /// until it is dropped are one lot, an area's: they lie together in
    /// the meshes' chunks, in as few as they fill ([`crate::MeshesTogether`]).
    /// `expected`: about how many vertices and indices its rigid meshes
    /// have ([`crate::rigid_extent`]), the size of a chunk made for them.
    pub fn meshes_together(&self, expected: (u64, u64)) -> crate::MeshesTogether {
        self.pool.together(expected.0, expected.1)
    }

    /// The largest side a texture is uploaded at ([`Gpu::set_texture_limit`]).
    pub fn texture_limit(&self) -> Option<u32> {
        Some(self.texture_limit.load(std::sync::atomic::Ordering::Relaxed)).filter(|&l| l > 0)
    }

    /// A headless device (BC textures when available), or `None` without
    /// a usable adapter: on [`headless_adapter`].
    pub fn headless() -> Option<Gpu> {
        Gpu::headless_on(&AdapterChoice::default()).ok()
    }

    /// [`Gpu::headless`] on the adapter `choice` asks for. The error says
    /// what adapters there are, where none is that one.
    pub fn headless_on(choice: &AdapterChoice) -> Result<Gpu, String> {
        let (adapter, pick) = headless_pick(choice)?;
        let limits = wgpu::Limits::default().using_resolution(adapter.limits());
        let descriptor = crate::backend::device_descriptor("moonglow", adapter.features(), limits);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&descriptor)).map_err(|e| e.to_string())?;
        crate::backend::log_taken(&adapter.get_info(), &pick, choice);
        Ok(Gpu::new(device, queue))
    }

    /// Storage buffers are bound whole and grow in powers of two.
    pub(crate) fn storage_limit(&self) -> u64 {
        let limits = self.device.limits();
        let bytes = limits.max_storage_buffer_binding_size.min(limits.max_buffer_size);
        1 << bytes.max(1).ilog2()
    }

    /// The samples a pixel a target asked for with `wanted` gets on this
    /// device: `wanted`, but one on wgpu's OpenGL back end.
    /// [`Renderer::new`](crate::Renderer::new), [`Targets::new`](crate::Targets::new)
    /// and [`watch::Sampler::new`](crate::watch::Sampler::new) ask it, and
    /// so must a caller's own pipeline that draws into the targets.
    ///
    /// Why: the renderer's multisampled targets are read as textures too
    /// (the framebuffer's copies, the shadows' darkening, the shadow
    /// volumes' depth copy, the watch), and wgpu-hal 30's OpenGL back end
    /// never makes a `GL_TEXTURE_2D_MULTISAMPLE` texture: it gives such a
    /// texture `glTexStorage2DMultisample` on `GL_TEXTURE_2D`, which the
    /// driver refuses (`GL_INVALID_ENUM`, reported by nothing but
    /// `MESA_DEBUG`), so nothing drawn into it arrives. A multisampled
    /// attachment that is never read as a texture works there; anti-aliasing
    /// on OpenGL is what is given up.
    pub fn samples(&self, wanted: u32) -> u32 {
        if self.device.adapter_info().backend == wgpu::Backend::Gl { 1 } else { wanted }
    }

    /// Of [`SAMPLE_COUNTS`], those a 3D view drawn into `color` targets
    /// can take on this device (made on `adapter`): every multisampled
    /// target's format must take the count (the picture, its depth, the
    /// shadows' mask, the shadow volumes' depth and stencil). One always;
    /// on OpenGL only one ([`Gpu::samples`]); without the adapter's own
    /// format features, one and four, as WebGPU guarantees.
    pub fn sample_counts(&self, adapter: &wgpu::Adapter, color: wgpu::TextureFormat) -> Vec<u32> {
        if self.samples(4) == 1 {
            return vec![1];
        }
        let specific = self
            .device
            .features()
            .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
        let formats = [
            color,
            crate::renderer::DEPTH_FORMAT,
            crate::shadow::MASK_FORMAT,
            crate::volume::stencil_format(&self.device),
        ];
        SAMPLE_COUNTS
            .into_iter()
            .filter(|&n| {
                n == 1
                    || match specific {
                        true => formats.iter().all(|f| {
                            adapter.get_texture_format_features(*f).flags.sample_count_supported(n)
                        }),
                        false => n == 4,
                    }
            })
            .collect()
    }

    /// Whether BC1–BC5 textures can be uploaded as they are.
    pub fn bc_textures(&self) -> bool {
        self.device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
    }

    /// Reads an RGBA8 texture back (rows top first, as rendered), waiting
    /// up to two minutes for the GPU: a software rasterizer (Windows' WARP
    /// on a busy CI runner) can take longer than the startup check's 10
    /// seconds over a large scene.
    pub fn read_rgba(&self, texture: &wgpu::Texture) -> Rgba {
        self.read_rgba_within(texture, Duration::from_secs(120)).expect("texture read back")
    }

    /// [`Gpu::read_rgba`], saying what failed rather than panicking (a GPU
    /// that doesn't finish within 10 seconds, a buffer that can't be
    /// mapped): for the startup check ([`crate::probe`]), on a driver that
    /// may be what is wrong.
    pub fn try_read_rgba(&self, texture: &wgpu::Texture) -> Result<Rgba, String> {
        self.read_rgba_within(texture, Duration::from_secs(10))
    }

    fn read_rgba_within(&self, texture: &wgpu::Texture, wait: Duration) -> Result<Rgba, String> {
        let (w, h) = (texture.width(), texture.height());
        let unpadded = w as usize * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
        let padded = unpadded.div_ceil(align) * align;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded * h as usize) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        // On Mesa's software GL renderer, copying immediately after the late
        // pass can give us the clear color. A second read of the same texture,
        // with no draw between the two, has the finished picture. As a workaround
        // wait for the prior submission. Both waits share the probe's deadline.
        let wait = if software_gl(&self.device) {
            let start = std::time::Instant::now();
            self.device
                .poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(wait) })
                .map_err(|e| format!("the GPU did not finish drawing: {e}"))?;
            wait.saturating_sub(start.elapsed())
        } else {
            wait
        };
        let index = self.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        let (tx, rx) = channel();
        slice.map_async(wgpu::MapMode::Read, move |r| drop(tx.send(r)));
        self.device
            .poll(wgpu::PollType::Wait { submission_index: Some(index), timeout: Some(wait) })
            .map_err(|e| format!("the GPU did not finish: {e}"))?;
        rx.recv_timeout(Duration::from_secs(1))
            .map_err(|_| "the read-back buffer was not mapped".to_string())?
            .map_err(|e| format!("the read-back buffer could not be mapped: {e}"))?;
        let data = slice.get_mapped_range().map_err(|e| format!("its mapped range: {e}"))?;
        let mut out = Vec::with_capacity(unpadded * h as usize);
        for row in data.chunks_exact(padded) {
            out.extend_from_slice(&row[..unpadded]);
        }
        Ok(Rgba { width: w, height: h, data: out })
    }
}

/// The adapter a headless device is opened on ([`Gpu::headless`]): the
/// window's on Automatic ([`crate::backend::pick_adapter`]: wgpu's, but an
/// AMD GPU on Windows through Direct3D 12), of the backends `WGPU_BACKEND`
/// names if it is set; `None` without one. Direct3D 12 compiles with the
/// compiler [`crate::dx12`] chose.
pub fn headless_adapter() -> Option<wgpu::Adapter> {
    headless_adapter_on(&AdapterChoice::default()).ok()
}

/// The adapter [`Gpu::headless_on`] takes for `choice`. The error says
/// what adapters there are, where none is that one.
pub fn headless_adapter_on(choice: &AdapterChoice) -> Result<wgpu::Adapter, String> {
    headless_pick(choice).map(|(adapter, _)| adapter)
}

fn headless_pick(choice: &AdapterChoice) -> Result<(wgpu::Adapter, crate::backend::Pick), String> {
    // (Set but naming no backend: as not set, and said.)
    let (from_environment, unknown) = crate::backend::backends_from_env();
    if let Some(said) = crate::backend::unknown_backends_said(&unknown, from_environment.is_some())
    {
        eprintln!("{said}");
    }
    let platform = crate::backend::Platform::current();
    let enumerate = |backends: wgpu::Backends| {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            backend_options: crate::dx12::backend_options(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        pollster::block_on(instance.enumerate_adapters(backends))
    };
    // (OpenGL only where nothing else draws: `instance_backends`. The
    // last set it asked about is the one taken, most often: its adapters
    // are kept rather than found again.)
    let mut last: Option<(wgpu::Backends, Vec<wgpu::Adapter>)> = None;
    let backends = choice.headless_backends(from_environment, platform, |b| {
        let found = enumerate(b);
        let infos = found.iter().map(|a| a.get_info()).collect();
        last = Some((b, found));
        infos
    });
    let adapters = match last {
        Some((b, found)) if b == backends => found,
        _ => enumerate(backends),
    };
    let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|a| a.get_info()).collect();
    let pick = crate::backend::pick_chosen(&infos, choice, from_environment.is_some(), platform)
        .map_err(|e| format!("no graphics adapter to draw with: {e}"))?;
    let adapter = adapters.into_iter().nth(pick.index).expect("picked among them");
    Ok((adapter, pick))
}
