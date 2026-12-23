//! The framebuffer's copies (`docs/framebuffer-proposal.md`): the picture
//! and its depth as drawn after the solid meshes, which the game's
//! programs read as `texFBColor` and `texFBDepth` (`fswater`'s refraction
//! and reflections). Made with the targets they copy ([`Copies`], in
//! [`crate::Targets`]: made late, in a full video memory, textures land in
//! the system's), and filled only in a frame that has a draw reading them.
//!
//! One full-screen draw averages the color samples and resolves depth
//! into an `R32Float` texture. On OpenGL, where wgpu can refuse that
//! color attachment, the draw writes `Depth32Float` through the depth
//! attachment instead. Both are read as floats. The depth is taken
//! where in the pixel the client reads it with as many samples
//! ([`client_depth_read`]): the pixel's middle without anti-aliasing,
//! one sample of its own pattern with it, which none of Moonglow's
//! samples is. Over a surface the depth is linear across the picture, so
//! it is the mean of the pixel's samples (its middle) moved by its
//! gradient (from the pixels beside it) to that point. Where the samples
//! are not of one plane (an edge), the sample nearest that point is
//! taken, of one surface as the client's is (`docs/findings.md`, "A soft
//! particle's foot").
//!
//! Its rows are written as OpenGL's copy of its framebuffer has them, the
//! picture's bottom first: a program's screen coordinates made from the
//! projection (y up) then find their pixel, and so do those made from
//! `gl_FragCoord`, which the programs that read the copies count from the
//! bottom (`mg_shader::Program::frag_coord_from_bottom`).

use std::sync::atomic::{AtomicU64, Ordering};

/// Where in a pixel the game client reads the depth behind a soft
/// particle or shiny water (`texFBDepth`), with anti-aliasing of
/// `samples` samples a pixel: `(right, down)` from the pixel's middle, in
/// pixels. At its default, no anti-aliasing, the middle; with it, one
/// sample's place (read in the client by painting the depth over a floor
/// and a card at a slant, 2026-11-28: the floor's rows tell `down`, the
/// card's columns `right`). The client's 16 reads as its 8 (eight depth
/// samples). Moonglow draws with 1, 2, 4, 8 or 16 ([`crate::SAMPLE_COUNTS`])
/// and reads as the client with as many (1 as the client's 0).
pub fn client_depth_read(samples: u32) -> [f32; 2] {
    match samples {
        2 => [-0.25, 0.25],
        4 => [-0.125, 0.375],
        8.. => [-0.1875, 0.3125],
        _ => [0.0, 0.0],
    }
}

/// Where a pixel's samples lie in the standard patterns (those of Vulkan,
/// Direct3D and Metal; the Vulkan specification's "Standard sample
/// locations"): `(right, down)` from its middle, in sixteenths of a
/// pixel, for 2, 4, 8 and 16 samples (the others: none).
fn sample_places(samples: u32) -> &'static [[i8; 2]] {
    match samples {
        2 => &[[4, 4], [-4, -4]],
        4 => &[[-2, -6], [6, -2], [-6, 2], [2, 6]],
        8 => &[[1, -3], [-1, 3], [5, 1], [-3, -5], [-5, 5], [-7, -1], [3, 7], [7, -7]],
        16 => &[
            [1, 1],
            [-1, -3],
            [-3, 2],
            [4, -1],
            [-5, -2],
            [2, 5],
            [5, 3],
            [3, -5],
            [-2, 6],
            [0, -7],
            [-4, -6],
            [-6, 4],
            [-8, 0],
            [7, -4],
            [6, 7],
            [-7, -8],
        ],
        _ => &[],
    }
}

/// [`sample_places`] in pixels, and their mean: where the samples' mean
/// depth lies over a surface (16's is a 32nd of a pixel up and left of
/// the middle; the others' the middle).
fn places_and_mean(samples: u32) -> (Vec<[f32; 2]>, [f32; 2]) {
    let places: Vec<[f32; 2]> = sample_places(samples)
        .iter()
        .map(|&[x, y]| [f32::from(x) / 16.0, f32::from(y) / 16.0])
        .collect();
    let n = places.len().max(1) as f32;
    let mean = places.iter().fold([0.0, 0.0], |[a, b], [x, y]| [a + x / n, b + y / n]);
    (places, mean)
}

/// Copies of a target's picture and depth, of its size.
#[derive(Debug)]
pub struct Copies {
    pub(crate) color: wgpu::TextureView,
    pub(crate) depth: wgpu::TextureView,
    // Per target, but independent of whether a material reads the framebuffer.
    post: std::sync::OnceLock<PostDepth>,
    pub(crate) selection: std::sync::OnceLock<crate::renderer::selection::Mask>,
    /// Tells one target's copies from another's (the game's bind groups
    /// are made for one).
    pub(crate) id: u64,
    /// Gone with the copies: what the renderer keeps for their view
    /// ([`crate::views`]) is dropped once they are.
    pub(crate) alive: std::sync::Arc<()>,
}

/// The depth copy's color format outside OpenGL.
pub(crate) const DEPTH_COPY: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

/// The vertex program of a draw over the whole target (one triangle, of
/// three vertices and no buffer): the framebuffer's copy, the shadows'
/// darkening, the shadow volumes' depth copy and the watch's look.
pub(crate) const FULLSCREEN_VS: &str = "\
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}
";

/// How the shaders that read the scene's depth by the texel
/// (`textureLoad`: the copies here, the shadows' darkening, the shadow
/// volumes' depth copy, the watch) bind it: as a float texture, not
/// filterable, which a depth format allows. Not as a depth texture: naga's
/// GLSL writer makes one a shadow sampler, which GLSL can't fetch a texel
/// from, and wgpu's OpenGL back end refuses the pipeline ("WGSL
/// `textureLoad` from depth textures is not supported in GLSL").
pub(crate) const DEPTH_READ: wgpu::TextureSampleType =
    wgpu::TextureSampleType::Float { filterable: false };

/// The WGSL type those shaders declare the depth as ([`DEPTH_READ`]),
/// for `samples` samples a pixel: a texel's depth is its first
/// component (`textureLoad(…).x`).
pub(crate) fn depth_read_type(samples: u32) -> &'static str {
    if samples > 1 { "texture_multisampled_2d<f32>" } else { "texture_2d<f32>" }
}

/// The copy's reading of a pixel's `samples` samples: `c` the mean color,
/// `d` the depth where the client reads it ([`client_depth_read`]).
/// (The gradient is taken across the pixels beside it: fine derivatives
/// of the samples' mean, which is the depth at each pixel's middle over a
/// surface, at the samples' own mean place there. The copy's rows run
/// bottom first, so down the picture is up the copy. If the samples stray
/// from the plane that gradient makes through their mean, the pixel is an
/// edge, and the sample nearest the point is taken.)
fn msaa_body(samples: u32) -> String {
    let [rx, ry] = client_depth_read(samples);
    let (places, [cx, cy]) = places_and_mean(samples);
    let (mx, my) = (rx - cx, ry - cy);
    let mut body = format!(
        "var c = vec4<f32>(0.0);\n    var m = 0.0;\n    var ds: array<f32, {samples}>;\n    \
         for (var s = 0; s < {samples}; s++) {{\n        \
         c += textureLoad(color, at, s);\n        \
         ds[s] = textureLoad(depth, at, s).x;\n        m += ds[s];\n    }}\n    \
         c = c / {samples}.0;\n    m = m / {samples}.0;\n    \
         let gx = dpdxFine(m);\n    let gy = -dpdyFine(m);\n    \
         var d = m + gx * {mx:?} + gy * {my:?};\n"
    );
    if !places.is_empty() {
        // (The sample nearest the point read.)
        let nearest = (0..places.len())
            .min_by(|&a, &b| {
                let dist = |[x, y]: [f32; 2]| (x - rx).powi(2) + (y - ry).powi(2);
                dist(places[a]).total_cmp(&dist(places[b]))
            })
            .unwrap_or(0);
        let off: String = places
            .iter()
            .enumerate()
            .map(|(i, [x, y])| {
                let (x, y) = (x - cx, y - cy);
                format!("    off = max(off, abs(ds[{i}] - (m + gx * {x:?} + gy * {y:?})));\n")
            })
            .collect();
        body += &format!(
            "    var off = 0.0;\n{off}    \
             if (off > 1e-6 + 0.05 * (abs(gx) + abs(gy))) {{ d = ds[{nearest}]; }}"
        );
    }
    body
}

// wgpu does not report R32Float as renderable on some OpenGL adapters.
// A Depth32Float attachment has the same precision and can still be
// read as a non-filterable float texture (DEPTH_READ).
fn copy_format(device: &wgpu::Device) -> wgpu::TextureFormat {
    if device.adapter_info().backend == wgpu::Backend::Gl {
        wgpu::TextureFormat::Depth32Float
    } else {
        DEPTH_COPY
    }
}

impl Copies {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        (width, height): (u32, u32),
    ) -> Copies {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let make = |label, format| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        Copies {
            color: make("framebuffer colour", format),
            depth: make("framebuffer depth", copy_format(device)),
            post: Default::default(),
            selection: Default::default(),
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            alive: Default::default(),
        }
    }
}

#[derive(Debug)]
struct PostDepth {
    view: wgpu::TextureView,
    group: wgpu::BindGroup,
}

pub(crate) fn post_source() -> String {
    let vs = FULLSCREEN_VS;
    format!(
        "@group(0) @binding(0) var depth: texture_multisampled_2d<f32>;
{vs}@fragment fn fs(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {{
    let at = vec2<i32>(p.xy);
    var z = textureLoad(depth, at, 0).x;
    for (var i = 1u; i < textureNumSamples(depth); i++) {{
        z = min(z, textureLoad(depth, at, i32(i)).x);
    }}
    return z;
}}"
    )
}

/// A single-sample pass reading a target's depth views.
pub(crate) fn depth_reader(
    device: &wgpu::Device,
    name: &str,
    entries: &[wgpu::BindGroupLayoutEntry],
    source: String,
    color: &[Option<wgpu::ColorTargetState>],
) -> wgpu::RenderPipeline {
    let layout = device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(name), entries });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(name),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    crate::gpu::fullscreen_pipeline(
        device,
        name,
        &pipeline_layout,
        &module,
        color,
        color.is_empty().then_some(wgpu::DepthStencilState {
            format: crate::DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        Default::default(),
    )
}

impl crate::Targets {
    /// Single-sample scene depth for post effects. Call after drawing the scene,
    /// before the interface. Rows start at the top, as for [`Self::color_view`].
    /// Each Depth32Float texel is the nearest sample (0 near, 1 far), including
    /// at a silhouette. [`Self::depth`] retains every original sample.
    ///
    /// At 1× this returns the depth view itself. With MSAA each call records a
    /// fresh resolve in `encoder`, even when no water or particle reads depth.
    /// Reuse the result for all effects on that picture.
    ///
    /// ```
    /// # fn draw(gpu: &mg_render::Gpu, renderer: &mut mg_render::Renderer,
    /// #         scene: &mg_render::Scene, camera: &mg_render::Camera, targets: &mg_render::Targets) {
    /// let mut encoder = gpu.device.create_command_encoder(&Default::default());
    /// renderer.render_targets_encoded(gpu, &mg_render::NoAssets, scene, camera, targets, &mut encoder);
    /// let depth = targets.post_depth(gpu, &mut encoder);
    /// // Bind depth and encode the effects here.
    /// gpu.submit([encoder.finish()]);
    /// # }
    /// ```
    pub fn post_depth(
        &self,
        gpu: &crate::Gpu,
        encoder: &mut wgpu::CommandEncoder,
    ) -> &wgpu::TextureView {
        if self.samples == 1 {
            return &self.depth;
        }
        let device = &gpu.device;
        let pipeline = gpu.builtins.post_depth.get_or_init(|| {
            depth_reader(
                device,
                "post depth",
                &[crate::gpu::texture_2d(0, DEPTH_READ, true)],
                post_source(),
                &[],
            )
        });
        let post = self.copies.post.get_or_init(|| {
            let label = Some("post depth");
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label,
                size: self.color.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: crate::DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.depth),
                }],
            });
            PostDepth { view: texture.create_view(&Default::default()), group }
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post depth"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &post.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &post.group, &[]);
        pass.draw(0..3, 0..1);
        &post.view
    }
}

/// The draw that fills the copies, for a target's format and samples.
#[derive(Debug)]
pub(crate) struct Copier {
    depth_attachment: bool,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

pub(crate) fn source(samples: u32, depth_attachment: bool) -> String {
    let (out, value) = if depth_attachment {
        ("@builtin(frag_depth) depth: f32", "d")
    } else {
        ("@location(1) depth: vec4<f32>", "vec4<f32>(d, 0.0, 0.0, 1.0)")
    };
    let (color, depth, sum) = if samples > 1 {
        ("texture_multisampled_2d<f32>", depth_read_type(samples), msaa_body(samples))
    } else {
        (
            "texture_2d<f32>",
            depth_read_type(1),
            "let c = textureLoad(color, at, 0);\n    let d = textureLoad(depth, at, 0).x;".into(),
        )
    };
    let vs = FULLSCREEN_VS;
    format!(
        "@group(0) @binding(0) var color: {color};
@group(0) @binding(1) var depth: {depth};
struct Out {{ @location(0) color: vec4<f32>, {out} }}
{vs}@fragment fn fs(@builtin(position) p: vec4<f32>) -> Out {{
    // (OpenGL's rows: the copy's first row is the picture's last.)
    var at = vec2<i32>(p.xy);
    at.y = i32(textureDimensions(color).y) - 1 - at.y;
    {sum}
    return Out(c, {value});
}}
"
    )
}

impl Copier {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat, samples: u32) -> Copier {
        let depth_format = copy_format(device);
        let depth_attachment = depth_format.is_depth_stencil_format();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("framebuffer copy"),
            source: wgpu::ShaderSource::Wgsl(source(samples, depth_attachment).into()),
        });
        let texture =
            |binding, sample_type| crate::gpu::texture_2d(binding, sample_type, samples > 1);
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("framebuffer copy"),
            entries: &[
                texture(0, wgpu::TextureSampleType::Float { filterable: false }),
                texture(1, DEPTH_READ),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("framebuffer copy"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let targets = [Some(format.into()), Some(DEPTH_COPY.into())];
        let pipeline = crate::gpu::fullscreen_pipeline(
            device,
            "framebuffer copy",
            &pipeline_layout,
            &module,
            if depth_attachment { &targets[..1] } else { &targets },
            depth_attachment.then_some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            Default::default(),
        );
        Copier { pipeline, layout, depth_attachment }
    }

    /// Builds the bind group sampling `color` and `depth` for [`copy_with`](Self::copy_with).
    pub(crate) fn make_group(
        &self,
        device: &wgpu::Device,
        color: &wgpu::TextureView,
        depth: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("framebuffer copy"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(color),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
            ],
        })
    }

    /// Fills `copies` from a bind group built by [`make_group`](Self::make_group).
    pub(crate) fn copy_with(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        group: &wgpu::BindGroup,
        copies: &Copies,
    ) {
        let attach = |view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })
        };
        let colors = [attach(&copies.color), attach(&copies.depth)];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("framebuffer copy"),
            color_attachments: if self.depth_attachment { &colors[..1] } else { &colors },
            depth_stencil_attachment: self.depth_attachment.then_some(
                wgpu::RenderPassDepthStencilAttachment {
                    view: &copies.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                },
            ),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each count's pattern has as many samples, each its own place
    /// within the pixel; 8's mean is the pixel's middle, 16's a 32nd of a
    /// pixel up and left of it.
    #[test]
    fn the_sample_patterns_are_the_standard_ones() {
        for samples in crate::SAMPLE_COUNTS.into_iter().filter(|&n| n > 1) {
            let places = sample_places(samples);
            assert_eq!(places.len(), samples as usize, "{samples}");
            assert!(places.iter().all(|p| p.iter().all(|v| (-8..8).contains(v))), "{samples}");
            let mut unique = places.to_vec();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), places.len(), "{samples}: a place twice");
            let (_, mean) = places_and_mean(samples);
            let expected = if samples == 16 { [-1.0 / 32.0; 2] } else { [0.0; 2] };
            assert_eq!(mean, expected, "{samples}");
        }
    }
}
