//! A Wayland compositor that treats a window's decorations as WSLg's does, for the tests of what
//! they leave on its screen. WSLg's compositor is Weston 9 with its rdprail shell and pixman
//! renderer (microsoft/weston-mirror). Like Weston, it holds the buffer each surface last committed,
//! and reads it through the mapping its pool had at attach. Unlike Weston, it makes each surface a
//! Windows window of its own, and shows that window, with the last buffer the surface committed,
//! until the surface is destroyed: a surface unmapped with a NULL buffer stays on screen as it was.
#![allow(unsafe_code, dead_code)]

use std::collections::{HashMap, HashSet};
use std::os::fd::{AsRawFd, IntoRawFd};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use wayland_protocols::xdg::shell::server::{xdg_positioner, xdg_surface, xdg_toplevel, xdg_wm_base};
use wayland_server::backend::{ClientData, ClientId, DisconnectReason, ObjectId};
use wayland_server::protocol::{
    wl_buffer, wl_callback, wl_compositor, wl_region, wl_shm, wl_shm_pool, wl_subcompositor, wl_subsurface, wl_surface,
};
use wayland_server::{Client, DataInit, Dispatch, Display, DisplayHandle, GlobalDispatch, New, Resource};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::platform::wayland::EventLoopBuilderExtWayland;
use winit::window::{Window, WindowId};

pub use xdg_toplevel::State;

const SCALE: i32 = 2;

/// One configure the compositor sends the window: its size and states.
pub struct Configure {
    pub width: i32,
    pub height: i32,
    pub states: &'static [State],
}

/// What the compositor saw while one window answered each configure in turn.
#[derive(Debug)]
pub struct Record {
    /// For each configure, once the window had drawn for it: where each of its subsurfaces on screen
    /// (its decorations' parts) sat, bottom to top.
    pub parts_shown: Vec<Vec<(i32, i32)>>,
    /// Each resize of a pool while the compositor held one of its buffers.
    pub resizes_under_held_buffers: Vec<String>,
}

/// Opens one winit window against this compositor, sends it `configures` one after the other, each
/// once the window has drawn for the last, and closes it after the last.
pub fn run_window(configures: &'static [Configure]) -> Record {
    let (server_end, client_end) = UnixStream::pair().unwrap();
    let exit = Arc::new(Mutex::new(None));
    let compositor = std::thread::spawn({
        let exit = exit.clone();
        move || serve(server_end, configures, exit)
    });
    unsafe { std::env::set_var("WAYLAND_SOCKET", client_end.into_raw_fd().to_string()) };
    let event_loop = EventLoop::builder().with_wayland().with_any_thread(true).build().unwrap();
    *exit.lock().unwrap() = Some(event_loop.create_proxy());
    let mut app = OneWindow::default();
    event_loop.run_app(&mut app).unwrap();
    drop(app);
    let compositor = compositor.join().unwrap();
    Record { parts_shown: compositor.parts_shown, resizes_under_held_buffers: compositor.resizes_under_held_buffers }
}

#[derive(Default)]
struct OneWindow(Option<Window>);

impl ApplicationHandler for OneWindow {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.0.is_none() {
            self.0 = Some(event_loop.create_window(Window::default_attributes()).unwrap());
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, (): ()) {
        event_loop.exit();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

fn serve(
    server_end: UnixStream,
    configures: &'static [Configure],
    exit: Arc<Mutex<Option<EventLoopProxy<()>>>>,
) -> Compositor {
    let mut display = Display::<Compositor>::new().unwrap();
    let mut handle = display.handle();
    handle.create_global::<Compositor, wl_compositor::WlCompositor, ()>(6, ());
    handle.create_global::<Compositor, wl_subcompositor::WlSubcompositor, ()>(1, ());
    handle.create_global::<Compositor, wl_shm::WlShm, ()>(1, ());
    handle.create_global::<Compositor, xdg_wm_base::XdgWmBase, ()>(5, ());
    let connected = Arc::new(AtomicBool::new(true));
    handle.insert_client(server_end, Arc::new(Connected(connected.clone()))).unwrap();
    let mut compositor = Compositor { configures, exit, ..Compositor::default() };
    let fd = display.backend().poll_fd().as_raw_fd();
    while connected.load(Ordering::Acquire) {
        let mut readable = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut readable, 1, -1) };
        display.dispatch_clients(&mut compositor).unwrap();
        compositor.after_requests();
        display.flush_clients().unwrap();
    }
    compositor
}

struct Connected(Arc<AtomicBool>);

impl ClientData for Connected {
    fn disconnected(&self, _: ClientId, _: DisconnectReason) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(Default)]
struct Compositor {
    configures: &'static [Configure],
    exit: Arc<Mutex<Option<EventLoopProxy<()>>>>,
    window: Option<(xdg_toplevel::XdgToplevel, xdg_surface::XdgSurface, wl_surface::WlSurface)>,
    configured: usize,
    serial: u32,
    acked: bool,
    drew_since_ack: bool,
    subsurfaces: HashSet<ObjectId>,
    stack: Vec<ObjectId>,
    positions: HashMap<ObjectId, (i32, i32)>,
    attached: HashMap<ObjectId, Option<wl_buffer::WlBuffer>>,
    held: HashMap<ObjectId, wl_buffer::WlBuffer>,
    shown: HashSet<ObjectId>,
    parts_shown: Vec<Vec<(i32, i32)>>,
    resizes_under_held_buffers: Vec<String>,
}

impl Compositor {
    fn configure_next(&mut self) {
        let Some((toplevel, xdg_surface, _)) = &self.window else { return };
        let Configure { width, height, states } = &self.configures[self.configured];
        let states = states.iter().flat_map(|state| (*state as u32).to_ne_bytes()).collect();
        self.serial += 1;
        toplevel.configure(*width, *height, states);
        xdg_surface.configure(self.serial);
        self.configured += 1;
        self.acked = false;
        self.drew_since_ack = false;
    }

    fn commit(&mut self, surface: &wl_surface::WlSurface) {
        let id = surface.id();
        if let Some(attached) = self.attached.remove(&id) {
            if let Some(released) = self.held.remove(&id) {
                released.release();
            }
            if let Some(buffer) = attached {
                self.held.insert(id.clone(), buffer);
                self.shown.insert(id.clone());
            }
            self.drew_since_ack |= self.acked && self.subsurfaces.contains(&id);
        }
        let first_window_commit = self.configured == 0 && self.window.as_ref().is_some_and(|(_, _, window)| *window == *surface);
        if first_window_commit {
            if surface.version() >= 6 {
                surface.preferred_buffer_scale(SCALE);
            }
            self.configure_next();
        }
    }

    fn destroyed(&mut self, surface: &ObjectId) {
        self.attached.remove(surface);
        self.held.remove(surface);
        self.positions.remove(surface);
        self.shown.remove(surface);
        self.stack.retain(|stacked| stacked != surface);
        self.drew_since_ack |= self.acked && self.subsurfaces.remove(surface);
    }

    fn restack(&mut self, surface: &ObjectId, sibling: &ObjectId, above: bool) {
        self.stack.retain(|stacked| stacked != surface);
        let sibling = self.stack.iter().position(|stacked| stacked == sibling).map_or(self.stack.len(), |at| at + usize::from(above));
        self.stack.insert(sibling, surface.clone());
    }

    fn resize(&mut self, pool: &ObjectId, size: i32) {
        let held = self.held.values().filter(|buffer| buffer.data::<ObjectId>() == Some(pool)).count();
        if held > 0 {
            self.resizes_under_held_buffers.push(format!("a pool grew to {size} bytes under {held} held buffers"));
        }
    }

    fn after_requests(&mut self) {
        if !(self.acked && self.drew_since_ack) {
            return;
        }
        let shown = self.stack.iter().filter(|surface| self.shown.contains(surface));
        self.parts_shown.push(shown.map(|surface| self.positions.get(surface).copied().unwrap_or_default()).collect());
        self.acked = false;
        if self.configured < self.configures.len() {
            self.configure_next();
        } else if let Some(exit) = self.exit.lock().unwrap().as_ref() {
            exit.send_event(()).unwrap();
        }
    }
}

impl<I: Resource + 'static> GlobalDispatch<I, ()> for Compositor
where
    Compositor: Dispatch<I, ()>,
{
    fn bind(_: &mut Self, _: &DisplayHandle, _: &Client, resource: New<I>, _: &(), data_init: &mut DataInit<'_, Self>) {
        data_init.init(resource, ());
    }
}

impl Dispatch<wl_compositor::WlCompositor, ()> for Compositor {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &wl_compositor::WlCompositor,
        request: wl_compositor::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_compositor::Request::CreateSurface { id } => {
                data_init.init(id, ());
            }
            wl_compositor::Request::CreateRegion { id } => {
                data_init.init(id, ());
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_surface::WlSurface, ()> for Compositor {
    fn request(
        compositor: &mut Self,
        _: &Client,
        surface: &wl_surface::WlSurface,
        request: wl_surface::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_surface::Request::Attach { buffer, .. } => {
                compositor.attached.insert(surface.id(), buffer);
            }
            wl_surface::Request::Frame { callback } => data_init.init(callback, ()).done(0),
            wl_surface::Request::Commit => compositor.commit(surface),
            _ => {}
        }
    }

    fn destroyed(compositor: &mut Self, _: ClientId, surface: &wl_surface::WlSurface, _: &()) {
        compositor.destroyed(&surface.id());
    }
}

impl Dispatch<wl_shm::WlShm, ()> for Compositor {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &wl_shm::WlShm,
        request: wl_shm::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        if let wl_shm::Request::CreatePool { id, .. } = request {
            data_init.init(id, ());
        }
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for Compositor {
    fn request(
        compositor: &mut Self,
        _: &Client,
        pool: &wl_shm_pool::WlShmPool,
        request: wl_shm_pool::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_shm_pool::Request::CreateBuffer { id, .. } => {
                data_init.init(id, pool.id());
            }
            wl_shm_pool::Request::Resize { size } => compositor.resize(&pool.id(), size),
            _ => {}
        }
    }
}

impl Dispatch<wl_buffer::WlBuffer, ObjectId> for Compositor {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &wl_buffer::WlBuffer,
        _: wl_buffer::Request,
        _: &ObjectId,
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
    }

    fn destroyed(compositor: &mut Self, _: ClientId, buffer: &wl_buffer::WlBuffer, _: &ObjectId) {
        compositor.held.retain(|_, held| held != buffer);
    }
}

impl Dispatch<wl_subcompositor::WlSubcompositor, ()> for Compositor {
    fn request(
        compositor: &mut Self,
        _: &Client,
        _: &wl_subcompositor::WlSubcompositor,
        request: wl_subcompositor::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        if let wl_subcompositor::Request::GetSubsurface { id, surface, .. } = request {
            compositor.subsurfaces.insert(surface.id());
            compositor.stack.push(surface.id());
            data_init.init(id, surface.id());
        }
    }
}

impl Dispatch<wl_subsurface::WlSubsurface, ObjectId> for Compositor {
    fn request(
        compositor: &mut Self,
        _: &Client,
        _: &wl_subsurface::WlSubsurface,
        request: wl_subsurface::Request,
        surface: &ObjectId,
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_subsurface::Request::SetPosition { x, y } => {
                compositor.positions.insert(surface.clone(), (x, y));
            }
            wl_subsurface::Request::PlaceAbove { sibling } => compositor.restack(surface, &sibling.id(), true),
            wl_subsurface::Request::PlaceBelow { sibling } => compositor.restack(surface, &sibling.id(), false),
            _ => {}
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for Compositor {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &xdg_wm_base::XdgWmBase,
        request: xdg_wm_base::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            xdg_wm_base::Request::CreatePositioner { id } => {
                data_init.init(id, ());
            }
            xdg_wm_base::Request::GetXdgSurface { id, surface } => {
                data_init.init(id, surface);
            }
            _ => {}
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, wl_surface::WlSurface> for Compositor {
    fn request(
        compositor: &mut Self,
        _: &Client,
        xdg_surface: &xdg_surface::XdgSurface,
        request: xdg_surface::Request,
        window: &wl_surface::WlSurface,
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            xdg_surface::Request::GetToplevel { id } => {
                let toplevel = data_init.init(id, ());
                compositor.window = Some((toplevel, xdg_surface.clone(), window.clone()));
            }
            xdg_surface::Request::AckConfigure { serial } => compositor.acked = serial == compositor.serial,
            _ => {}
        }
    }
}

macro_rules! ignores_requests {
    ($($interface:ty),*) => {$(
        impl Dispatch<$interface, ()> for Compositor {
            fn request(
                _: &mut Self,
                _: &Client,
                _: &$interface,
                _: <$interface as Resource>::Request,
                _: &(),
                _: &DisplayHandle,
                _: &mut DataInit<'_, Self>,
            ) {
            }
        }
    )*};
}

ignores_requests!(
    wl_region::WlRegion,
    wl_callback::WlCallback,
    xdg_positioner::XdgPositioner,
    xdg_toplevel::XdgToplevel
);
