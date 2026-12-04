//! Runtime-loaded SVG icons: [`OwnedIcon`] owns its name and body, and [`IconSource`] is either
//! kind of icon `rune::icon` draws.

use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use swash::zeno::Point;

use super::color::{Kind, kind_of};
use super::{icon_coverage_at, swapped, view_box};
use crate::Icon;

static NEXT_OWNED_ICON_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
struct OwnedIconInner {
    id: u64,
    name: String,
    view: f32,
    body: String,
    kind: Kind,
}

/// A runtime-loaded SVG icon with owned name and body. Cheaply cloned via `Arc`; each constructed
/// icon carries a unique cache identity so dropping and recreating one never collides in the atlas.
#[derive(Clone, Debug)]
pub struct OwnedIcon(Arc<OwnedIconInner>);

impl OwnedIcon {
    pub fn new(name: impl Into<String>, view: f32, body: impl Into<String>) -> Self {
        let body = body.into();
        let kind = classify(view, &body).unwrap_or_else(|| kind_of(&body));
        Self::with_kind(name.into(), view, body, kind)
    }

    pub fn try_new(name: impl Into<String>, view: f32, body: impl Into<String>) -> Option<Self> {
        let body = body.into();
        let kind = classify(view, &body)?;
        Some(Self::with_kind(name.into(), view, body, kind))
    }

    fn with_kind(name: String, view: f32, body: String, kind: Kind) -> Self {
        Self(Arc::new(OwnedIconInner { id: NEXT_OWNED_ICON_ID.fetch_add(1, Ordering::Relaxed), name, view, body, kind }))
    }

    pub fn name(&self) -> &str { &self.0.name }
    pub fn view(&self) -> f32 { self.0.view }
    pub fn body(&self) -> &str { &self.0.body }
    pub(crate) fn kind(&self) -> Kind { self.0.kind }
}

fn classify(view: f32, body: &str) -> Option<Kind> {
    if body.trim().is_empty() || view_box::resolve(body, view).is_none() {
        return None;
    }
    const PROBE_PX: u32 = 32;
    match kind_of(body) {
        Kind::Color => renders_svg(view, body, PROBE_PX, "").then_some(Kind::Color),
        Kind::ColorAndCurrent => renders_svg(view, body, PROBE_PX, "#ffffff").then_some(Kind::ColorAndCurrent),
        _ if icon_coverage_at(body, view, PROBE_PX, PROBE_PX as f32, Point::new(0.0, 0.0), 1.0).iter().any(|&c| c != 0) => Some(Kind::Mono),
        _ => renders_svg(view, body, PROBE_PX, "#ffffff")
            .then_some(if body.contains("currentColor") { Kind::ColorAndCurrent } else { Kind::Color }),
    }
}

#[cfg(feature = "svg")]
fn renders_svg(view: f32, body: &str, px: u32, current: &str) -> bool {
    let Some(vb) = view_box::resolve(body, view) else { return false };
    let body = if current.is_empty() { Cow::Borrowed(body) } else { Cow::Owned(body.replace("currentColor", current)) };
    let doc = view_box::svg_document(&body, vb, px);
    rune_image::svg_rgba(doc.as_bytes(), px).is_ok_and(|(_, _, rgba)| rgba.chunks_exact(4).any(|p| p[3] != 0))
}

#[cfg(not(feature = "svg"))]
fn renders_svg(_: f32, _: &str, _: u32, _: &str) -> bool {
    false
}

impl PartialEq for OwnedIcon {
    fn eq(&self, other: &Self) -> bool { self.0.id == other.0.id }
}

impl Eq for OwnedIcon {}

/// Either a compiled catalog [`Icon`] or a runtime-loaded [`OwnedIcon`].
#[derive(Clone, Debug)]
pub enum IconSource {
    Static(&'static Icon),
    Owned(OwnedIcon),
}

impl From<&'static Icon> for IconSource {
    fn from(icon: &'static Icon) -> Self { Self::Static(icon) }
}

impl From<&&'static Icon> for IconSource {
    fn from(icon: &&'static Icon) -> Self { Self::Static(*icon) }
}

impl From<OwnedIcon> for IconSource {
    fn from(icon: OwnedIcon) -> Self { Self::Owned(icon) }
}

impl From<&OwnedIcon> for IconSource {
    fn from(icon: &OwnedIcon) -> Self { Self::Owned(icon.clone()) }
}

impl PartialEq for IconSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Static(a), Self::Static(b)) => std::ptr::eq(*a, *b),
            (Self::Owned(a), Self::Owned(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for IconSource {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum IconId {
    Static(usize),
    Owned(u64),
}

impl IconSource {
    pub(crate) fn resolved(&self) -> Cow<'_, IconSource> {
        match self {
            Self::Static(i) => Cow::Owned(Self::Static(swapped(i))),
            Self::Owned(_) => Cow::Borrowed(self),
        }
    }

    pub(crate) fn id(&self) -> IconId {
        match self {
            Self::Static(i) => IconId::Static(*i as *const Icon as usize),
            Self::Owned(i) => IconId::Owned(i.0.id),
        }
    }

    #[doc(hidden)]
    pub fn as_static(&self) -> Option<&'static Icon> {
        match self {
            Self::Static(i) => Some(i),
            Self::Owned(_) => None,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Static(i) => i.name,
            Self::Owned(i) => i.name(),
        }
    }

    pub fn view(&self) -> f32 {
        match self {
            Self::Static(i) => i.view,
            Self::Owned(i) => i.view(),
        }
    }

    pub fn body(&self) -> &str {
        match self {
            Self::Static(i) => i.body,
            Self::Owned(i) => i.body(),
        }
    }
}

#[cfg(test)]
#[path = "fork_owned_tests.rs"]
mod fork_tests;
