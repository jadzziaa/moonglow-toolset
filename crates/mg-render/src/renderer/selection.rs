//! Per-sample visible coverage. Replay just the marked depth writers with
//! their prepared pipelines, poses, textures and uniforms. A different shader
//! would lose displaced vertices, cutout texels or the original depth bias.
//! Compare before resolving so a nearer edge can hide part of a pixel.

use super::{Draw, Gpu, Instance, Renderer, Targets};
use crate::framebuffer::{self, DEPTH_READ, FULLSCREEN_VS};
use crate::game::{Bound3, GameDraw};

pub(super) struct Request<'a> {
    pub(super) mark: &'a dyn Fn(&Instance) -> bool,
    pub(super) mask: &'a Mask,
}

/// Created only for targets used with [`Renderer::render_targets_with_mask`].
#[derive(Debug)]
pub(crate) struct Mask {
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    bits: wgpu::TextureView,
    pipeline: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
}

pub(crate) fn source(ms: bool) -> String {
    let (depth, count) = if ms {
        ("texture_multisampled_2d<f32>", "textureNumSamples(scene)")
    } else {
        ("texture_2d<f32>", "1u")
    };
    format!(
        "@group(0) @binding(0) var scene: {depth};
@group(0) @binding(1) var marked: {depth};
{FULLSCREEN_VS}@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) u32 {{
    let at = vec2i(p.xy);
    var bits = 0u;
    for (var i = 0u; i < {count}; i++) {{
        let z = textureLoad(marked, at, i32(i)).x;
        if z < 1.0 && z == textureLoad(scene, at, i32(i)).x {{
            bits |= 1u << i;
        }}
    }}
    return bits;
}}"
    )
}

impl Mask {
    fn new(gpu: &Gpu, targets: &Targets) -> Self {
        let device = &gpu.device;
        let ms = targets.samples > 1;
        let format = wgpu::TextureFormat::R32Uint;
        let pipeline = gpu.builtins.selection[usize::from(ms)].get_or_init(|| {
            framebuffer::depth_reader(
                device,
                "visible samples",
                &[0, 1].map(|n| crate::gpu::texture_2d(n, DEPTH_READ, ms)),
                source(ms),
                &[Some(format.into())],
            )
        });
        let make = |label, format, sample_count, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: targets.color.size(),
                    mip_level_count: 1,
                    sample_count,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        use wgpu::TextureUsages as Use;
        let color = make(
            "selection scratch",
            targets.color.format(),
            targets.samples,
            Use::TRANSIENT_ATTACHMENT,
        );
        let depth =
            make("selection depth", super::DEPTH_FORMAT, targets.samples, Use::TEXTURE_BINDING);
        let bits = make("visible samples", format, 1, Use::TEXTURE_BINDING | Use::COPY_SRC);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("visible samples"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[(0, &targets.depth), (1, &depth)].map(|(binding, view)| {
                wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(view) }
            }),
        });
        Self { color, depth, bits, pipeline: pipeline.clone(), group }
    }

    fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("visible samples"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.bits,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

impl Renderer {
    /// Draws the whole scene as [`Self::render_targets_encoded`] does, and
    /// records which samples of the marked instances are visible. Submit the
    /// encoder before the next scene, as for that method.
    ///
    /// The returned R32Uint texture has one texel per pixel, top row first.
    /// Bit `i` is set where a marked mesh wrote the depth of sample `i` of
    /// [`Targets::depth`]. At 1× the value is 0 or 1. With MSAA, divide the
    /// number of set bits by [`Targets::samples`] for the fraction covered.
    /// Coincident surfaces at the same depth count together. Clear samples,
    /// discarded texels and additive effects contribute no coverage.
    ///
    /// The next call on the same targets replaces the mask. Ordinary rendering
    /// neither allocates nor updates it.
    ///
    /// ```
    /// # fn draw(gpu: &mg_render::Gpu, renderer: &mut mg_render::Renderer,
    /// #         scene: &mg_render::Scene, camera: &mg_render::Camera, targets: &mg_render::Targets) {
    /// let mut encoder = gpu.device.create_command_encoder(&Default::default());
    /// let mask = renderer.render_targets_with_mask(
    ///     gpu, &mg_render::NoAssets, scene, camera, targets, &mut encoder,
    ///     |part| part.object == Some(7),
    /// );
    /// // Bind mask as texture_2d<u32> and targets.depth for a depth-aware outline.
    /// gpu.submit([encoder.finish()]);
    /// # }
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn render_targets_with_mask<'a>(
        &mut self,
        gpu: &Gpu,
        assets: &dyn crate::Assets,
        scene: &crate::Scene,
        camera: &crate::Camera,
        targets: &'a Targets,
        encoder: &mut wgpu::CommandEncoder,
        mark: impl Fn(&Instance) -> bool,
    ) -> &'a wgpu::TextureView {
        let mask = targets.copies.selection.get_or_init(|| Mask::new(gpu, targets));
        self.draw_scene(
            gpu,
            assets,
            scene,
            camera,
            targets.render_view(),
            targets.resolve_view(),
            &targets.depth,
            targets.size,
            Some(&targets.copies),
            true,
            Some(encoder),
            Some(Request { mask, mark: &mark }),
        );
        &mask.bits
    }

    pub(super) fn draw_mask<'a, 'mesh: 'a>(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        mask: &Mask,
        frame: &wgpu::BindGroup,
        draws: &[Draw<'_>],
        order: &[u32],
        game: impl Iterator<Item = &'a GameDraw<'mesh>>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("selected meshes"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &mask.color,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &mask.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        // Use the original draw indices, even inside an instanced batch.
        pass.set_bind_group(0, frame, &[]);
        let mut meshes = super::BoundMesh::default();
        for (i, &k) in order.iter().enumerate() {
            let d = &draws[k as usize];
            if !d.selected || d.game.is_some() || !d.pass.depth_write() {
                continue;
            }
            let key = (d.pass, d.mesh.skin.is_some(), d.twosided, d.depth_first);
            pass.set_pipeline(&self.pipelines[&key]);
            pass.set_bind_group(
                1,
                self.groups[d.material as usize].as_ref().expect("live material slot"),
                &[],
            );
            let base = meshes.bind(&mut pass, d.mesh, d.dynamic, &self.dynamic_buffer, Some(1));
            let first = d.mesh.first_index;
            pass.draw_indexed(first..first + d.mesh.index_count, base, i as u32..i as u32 + 1);
        }
        let mut bound = Bound3::default();
        for draw in game.filter(|d| d.selected) {
            self.game.draw(
                &mut pass,
                std::slice::from_ref(draw),
                &self.dynamic_buffer,
                &self.particle_buffer,
                &mut bound,
            );
        }
        drop(pass);
        mask.resolve(encoder);
    }
}
