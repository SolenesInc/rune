use crate::compose::Compositor;
use crate::runtime::{Runtime, RuntimeCore};

/// Whether a compositor draws motion of its own (`Compositor::animating`): its window never
/// rests, and a due timer draws.
#[cfg(test)]
pub(in crate::window) fn composing<S: 'static>(comp: Option<&dyn Compositor<S>>) -> bool {
    comp.is_some_and(|c| c.animating())
}

/// Whether a compositor would draw anything new of its own next frame: it animates, or says so
/// (`Compositor::redraws`). Its window's quiet frame then presents.
pub(crate) fn redrawing<S: 'static>(comp: Option<&dyn Compositor<S>>, rt: &Runtime<S>) -> bool {
    comp.is_some_and(|c| c.animating() || c.redraws(rt))
}

/// What an idle window's last frame drew. A timer or a key that wakes the window builds a frame
/// before taking a drawable; when it would draw these same pixels, and a compositor would draw
/// nothing new of its own (`Compositor::redraws`), nothing is acquired or presented.
pub(crate) struct Presented {
    instances: Vec<crate::render::Instance>,
    surfaces: Vec<crate::native_surface::SurfaceStamp>,
    clear: [f32; 4],
    size: (u32, u32),
    format: wgpu::TextureFormat,
    srgb: bool,
    scale: f32,
    transparent: bool,
    atlas_rasterized: u64,
    atlas_resets: u64,
}

impl Presented {
    /// After a frame: whether the window goes idle, and the frame it rests on until anything
    /// asks for another. `moving`: motion, a compositor or a window frame in flight; `next_tick`:
    /// the running display link's next tick; `rests`: the window may rest on this frame (shown,
    /// and no trace counting frames). A frame that left work for the next one doesn't settle:
    /// a compositor may update or invalidate the state while it draws.
    #[cfg(test)]
    #[inline(always)]
    pub(in crate::window) fn settle<S: 'static>(this: &mut Option<Self>, rt: &Runtime<S>, config: &wgpu::SurfaceConfiguration,
        moving: bool, next_tick: Option<crate::time::Instant>, rests: bool) -> bool {
        Self::settle_core(this, rt.core(), config, moving, next_tick, rests)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn settle_core(this: &mut Option<Self>, rt: &RuntimeCore, config: &wgpu::SurfaceConfiguration,
        moving: bool, next_tick: Option<crate::time::Instant>, rests: bool) -> bool {
        let idle = !(moving || rt.stale() || rt.live_pending() || rt.text.async_fallbacks_ready() || rt.host.window_frame.is_some()
            || rt.has_pending_frame_captures()
            || rt.has_pending_subtree_captures()
            || rt.has_pending_after_presented()
            || super::pacing::timer_wants_frame_core(rt, next_tick));
        if idle && rests { Self::record_core(this, rt, config) } else { *this = None }
        idle
    }

    #[cfg_attr(not(test), allow(dead_code))]
    #[inline(always)]
    pub(crate) fn record<S: 'static>(this: &mut Option<Self>, rt: &Runtime<S>, config: &wgpu::SurfaceConfiguration) {
        Self::record_core(this, rt.core(), config);
    }

    pub(crate) fn record_core(this: &mut Option<Self>, rt: &RuntimeCore, config: &wgpu::SurfaceConfiguration) {
        let (clear, size, srgb, scale, transparent) = (rt.clear_color(), (config.width, config.height), rt.srgb_blend(), rt.env.scale, rt.transparent);
        let (atlas_rasterized, atlas_resets) = (rt.text.atlas.rasterized(), rt.text.atlas.resets());
        let p = this.get_or_insert_with(|| Self {
            instances: Vec::new(), surfaces: Vec::new(), clear, size, format: config.format, srgb, scale, transparent,
            atlas_rasterized, atlas_resets,
        });
        p.surfaces.clear();
        p.instances.clone_from(&rt.instances);
        p.surfaces.extend(rt.surfaces.iter().map(crate::native_surface::SurfaceDraw::stamp));
        (p.clear, p.size, p.format, p.srgb, p.scale, p.transparent, p.atlas_rasterized, p.atlas_resets) =
            (clear, size, config.format, srgb, scale, transparent, atlas_rasterized, atlas_resets);
    }

    /// Whether a frame a timer or a key asked for, which `rt` built before taking a drawable, can
    /// go without one: nothing moves or waits, no timer wants the display link's next tick
    /// (`next_tick`), it draws what this frame did, and a compositor would draw nothing new
    /// (`redrawing`).
    #[cfg_attr(not(test), allow(dead_code))]
    #[inline(always)]
    pub(crate) fn unchanged<S: 'static>(&self, rt: &Runtime<S>, config: &wgpu::SurfaceConfiguration, animating: bool,
        next_tick: Option<crate::time::Instant>, comp: Option<&dyn Compositor<S>>) -> bool {
        self.unchanged_core(rt.core(), config, animating, next_tick, redrawing(comp, rt))
    }

    pub(crate) fn unchanged_core(&self, rt: &RuntimeCore, config: &wgpu::SurfaceConfiguration, animating: bool,
        next_tick: Option<crate::time::Instant>, comp_redraws: bool) -> bool {
        !animating && !comp_redraws && !rt.has_pending_input() && !rt.live_pending() && !rt.text.async_fallbacks_ready() && rt.host.window_frame.is_none()
            && !rt.has_pending_frame_captures()
            && !rt.has_pending_subtree_captures()
            && !rt.has_pending_after_presented()
            && !super::pacing::timer_wants_frame_core(rt, next_tick) && self.same_core(rt, config)
    }

    /// Whether `rt`'s built frame draws what this one did: the same instances and
    /// `SurfaceDraw` stamps into the same surface, with no glyph or image upload waiting, and
    /// nothing drawn outside them but a compositor's (native materials).
    #[cfg(test)]
    #[inline(always)]
    pub(in crate::window) fn same<S: 'static>(&self, rt: &Runtime<S>, config: &wgpu::SurfaceConfiguration) -> bool {
        self.same_core(rt.core(), config)
    }

    fn same_core(&self, rt: &RuntimeCore, config: &wgpu::SurfaceConfiguration) -> bool {
        let atlas = &rt.text.atlas;
        self.size == (config.width, config.height) && self.format == config.format && self.srgb == rt.srgb_blend()
            && self.scale == rt.env.scale && self.clear == rt.clear_color() && self.transparent == rt.transparent
            && rt.paint.materials().is_empty()
            && self.surfaces.len() == rt.surfaces.len()
            && self.surfaces.iter().zip(&rt.surfaces).all(|(shown, draw)| *shown == draw.stamp())
            && self.atlas_rasterized == atlas.rasterized() && self.atlas_resets == atlas.resets()
            && atlas.dirty.is_none() && atlas.pages.iter().all(|p| p.dirty.is_none()) && !atlas.has_pending_fills()
            && rt.images.pages.iter().all(|p| p.dirty.is_none())
            && bytemuck::cast_slice::<_, u8>(&self.instances) == bytemuck::cast_slice::<_, u8>(&rt.instances)
    }
}

#[cfg(test)]
#[path = "presented_tests.rs"]
mod tests;
