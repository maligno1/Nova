//! Experimental nested NOVA Wayland compositor.
//!
//! This is the first protocol/rendering prototype. It runs inside an existing
//! graphical session using Smithay's Winit backend; it is not yet the native
//! DRM/VT compositor used by the live ISO.

use std::{os::unix::io::OwnedFd, sync::Arc, time::Instant};

use smithay::{
    backend::{
        input::{
            AbsolutePositionEvent, Axis, AxisSource, Event, InputEvent, KeyboardKeyEvent,
            PointerAxisEvent, PointerButtonEvent, PointerMotionEvent,
        },
        renderer::{Color32F, Frame, Renderer, gles::GlesRenderer, utils::draw_render_elements},
        winit::{self, WinitEvent},
    },
    delegate_compositor, delegate_data_device, delegate_layer_shell, delegate_output,
    delegate_seat, delegate_shm, delegate_xdg_shell,
    desktop::{LayerSurface, Space, Window, WindowSurfaceType, layer_map_for_output},
    input::{
        Seat, SeatHandler, SeatState,
        keyboard::{FilterResult, XkbConfig},
        pointer::{AxisFrame, ButtonEvent, MotionEvent, PointerHandle},
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::wayland_server::{Display, protocol::wl_seat},
    utils::{Logical, Point, Rectangle, SERIAL_COUNTER, Serial, Size, Transform},
    wayland::{
        buffer::BufferHandler,
        compositor::{
            CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes,
            TraversalAction, get_parent, is_sync_subsurface, with_surface_tree_downward,
        },
        output::OutputHandler,
        selection::{
            SelectionHandler,
            data_device::{
                ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
            },
        },
        shell::wlr_layer::{
            Layer, LayerSurface as WlrLayerSurface, LayerSurfaceData, WlrLayerShellHandler,
            WlrLayerShellState,
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        shm::{ShmHandler, ShmState},
    },
};
use wayland_protocols::xdg::shell::server::xdg_toplevel;
use wayland_server::{
    Client, ListeningSocket,
    backend::{ClientData, ClientId, DisconnectReason},
    protocol::{wl_buffer, wl_output, wl_pointer, wl_surface::WlSurface},
};

const WORKSPACE_COUNT: usize = 4;

struct NovaState {
    compositor_state: CompositorState,
    xdg_shell_state: XdgShellState,
    layer_shell_state: WlrLayerShellState,
    output: Output,
    shm_state: ShmState,
    seat_state: SeatState<Self>,
    data_device_state: DataDeviceState,
    seat: Seat<Self>,
    pointer: PointerHandle<Self>,
    space: Space<Window>,
    managed_windows: Vec<ManagedWindow>,
    active_workspace: usize,
    workspace_focus: Vec<Option<WlSurface>>,
    window_drag: Option<WindowDrag>,
    window_resize: Option<WindowResize>,
    last_pointer_button: Option<(Serial, u32)>,
}

struct ManagedWindow {
    window: Window,
    workspace: usize,
    location: Point<i32, Logical>,
}

struct WindowDrag {
    window: Window,
    pointer_origin: Point<f64, Logical>,
    window_origin: Point<i32, Logical>,
}

struct WindowResize {
    surface: ToplevelSurface,
    window: Window,
    pointer_origin: Point<f64, Logical>,
    window_origin: Point<i32, Logical>,
    initial_size: Size<i32, Logical>,
    edges: xdg_toplevel::ResizeEdge,
}

#[derive(Default)]
struct NovaClientState {
    compositor_state: CompositorClientState,
}

impl ClientData for NovaClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {
        tracing::info!("NOVA: Wayland client disconnected");
    }
}

impl BufferHandler for NovaState {
    fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {}
}

impl OutputHandler for NovaState {}

impl WlrLayerShellHandler for NovaState {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.layer_shell_state
    }

    fn new_layer_surface(
        &mut self,
        surface: WlrLayerSurface,
        requested_output: Option<wl_output::WlOutput>,
        _layer: Layer,
        namespace: String,
    ) {
        let output = requested_output
            .as_ref()
            .and_then(Output::from_resource)
            .unwrap_or_else(|| self.output.clone());
        let mut map = layer_map_for_output(&output);
        if let Err(error) = map.map_layer(&LayerSurface::new(surface, namespace.clone())) {
            tracing::error!(namespace, %error, "NOVA: failed to map layer surface");
        } else {
            tracing::info!(namespace, "NOVA: mapped layer surface");
        }
    }

    fn layer_destroyed(&mut self, surface: WlrLayerSurface) {
        let mut map = layer_map_for_output(&self.output);
        if let Some(layer) = map
            .layers()
            .find(|layer| layer.layer_surface() == &surface)
            .cloned()
        {
            map.unmap_layer(&layer);
            tracing::info!(
                namespace = layer.namespace(),
                "NOVA: unmapped layer surface"
            );
        }
    }
}

impl XdgShellHandler for NovaState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        let window = Window::new_wayland_window(surface.clone());
        let offset = i32::try_from(self.space.elements().count()).unwrap_or(0) * 48;
        let location = Point::<i32, Logical>::from((offset, offset));
        self.space.map_element(window.clone(), location, true);
        self.managed_windows.push(ManagedWindow {
            window,
            workspace: self.active_workspace,
            location,
        });
        surface.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Activated);
        });
        surface.send_configure();

        // Give the newly mapped toplevel keyboard focus. Pointer hit-testing
        // and multi-window stacking are implemented in a later milestone.
        self.focus_window(surface.wl_surface().clone(), SERIAL_COUNTER.next_serial());
        tracing::info!("NOVA: new Wayland toplevel focused");
    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}
    fn grab(
        &mut self,
        _surface: PopupSurface,
        _seat: wl_seat::WlSeat,
        _serial: smithay::utils::Serial,
    ) {
    }
    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
    }

    fn resize_request(
        &mut self,
        surface: ToplevelSurface,
        _seat: wl_seat::WlSeat,
        serial: smithay::utils::Serial,
        edges: xdg_toplevel::ResizeEdge,
    ) {
        if self.last_pointer_button != Some((serial, 0x110)) {
            tracing::warn!("NOVA: rejected resize request without matching left-button press");
            return;
        }
        let Some(window) = self
            .space
            .elements()
            .find(|window| {
                window
                    .toplevel()
                    .is_some_and(|toplevel| toplevel.wl_surface() == surface.wl_surface())
            })
            .cloned()
        else {
            tracing::warn!("NOVA: ignored resize request for an unmapped toplevel");
            return;
        };
        let Some(window_origin) = self.space.element_location(&window) else {
            return;
        };
        let geometry = window.geometry();
        self.window_drag = None;
        self.window_resize = Some(WindowResize {
            surface,
            window,
            pointer_origin: self.pointer.current_location(),
            window_origin,
            initial_size: geometry.size,
            edges,
        });
        tracing::info!("NOVA: started interactive xdg toplevel resize");
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        let focused_surface = self
            .seat
            .get_keyboard()
            .and_then(|keyboard| keyboard.current_focus());
        let was_focused = focused_surface
            .as_ref()
            .is_some_and(|focused| focused == surface.wl_surface());
        let destroyed_surface = surface.wl_surface().clone();
        for remembered in &mut self.workspace_focus {
            if remembered.as_ref() == Some(&destroyed_surface) {
                *remembered = None;
            }
        }
        let window = self
            .space
            .elements()
            .find(|window| {
                window
                    .toplevel()
                    .is_some_and(|toplevel| toplevel.wl_surface() == surface.wl_surface())
            })
            .cloned();

        if let Some(window) = window {
            self.space.unmap_elem(&window);
            self.managed_windows
                .retain(|managed| managed.window != window);
            if self
                .window_drag
                .as_ref()
                .is_some_and(|drag| drag.window == window)
            {
                self.window_drag = None;
            }
            if self
                .window_resize
                .as_ref()
                .is_some_and(|resize| resize.window == window)
            {
                self.window_resize = None;
            }
            tracing::info!("NOVA: Wayland toplevel unmapped");

            if was_focused {
                let next_focus = self
                    .managed_windows
                    .iter()
                    .find(|managed| managed.workspace == self.active_workspace)
                    .and_then(|managed| managed.window.toplevel())
                    .map(|toplevel| toplevel.wl_surface().clone());
                if let Some(next_focus) = next_focus {
                    self.focus_window(next_focus, SERIAL_COUNTER.next_serial());
                } else if let Some(keyboard) = self.seat.get_keyboard() {
                    keyboard.set_focus(self, None, SERIAL_COUNTER.next_serial());
                }
            }
        }
    }
}

impl SelectionHandler for NovaState {
    type SelectionUserData = ();
}

impl DataDeviceHandler for NovaState {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl ClientDndGrabHandler for NovaState {}
impl ServerDndGrabHandler for NovaState {
    fn send(&mut self, _mime_type: String, _fd: OwnedFd, _seat: Seat<Self>) {}
}

impl CompositorHandler for NovaState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<NovaClientState>()
            .expect("NOVA client state")
            .compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        smithay::backend::renderer::utils::on_commit_buffer_handler::<Self>(surface);
        tracing::info!("NOVA: Wayland surface committed");

        // Layer-shell clients must receive their initial configure only after
        // the first surface commit. Arrange the output first so exclusive
        // zones and the compositor-selected surface size are respected.
        let layer = {
            let mut map = layer_map_for_output(&self.output);
            map.arrange();
            map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)
                .cloned()
        };
        if let Some(layer) = layer {
            let initial_configure_sent =
                smithay::wayland::compositor::with_states(surface, |states| {
                    states
                        .data_map
                        .get::<LayerSurfaceData>()
                        .map(|data| data.lock().unwrap().initial_configure_sent)
                        .unwrap_or(false)
                });
            if !initial_configure_sent {
                layer.layer_surface().send_configure();
            }
        }

        if !is_sync_subsurface(surface) {
            let mut root = surface.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            if let Some(window) = self
                .space
                .elements()
                .find(|window| {
                    window
                        .toplevel()
                        .is_some_and(|toplevel| toplevel.wl_surface() == &root)
                })
                .cloned()
            {
                window.on_commit();
            }
        }
    }
}

impl ShmHandler for NovaState {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl SeatHandler for NovaState {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}
    fn cursor_image(
        &mut self,
        _seat: &Seat<Self>,
        _image: smithay::input::pointer::CursorImageStatus,
    ) {
    }
}

impl NovaState {
    fn update_window_resize(&mut self, pointer_location: Point<f64, Logical>) {
        let Some(resize) = self.window_resize.as_ref() else {
            return;
        };
        let (surface, window, pointer_origin, window_origin, initial_size, edges) = (
            resize.surface.clone(),
            resize.window.clone(),
            resize.pointer_origin,
            resize.window_origin,
            resize.initial_size,
            resize.edges,
        );
        let delta = Point::<f64, Logical>::from((
            pointer_location.x - pointer_origin.x,
            pointer_location.y - pointer_origin.y,
        ))
        .to_i32_round::<i32>();
        let (size, location) = resized_window_geometry(initial_size, window_origin, delta, edges);
        surface.with_pending_state(|state| state.size = Some(size));
        surface.send_configure();
        self.space.map_element(window.clone(), location, false);
        self.update_managed_window_location(&window, location);
    }

    fn update_window_drag(&mut self, pointer_location: Point<f64, Logical>) {
        let Some(drag) = self.window_drag.as_ref() else {
            return;
        };
        let (window, pointer_origin, window_origin) =
            (drag.window.clone(), drag.pointer_origin, drag.window_origin);

        let delta = Point::<f64, Logical>::from((
            pointer_location.x - pointer_origin.x,
            pointer_location.y - pointer_origin.y,
        ))
        .to_i32_round::<i32>();
        let target =
            Point::<i32, Logical>::from((window_origin.x + delta.x, window_origin.y + delta.y));
        self.space.map_element(window.clone(), target, false);
        self.update_managed_window_location(&window, target);
        tracing::info!(
            x = target.x,
            y = target.y,
            "NOVA: moved window with Alt+left drag"
        );
    }

    fn focus_window(&mut self, surface: WlSurface, serial: smithay::utils::Serial) {
        let target = self
            .space
            .elements()
            .find(|window| {
                window
                    .toplevel()
                    .is_some_and(|toplevel| toplevel.wl_surface() == &surface)
            })
            .cloned();

        if let Some(target) = target {
            if let Some(managed) = self
                .managed_windows
                .iter()
                .find(|managed| managed.window == target)
                && let Some(remembered) = self.workspace_focus.get_mut(managed.workspace)
            {
                *remembered = Some(surface.clone());
            }
            let windows = self.space.elements().cloned().collect::<Vec<_>>();
            for window in windows {
                if window.set_activated(window == target)
                    && let Some(toplevel) = window.toplevel()
                {
                    toplevel.send_configure();
                }
            }
            self.space.raise_element(&target, true);
        }

        if let Some(keyboard) = self.seat.get_keyboard() {
            keyboard.set_focus(self, Some(surface), serial);
        }
    }

    fn update_managed_window_location(&mut self, window: &Window, location: Point<i32, Logical>) {
        if let Some(managed) = self
            .managed_windows
            .iter_mut()
            .find(|managed| managed.window == *window)
        {
            managed.location = location;
        }
    }

    fn switch_workspace(&mut self, workspace: usize) {
        if workspace >= WORKSPACE_COUNT || workspace == self.active_workspace {
            return;
        }
        self.active_workspace = workspace;
        let placements = self
            .managed_windows
            .iter()
            .map(|managed| {
                (
                    managed.window.clone(),
                    managed.workspace == workspace,
                    managed.location,
                )
            })
            .collect::<Vec<_>>();
        for (window, visible, location) in placements {
            let target = if visible {
                location
            } else {
                Point::<i32, Logical>::from((-100_000, -100_000))
            };
            self.space.map_element(window, target, false);
        }

        let workspace_windows = self
            .managed_windows
            .iter()
            .filter(|managed| managed.workspace == workspace)
            .map(|managed| managed.window.clone())
            .collect::<Vec<_>>();
        let remembered_index = self
            .workspace_focus
            .get(workspace)
            .and_then(Option::as_ref)
            .and_then(|remembered| {
                workspace_windows.iter().position(|window| {
                    window
                        .toplevel()
                        .is_some_and(|toplevel| toplevel.wl_surface() == remembered)
                })
            });
        let next_focus = workspace_focus_index(remembered_index, workspace_windows.len())
            .and_then(|index| workspace_windows[index].toplevel())
            .map(|toplevel| toplevel.wl_surface().clone());
        if let Some(surface) = next_focus {
            self.focus_window(surface, SERIAL_COUNTER.next_serial());
        } else {
            // An empty workspace must not leave the previous workspace's
            // toplevel marked as activated after keyboard focus is cleared.
            let windows = self.space.elements().cloned().collect::<Vec<_>>();
            for window in windows {
                if window.set_activated(false)
                    && let Some(toplevel) = window.toplevel()
                {
                    toplevel.send_configure();
                }
            }
            if let Some(keyboard) = self.seat.get_keyboard() {
                keyboard.set_focus(self, None, SERIAL_COUNTER.next_serial());
            }
        }
        tracing::info!(workspace, "NOVA: switched virtual workspace");
    }

    fn focus_next_window(&mut self) {
        let windows = self
            .managed_windows
            .iter()
            .filter(|managed| managed.workspace == self.active_workspace)
            .map(|managed| managed.window.clone())
            .collect::<Vec<_>>();
        if windows.is_empty() {
            return;
        }

        let focused = self
            .seat
            .get_keyboard()
            .and_then(|keyboard| keyboard.current_focus());
        let current_index = focused.as_ref().and_then(|surface| {
            windows.iter().position(|window| {
                window
                    .toplevel()
                    .is_some_and(|toplevel| toplevel.wl_surface() == surface)
            })
        });
        let Some(next_index) = next_window_index(current_index, windows.len()) else {
            return;
        };
        if let Some(toplevel) = windows[next_index].toplevel() {
            self.focus_window(toplevel.wl_surface().clone(), SERIAL_COUNTER.next_serial());
            tracing::info!(
                index = next_index,
                "NOVA: switched keyboard focus with Alt+Tab"
            );
        }
    }
    fn close_focused_window(&self) {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        let Some(focused) = keyboard.current_focus() else {
            return;
        };
        if let Some(window) = self.space.elements().find(|window| {
            window
                .toplevel()
                .is_some_and(|toplevel| toplevel.wl_surface() == &focused)
        }) && let Some(toplevel) = window.toplevel()
        {
            toplevel.send_close();
            tracing::info!("NOVA: close request sent to focused toplevel");
        }
    }

    fn surface_under(
        &self,
        location: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        // Layer surfaces sit above or below normal toplevels according to
        // their protocol layer. Test them first in reverse stacking order so
        // panels and overlays receive pointer events instead of windows below.
        let layer_surface = {
            let map = layer_map_for_output(&self.output);
            map.layers().rev().find_map(|layer| {
                let geometry = map.layer_geometry(layer)?;
                if !geometry.to_f64().contains(location) {
                    return None;
                }
                layer
                    .surface_under(
                        location - geometry.loc.to_f64(),
                        WindowSurfaceType::ALL,
                    )
                    .map(|(surface, surface_location)| {
                        (surface, (surface_location + geometry.loc).to_f64())
                    })
            })
        };
        if layer_surface.is_some() {
            return layer_surface;
        }

        self.space
            .element_under(location)
            .and_then(|(window, window_location)| {
                window
                    .surface_under(location - window_location.to_f64(), WindowSurfaceType::ALL)
                    .map(|(surface, surface_location)| {
                        (surface, (surface_location + window_location).to_f64())
                    })
            })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    run_nested()
}

#[allow(clippy::too_many_lines)] // Keep the experimental Winit lifecycle visible in one place.
fn run_nested() -> Result<(), Box<dyn std::error::Error>> {
    let mut display: Display<NovaState> = Display::new()?;
    let dh = display.handle();

    let compositor_state = CompositorState::new::<NovaState>(&dh);
    let layer_shell_state = WlrLayerShellState::new::<NovaState>(&dh);
    let output = Output::new(
        "NOVA-1".into(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "NOVA".into(),
            model: "Nested development output".into(),
        },
    );
    let output_mode = Mode {
        size: (1280, 720).into(),
        refresh: 60_000,
    };
    output.set_preferred(output_mode);
    output.change_current_state(
        Some(output_mode),
        Some(Transform::Normal),
        Some(Scale::Integer(1)),
        Some((0, 0).into()),
    );
    let _output_global = output.create_global::<NovaState>(&dh);
    let shm_state = ShmState::new::<NovaState>(&dh, Vec::new());
    let mut seat_state = SeatState::new();
    let mut seat = seat_state.new_wl_seat(&dh, "nova-seat");
    let pointer = seat.add_pointer();

    let mut state = NovaState {
        compositor_state,
        xdg_shell_state: XdgShellState::new::<NovaState>(&dh),
        layer_shell_state,
        output: output.clone(),
        shm_state,
        seat_state,
        data_device_state: DataDeviceState::new::<NovaState>(&dh),
        seat,
        pointer,
        space: {
            let mut space = Space::default();
            space.map_output(&output, (0, 0));
            space
        },
        managed_windows: Vec::new(),
        active_workspace: 0,
        workspace_focus: vec![None; WORKSPACE_COUNT],
        window_drag: None,
        window_resize: None,
        last_pointer_button: None,
    };

    let socket_name =
        std::env::var("NOVA_WAYLAND_SOCKET").unwrap_or_else(|_| "wayland-nova".into());
    let listener = ListeningSocket::bind(socket_name.as_str())?;
    let mut clients = Vec::new();
    let (mut backend, mut winit) = winit::init::<GlesRenderer>()?;
    let keyboard = state.seat.add_keyboard(XkbConfig::default(), 200, 200)?;
    let start_time = Instant::now();
    let mut first_frame_rendered = false;
    let skip_swap = std::env::var_os("NOVA_TEST_SKIP_SWAP").is_some();

    tracing::info!(socket = %socket_name, runtime_dir = ?std::env::var_os("XDG_RUNTIME_DIR"), "NOVA nested compositor started");
    tracing::info!(
        "Connect a Wayland client with WAYLAND_DISPLAY={}",
        socket_name
    );

    loop {
        let status = winit.dispatch_new_events(|event| match event {
            WinitEvent::Input(InputEvent::Keyboard { event }) => {
                let key_code = event.key_code();
                let key_state = event.state();
                let code = u32::from(key_code);
                let mut shortcut = None;
                keyboard.input::<(), _>(
                    &mut state,
                    key_code,
                    key_state,
                    0.into(),
                    event.time_msec(),
                    |_, modifiers, _| {
                        shortcut = compositor_shortcut(code, modifiers.ctrl, modifiers.alt);
                        if shortcut.is_some() {
                            // Do not leak compositor-owned shortcuts to the focused client.
                            FilterResult::Intercept(())
                        } else {
                            FilterResult::Forward
                        }
                    },
                );

                if key_state == smithay::backend::input::KeyState::Pressed {
                    match shortcut {
                        Some(CompositorShortcut::SwitchWorkspace(workspace)) => {
                            state.switch_workspace(workspace);
                        }
                        Some(CompositorShortcut::CloseFocusedWindow) => {
                            state.close_focused_window();
                        }
                        Some(CompositorShortcut::FocusNextWindow) => {
                            state.focus_next_window();
                        }
                        None => {}
                    }
                }
            }
            WinitEvent::Input(InputEvent::PointerMotion { event }) => {
                let location = state.pointer.current_location()
                    + PointerMotionEvent::<winit::WinitInput>::delta(&event);
                state.update_window_resize(location);
                state.update_window_drag(location);
                let under = state.surface_under(location);
                tracing::debug!(
                    x = location.x,
                    y = location.y,
                    surface_under_pointer = under.is_some(),
                    "NOVA: pointer motion received"
                );
                let pointer = state.pointer.clone();
                pointer.motion(
                    &mut state,
                    under,
                    &MotionEvent {
                        location,
                        serial: SERIAL_COUNTER.next_serial(),
                        time: Event::<winit::WinitInput>::time_msec(&event),
                    },
                );
                pointer.frame(&mut state);
            }
            WinitEvent::Input(InputEvent::PointerMotionAbsolute { event }) => {
                let window_size = backend.window_size();
                let scale = backend.scale_factor();
                let logical_size = Size::<f64, Logical>::new(
                    f64::from(window_size.w) / scale,
                    f64::from(window_size.h) / scale,
                )
                .to_i32_round();
                let location = AbsolutePositionEvent::<winit::WinitInput>::position_transformed(
                    &event,
                    logical_size,
                );
                state.update_window_resize(location);
                state.update_window_drag(location);
                let under = state.surface_under(location);
                tracing::debug!(
                    x = location.x,
                    y = location.y,
                    surface_under_pointer = under.is_some(),
                    "NOVA: absolute pointer motion received"
                );
                let pointer = state.pointer.clone();
                pointer.motion(
                    &mut state,
                    under,
                    &MotionEvent {
                        location,
                        serial: SERIAL_COUNTER.next_serial(),
                        time: Event::<winit::WinitInput>::time_msec(&event),
                    },
                );
                pointer.frame(&mut state);
            }
            WinitEvent::Input(InputEvent::PointerAxis { event }) => {
                let source = event.source();
                let horizontal = event.amount(Axis::Horizontal).unwrap_or_else(|| {
                    event.amount_v120(Axis::Horizontal).unwrap_or(0.0) * 15.0 / 120.0
                });
                let vertical = event.amount(Axis::Vertical).unwrap_or_else(|| {
                    event.amount_v120(Axis::Vertical).unwrap_or(0.0) * 15.0 / 120.0
                });
                let horizontal_v120 = event.amount_v120(Axis::Horizontal);
                let vertical_v120 = event.amount_v120(Axis::Vertical);

                let mut frame =
                    AxisFrame::new(Event::<winit::WinitInput>::time_msec(&event)).source(source);
                if horizontal != 0.0 {
                    frame = frame.value(Axis::Horizontal, horizontal);
                    if let Some(value) = horizontal_v120 {
                        frame = frame.v120(Axis::Horizontal, axis_v120(value));
                    }
                }
                if vertical != 0.0 {
                    frame = frame.value(Axis::Vertical, vertical);
                    if let Some(value) = vertical_v120 {
                        frame = frame.v120(Axis::Vertical, axis_v120(value));
                    }
                }
                if source == AxisSource::Finger {
                    if event.amount(Axis::Horizontal) == Some(0.0) {
                        frame = frame.stop(Axis::Horizontal);
                    }
                    if event.amount(Axis::Vertical) == Some(0.0) {
                        frame = frame.stop(Axis::Vertical);
                    }
                }

                let pointer = state.pointer.clone();
                pointer.axis(&mut state, frame);
                pointer.frame(&mut state);
            }
            WinitEvent::Input(InputEvent::PointerButton { event }) => {
                let serial = SERIAL_COUNTER.next_serial();
                tracing::debug!("NOVA: pointer button received");
                let state_button = wl_pointer::ButtonState::from(event.state());
                if state_button == wl_pointer::ButtonState::Pressed {
                    state.last_pointer_button = Some((serial, event.button_code()));
                } else if state_button == wl_pointer::ButtonState::Released {
                    state.last_pointer_button = None;
                }
                if state_button == wl_pointer::ButtonState::Released && event.button_code() == 0x110
                {
                    state.window_drag = None;
                    state.window_resize = None;
                }
                if state_button == wl_pointer::ButtonState::Pressed
                    && let Some(surface) = state.pointer.current_focus()
                {
                    let mut root = surface;
                    while let Some(parent) = get_parent(&root) {
                        root = parent;
                    }
                    let window = state
                        .space
                        .elements()
                        .find(|window| {
                            window
                                .toplevel()
                                .is_some_and(|toplevel| toplevel.wl_surface() == &root)
                        })
                        .cloned();
                    if let Some(window) = window {
                        state.focus_window(root, serial);
                        if event.button_code() == 0x110
                            && keyboard.modifier_state().alt
                            && let Some(window_origin) = state.space.element_location(&window)
                        {
                            state.window_drag = Some(WindowDrag {
                                window,
                                pointer_origin: state.pointer.current_location(),
                                window_origin,
                            });
                        }
                    } else {
                        // Layer-shell keyboard focus is opt-in. OnDemand
                        // surfaces receive focus when clicked; surfaces with
                        // no keyboard interactivity remain pointer-only.
                        let accepts_keyboard = state
                            .space
                            .layer_for_surface(&root, WindowSurfaceType::ALL)
                            .is_some_and(|layer| layer.can_receive_keyboard_focus());
                        if accepts_keyboard
                            && let Some(keyboard) = state.seat.get_keyboard()
                        {
                            keyboard.set_focus(&mut state, Some(root), serial);
                        }
                    }
                }
                let pointer = state.pointer.clone();
                pointer.button(
                    &mut state,
                    &ButtonEvent {
                        button: event.button_code(),
                        state: state_button.try_into().expect("valid pointer button state"),
                        serial,
                        time: Event::<winit::WinitInput>::time_msec(&event),
                    },
                );
                pointer.frame(&mut state);
            }
            _ => {}
        });

        if let ::winit::platform::pump_events::PumpStatus::Exit(_) = status {
            break;
        }

        let size = backend.window_size();
        let damage = Rectangle::from_size(size);
        {
            let (renderer, mut framebuffer) = backend.bind()?;
            // Render against the mapped output rather than an arbitrary region.
            // Smithay's output-specific path includes layer-shell surfaces and
            // orders them around normal toplevel windows by their layer.
            let elements = state
                .space
                .render_elements_for_output(renderer, &state.output, 1.0)?;

            let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
            frame.clear(Color32F::new(0.025, 0.035, 0.065, 1.0), &[damage])?;
            draw_render_elements(&mut frame, 1.0, &elements, &[damage])?;
            let sync_point = frame.finish()?;
            renderer.wait(&sync_point)?;

            let frame_time =
                u32::try_from(start_time.elapsed().as_millis()).unwrap_or(u32::MAX);
            for surface in state.xdg_shell_state.toplevel_surfaces() {
                send_frame_callbacks(surface.wl_surface(), frame_time);
            }
            // Layer-shell clients (panel/background) need frame callbacks too;
            // otherwise clients using frame pacing may stop repainting.
            for layer in layer_map_for_output(&state.output).layers() {
                send_frame_callbacks(layer.wl_surface(), frame_time);
            }

            if let Some(stream) = listener.accept()? {
                let client = display
                    .handle()
                    .insert_client(stream, Arc::new(NovaClientState::default()))?;
                clients.push(client);
                tracing::info!("NOVA: Wayland client connected");
            }

            display.dispatch_clients(&mut state)?;
            display.flush_clients()?;
        }

        if !skip_swap {
            backend.submit(Some(&[damage]))?;
        }
        if !first_frame_rendered {
            tracing::info!("NOVA: first frame rendered");
            first_frame_rendered = true;
        }
    }

    tracing::info!("NOVA nested compositor stopped");
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CompositorShortcut {
    SwitchWorkspace(usize),
    CloseFocusedWindow,
    FocusNextWindow,
}

fn compositor_shortcut(key_code: u32, ctrl: bool, alt: bool) -> Option<CompositorShortcut> {
    if ctrl && alt {
        return workspace_from_keycode(key_code).map(CompositorShortcut::SwitchWorkspace);
    }
    if alt {
        return match key_code {
            70 => Some(CompositorShortcut::CloseFocusedWindow),
            23 => Some(CompositorShortcut::FocusNextWindow),
            _ => None,
        };
    }
    None
}

fn workspace_from_keycode(key_code: u32) -> Option<usize> {
    match key_code {
        67 => Some(0),
        68 => Some(1),
        69 => Some(2),
        70 => Some(3),
        _ => None,
    }
}

fn next_window_index(current_index: Option<usize>, window_count: usize) -> Option<usize> {
    if window_count == 0 {
        return None;
    }
    Some(match current_index {
        Some(index) if index < window_count => (index + 1) % window_count,
        _ => 0,
    })
}

fn workspace_focus_index(remembered_index: Option<usize>, window_count: usize) -> Option<usize> {
    if window_count == 0 {
        return None;
    }
    Some(
        remembered_index
            .filter(|index| *index < window_count)
            .unwrap_or(0),
    )
}

fn resized_window_geometry(
    initial_size: Size<i32, Logical>,
    initial_location: Point<i32, Logical>,
    delta: Point<i32, Logical>,
    edges: xdg_toplevel::ResizeEdge,
) -> (Size<i32, Logical>, Point<i32, Logical>) {
    let horizontal = match edges {
        xdg_toplevel::ResizeEdge::Left
        | xdg_toplevel::ResizeEdge::TopLeft
        | xdg_toplevel::ResizeEdge::BottomLeft => delta.x.saturating_neg(),
        xdg_toplevel::ResizeEdge::Right
        | xdg_toplevel::ResizeEdge::TopRight
        | xdg_toplevel::ResizeEdge::BottomRight => delta.x,
        _ => 0,
    };
    let vertical = match edges {
        xdg_toplevel::ResizeEdge::Top
        | xdg_toplevel::ResizeEdge::TopLeft
        | xdg_toplevel::ResizeEdge::TopRight => delta.y.saturating_neg(),
        xdg_toplevel::ResizeEdge::Bottom
        | xdg_toplevel::ResizeEdge::BottomLeft
        | xdg_toplevel::ResizeEdge::BottomRight => delta.y,
        _ => 0,
    };
    let size = Size::<i32, Logical>::from((
        initial_size.w.saturating_add(horizontal).max(1),
        initial_size.h.saturating_add(vertical).max(1),
    ));
    let mut location = initial_location;
    if matches!(
        edges,
        xdg_toplevel::ResizeEdge::Left
            | xdg_toplevel::ResizeEdge::TopLeft
            | xdg_toplevel::ResizeEdge::BottomLeft
    ) {
        location.x = location
            .x
            .saturating_add(initial_size.w.saturating_sub(size.w));
    }
    if matches!(
        edges,
        xdg_toplevel::ResizeEdge::Top
            | xdg_toplevel::ResizeEdge::TopLeft
            | xdg_toplevel::ResizeEdge::TopRight
    ) {
        location.y = location
            .y
            .saturating_add(initial_size.h.saturating_sub(size.h));
    }
    (size, location)
}

// Smithay exposes high-resolution wheel values as f64; clamp before converting
// to the integer 120ths protocol unit to avoid overflow on unusual devices.
#[allow(clippy::cast_possible_truncation)]
fn axis_v120(value: f64) -> i32 {
    value
        .round()
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

fn send_frame_callbacks(surface: &WlSurface, time: u32) {
    with_surface_tree_downward(
        surface,
        (),
        |_, _, &()| TraversalAction::DoChildren(()),
        |_surface, states, &()| {
            for callback in states
                .cached_state
                .get::<SurfaceAttributes>()
                .current()
                .frame_callbacks
                .drain(..)
            {
                callback.done(time);
            }
        },
        |_, _, &()| true,
    );
}

delegate_xdg_shell!(NovaState);
delegate_layer_shell!(NovaState);
delegate_output!(NovaState);
delegate_compositor!(NovaState);
delegate_shm!(NovaState);
delegate_seat!(NovaState);
delegate_data_device!(NovaState);

#[cfg(test)]
mod tests {
    use super::{
        Logical, Point, Size, axis_v120, resized_window_geometry, workspace_from_keycode,
        xdg_toplevel,
    };

    #[test]
    fn compositor_shortcuts_require_the_expected_modifiers() {
        assert_eq!(
            super::compositor_shortcut(67, true, true),
            Some(super::CompositorShortcut::SwitchWorkspace(0))
        );
        assert_eq!(
            super::compositor_shortcut(70, true, true),
            Some(super::CompositorShortcut::SwitchWorkspace(3))
        );
        assert_eq!(
            super::compositor_shortcut(70, false, true),
            Some(super::CompositorShortcut::CloseFocusedWindow)
        );
        assert_eq!(
            super::compositor_shortcut(23, false, true),
            Some(super::CompositorShortcut::FocusNextWindow)
        );
        assert_eq!(super::compositor_shortcut(70, true, false), None);
        assert_eq!(super::compositor_shortcut(67, false, false), None);
    }

    #[test]
    fn ctrl_alt_function_keys_select_four_workspaces() {
        assert_eq!(workspace_from_keycode(67), Some(0));
        assert_eq!(workspace_from_keycode(68), Some(1));
        assert_eq!(workspace_from_keycode(69), Some(2));
        assert_eq!(workspace_from_keycode(70), Some(3));
        assert_eq!(workspace_from_keycode(71), None);
    }

    #[test]
    fn alt_tab_starts_at_first_window_without_current_focus() {
        assert_eq!(super::next_window_index(None, 3), Some(0));
    }

    #[test]
    fn workspace_restores_remembered_window_or_falls_back_to_first() {
        assert_eq!(super::workspace_focus_index(Some(2), 3), Some(2));
        assert_eq!(super::workspace_focus_index(Some(8), 3), Some(0));
        assert_eq!(super::workspace_focus_index(None, 3), Some(0));
        assert_eq!(super::workspace_focus_index(Some(0), 0), None);
    }

    #[test]
    fn alt_tab_cycles_to_the_next_window_and_wraps() {
        assert_eq!(super::next_window_index(Some(0), 3), Some(1));
        assert_eq!(super::next_window_index(Some(2), 3), Some(0));
    }

    #[test]
    fn alt_tab_handles_empty_and_invalid_window_indices() {
        assert_eq!(super::next_window_index(None, 0), None);
        assert_eq!(super::next_window_index(Some(7), 2), Some(0));
    }

    #[test]
    fn resizing_from_right_and_bottom_keeps_origin() {
        let (size, location) = resized_window_geometry(
            Size::<i32, Logical>::from((800, 600)),
            Point::<i32, Logical>::from((100, 80)),
            Point::<i32, Logical>::from((120, 75)),
            xdg_toplevel::ResizeEdge::BottomRight,
        );
        assert_eq!(size, Size::from((920, 675)));
        assert_eq!(location, Point::from((100, 80)));
    }

    #[test]
    fn resizing_from_top_left_keeps_opposite_corner_anchored() {
        let (size, location) = resized_window_geometry(
            Size::<i32, Logical>::from((800, 600)),
            Point::<i32, Logical>::from((100, 80)),
            Point::<i32, Logical>::from((-50, -30)),
            xdg_toplevel::ResizeEdge::TopLeft,
        );
        assert_eq!(size, Size::from((850, 630)));
        assert_eq!(location, Point::from((50, 50)));
    }

    #[test]
    fn resizing_clamps_dimensions_to_one_pixel() {
        let (size, _) = resized_window_geometry(
            Size::<i32, Logical>::from((400, 300)),
            Point::<i32, Logical>::from((0, 0)),
            Point::<i32, Logical>::from((-900, -900)),
            xdg_toplevel::ResizeEdge::BottomRight,
        );
        assert_eq!(size, Size::from((1, 1)));
    }

    #[test]
    fn high_resolution_axis_values_are_rounded() {
        assert_eq!(axis_v120(1.4), 1);
        assert_eq!(axis_v120(1.5), 2);
        assert_eq!(axis_v120(-1.5), -2);
    }

    #[test]
    fn high_resolution_axis_values_are_clamped() {
        assert_eq!(axis_v120(f64::MAX), i32::MAX);
        assert_eq!(axis_v120(f64::MIN), i32::MIN);
        assert_eq!(axis_v120(f64::INFINITY), i32::MAX);
        assert_eq!(axis_v120(f64::NEG_INFINITY), i32::MIN);
    }
}
