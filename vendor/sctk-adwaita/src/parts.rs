use smithay_client_toolkit::reexports::client::{
    backend::ObjectId,
    protocol::{wl_subsurface::WlSubsurface, wl_surface::WlSurface},
    Dispatch, Proxy, QueueHandle,
};

use smithay_client_toolkit::{
    compositor::SurfaceData,
    subcompositor::{SubcompositorState, SubsurfaceData},
};

use crate::theme::{BORDER_SIZE, CORNER_RADIUS, HEADER_SIZE, RESIZE_HANDLE_SIZE};
use crate::{pointer::Location, wl_typed::WlTyped};

/// The bottom part's input zone, which is its resize handle: it starts at the window's bottom
/// edge, not at the part's top, since the part reaches a corner radius above the edge and must not
/// take input there from the content.
pub(crate) fn bottom_input_rect(surface_width: u32) -> Rect {
    Rect {
        x: BORDER_SIZE as i32 - RESIZE_HANDLE_SIZE as i32,
        y: CORNER_RADIUS as i32,
        width: surface_width
            .saturating_sub(BORDER_SIZE * 2)
            .saturating_add(RESIZE_HANDLE_SIZE * 2),
        height: RESIZE_HANDLE_SIZE,
    }
}

/// The decoration's 'parts'.
#[derive(Debug)]
pub struct DecorationParts {
    parts: [Part; 5],
}

impl DecorationParts {
    // XXX keep in sync with `Self;:new`.
    // Order is important. The lower the number, the earlier the part gets drawn.
    // Because the header can overlap other parts, we draw it last.
    pub const TOP: usize = 0;
    pub const LEFT: usize = 1;
    pub const RIGHT: usize = 2;
    pub const BOTTOM: usize = 3;
    pub const HEADER: usize = 4;

    /// The parts, each without a surface until `Self::show` shows it.
    pub fn new() -> Self {
        // XXX the order must be in sync with associated constants.
        let parts = [
            // Top.
            Part::new(
                Rect {
                    x: -(BORDER_SIZE as i32),
                    y: -(HEADER_SIZE as i32 + BORDER_SIZE as i32),
                    width: 0, // Defined by `Self::resize`.
                    height: BORDER_SIZE,
                },
                Some(Rect {
                    x: BORDER_SIZE as i32 - RESIZE_HANDLE_SIZE as i32,
                    y: BORDER_SIZE as i32 - RESIZE_HANDLE_SIZE as i32,
                    width: 0, // Defined by `Self::resize`.
                    height: RESIZE_HANDLE_SIZE,
                }),
            ),
            // Left.
            Part::new(
                Rect {
                    x: -(BORDER_SIZE as i32),
                    y: -(HEADER_SIZE as i32),
                    width: BORDER_SIZE,
                    height: 0, // Defined by `Self::resize`.
                },
                Some(Rect {
                    x: BORDER_SIZE as i32 - RESIZE_HANDLE_SIZE as i32,
                    y: 0,
                    width: RESIZE_HANDLE_SIZE,
                    height: 0, // Defined by `Self::resize`.
                }),
            ),
            // Right.
            Part::new(
                Rect {
                    x: 0, // Defined by `Self::resize`.
                    y: -(HEADER_SIZE as i32),
                    width: BORDER_SIZE,
                    height: 0, // Defined by `Self::resize`.
                },
                Some(Rect {
                    x: 0,
                    y: 0,
                    width: RESIZE_HANDLE_SIZE,
                    height: 0, // Defined by `Self::resize`.
                }),
            ),
            // Bottom.
            Part::new(
                Rect {
                    x: -(BORDER_SIZE as i32),
                    y: 0,     // Defined by `Self::resize`.
                    width: 0, // Defined by `Self::resize`.
                    // Reaches above the window's bottom edge, so the visible border can follow the
                    // rounded corners the content leaves it (`Self::resize`).
                    height: BORDER_SIZE + CORNER_RADIUS,
                },
                Some(bottom_input_rect(0)),
            ),
            // Header.
            Part::new(
                Rect {
                    x: 0,
                    y: -(HEADER_SIZE as i32),
                    width: 0, // Defined by `Self::resize`.
                    height: HEADER_SIZE,
                },
                None,
            ),
        ];

        Self { parts }
    }

    /// The parts on screen, with their surfaces.
    pub fn shown(&self) -> impl Iterator<Item = (usize, &Part, &PartSurface)> {
        self.parts
            .iter()
            .enumerate()
            .filter_map(|(idx, part)| Some((idx, part, part.surface.as_ref()?)))
    }

    /// Gives a surface to each part `shown` keeps, and destroys the surface of every other: a hidden
    /// part has none. WSLg's compositor shows a surface until it is destroyed, so a part hidden with a
    /// NULL buffer stayed on screen where the window had been. A part made while a later one is shown
    /// goes below it, as the parts are stacked in order.
    pub fn show<State>(
        &mut self,
        shown: impl Fn(usize) -> bool,
        base_surface: &WlTyped<WlSurface, SurfaceData>,
        subcompositor: &SubcompositorState,
        queue_handle: &QueueHandle<State>,
    ) where
        State: Dispatch<WlSurface, SurfaceData> + Dispatch<WlSubsurface, SubsurfaceData> + 'static,
    {
        for idx in 0..self.parts.len() {
            if !shown(idx) {
                self.parts[idx].surface = None;
            } else if self.parts[idx].surface.is_none() {
                let surface = PartSurface::new(base_surface, subcompositor, queue_handle);
                if let Some(above) = self.parts[idx + 1..]
                    .iter()
                    .find_map(|part| part.surface.as_ref())
                {
                    surface.subsurface.place_below(&above.surface);
                }
                self.parts[idx].surface = Some(surface);
            }
        }
    }

    // These unwraps are guaranteed to succeed because the affected options are filled above
    // and then never emptied afterwards.
    #[allow(clippy::unwrap_used)]
    pub fn resize(&mut self, width: u32, height: u32) {
        self.parts[Self::HEADER].surface_rect.width = width;

        self.parts[Self::BOTTOM].surface_rect.width = width + 2 * BORDER_SIZE;
        // `CORNER_RADIUS` above the window's bottom edge, where its rounded corners are: the
        // visible border is drawn in that part of it.
        self.parts[Self::BOTTOM].surface_rect.y = height as i32 - CORNER_RADIUS as i32;
        *self.parts[Self::BOTTOM].input_rect.as_mut().unwrap() =
            bottom_input_rect(self.parts[Self::BOTTOM].surface_rect.width);

        self.parts[Self::TOP].surface_rect.width = self.parts[Self::BOTTOM].surface_rect.width;
        self.parts[Self::TOP].input_rect.as_mut().unwrap().width =
            self.parts[Self::TOP].surface_rect.width - (BORDER_SIZE * 2) + (RESIZE_HANDLE_SIZE * 2);

        self.parts[Self::LEFT].surface_rect.height = height + HEADER_SIZE;
        self.parts[Self::LEFT].input_rect.as_mut().unwrap().height =
            self.parts[Self::LEFT].surface_rect.height;

        self.parts[Self::RIGHT].surface_rect.height = self.parts[Self::LEFT].surface_rect.height;
        self.parts[Self::RIGHT].surface_rect.x = width as i32;
        self.parts[Self::RIGHT].input_rect.as_mut().unwrap().height =
            self.parts[Self::RIGHT].surface_rect.height;
    }

    pub fn header(&self) -> &Part {
        &self.parts[Self::HEADER]
    }

    pub fn side_height(&self) -> u32 {
        self.parts[Self::LEFT].surface_rect.height
    }

    pub fn find_surface(&self, surface: &ObjectId) -> Location {
        let pos = match self.parts.iter().position(|part| {
            part.surface
                .as_ref()
                .is_some_and(|part| &part.surface.id() == surface)
        }) {
            Some(pos) => pos,
            None => return Location::None,
        };

        match pos {
            Self::HEADER => Location::Head,
            Self::TOP => Location::Top,
            Self::BOTTOM => Location::Bottom,
            Self::LEFT => Location::Left,
            Self::RIGHT => Location::Right,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug)]
pub struct Part {
    /// `None` while the part is hidden.
    surface: Option<PartSurface>,

    /// Positioned relative to the main surface.
    pub surface_rect: Rect,
    /// Positioned relative to the local surface, aka. `surface_rect`.
    ///
    /// `None` if it fully covers `surface_rect`.
    pub input_rect: Option<Rect>,
}

impl Part {
    fn new(surface_rect: Rect, input_rect: Option<Rect>) -> Part {
        Part {
            surface: None,
            surface_rect,
            input_rect,
        }
    }
}

/// A shown part's surface, a subsurface of the window's.
#[derive(Debug)]
pub struct PartSurface {
    pub surface: WlTyped<WlSurface, SurfaceData>,
    pub subsurface: WlTyped<WlSubsurface, SubsurfaceData>,
}

impl PartSurface {
    fn new<State>(
        parent: &WlTyped<WlSurface, SurfaceData>,
        subcompositor: &SubcompositorState,
        queue_handle: &QueueHandle<State>,
    ) -> PartSurface
    where
        State: Dispatch<WlSurface, SurfaceData> + Dispatch<WlSubsurface, SubsurfaceData> + 'static,
    {
        let (subsurface, surface) =
            subcompositor.create_subsurface(parent.inner().clone(), queue_handle);

        let subsurface = WlTyped::wrap::<State>(subsurface);
        let surface = WlTyped::wrap::<State>(surface);

        // Sync with the parent surface.
        subsurface.set_sync();

        PartSurface {
            surface,
            subsurface,
        }
    }
}

impl Drop for PartSurface {
    fn drop(&mut self) {
        self.subsurface.destroy();
        self.surface.destroy();
    }
}
