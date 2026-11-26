// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Runs the window: winit for the window and input, egui for the interface, drawn by the CPU
//! (no OpenGL, so the graphics driver - about 100 MB - is never loaded). While LedSync sits next to
//! the clock the window is destroyed, and only the sync loop and the tray icon stay in memory.

use egui_software::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy, OwnedDisplayHandle};
use winit::window::{Window, WindowId};

pub enum UserEvent {
    /// egui wants a new frame at this time.
    Repaint(Instant),
    /// Something outside the window happened (tray menu, second start…): run the logic now.
    Wake,
}

/// LEDSYNC_PROF=1 prints how long each frame took.
static PROF: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("LEDSYNC_PROF").is_some());

static PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

/// Wakes the event loop from any thread.
pub fn wake() {
    if let Some(p) = PROXY.get() {
        let _ = p.send_event(UserEvent::Wake);
    }
}

/// What the window runner needs from the app.
pub trait Host {
    /// Called on every frame and on every wake, also while there is no window.
    fn logic(&mut self);
    /// A window was opened with this new egui context (fonts, style and images are set up here).
    fn attach(&mut self, ctx: &egui::Context);
    /// The window was closed: drop everything that belongs to its egui context.
    fn detach(&mut self);
    /// Draws the window.
    fn ui(&mut self, ui: &mut egui::Ui);
    /// The user closed the window: true = close it (LedSync keeps running if it has a tray icon).
    fn close_requested(&mut self) -> bool;
    /// Whether the window should exist now.
    fn want_window(&self) -> bool;
    /// The window should come to the front (asked once).
    fn take_raise(&mut self) -> bool;
    /// Whether the whole app should end.
    fn want_quit(&self) -> bool;
    fn clear_color(&self) -> [u8; 3];
}

struct Win {
    // drop order: the surface and egui-winit before the window
    surface: softbuffer::Surface<OwnedDisplayHandle, Rc<Window>>,
    state: egui_winit::State,
    window: Rc<Window>,
}

pub struct Runner<H: Host> {
    /// Only while there is a window: a new one for each window, so fonts and caches go away with it.
    ctx: Option<egui::Context>,
    proxy: EventLoopProxy<UserEvent>,
    host: H,
    builder: egui::ViewportBuilder,
    sb: softbuffer::Context<OwnedDisplayHandle>,
    win: Option<Win>,
    renderer: EguiSoftwareRender,
    next_paint: Option<Instant>,
    /// While there is no window: run the logic at least this often (tray label, quit…).
    idle_tick: Duration,
}

pub fn run<H: Host>(builder: egui::ViewportBuilder, host: H) -> Result<(), String> {
    let el = EventLoop::<UserEvent>::with_user_event().build().map_err(|e| e.to_string())?;
    let proxy = el.create_proxy();
    let _ = PROXY.set(proxy.clone());
    let sb = softbuffer::Context::new(el.owned_display_handle()).map_err(|e| e.to_string())?;
    let mut r = Runner {
        ctx: None, proxy, host, builder, sb, win: None,
        renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra),
        next_paint: Some(Instant::now()),
        idle_tick: Duration::from_millis(500),
    };
    el.run_app(&mut r).map_err(|e| e.to_string())
}

impl<H: Host> Runner<H> {
    fn open(&mut self, el: &ActiveEventLoop) {
        if self.win.is_some() {
            if let Some(w) = &self.win {
                w.window.set_minimized(false);
                w.window.focus_window();
            }
            return;
        }
        let ctx = egui::Context::default();
        let proxy = self.proxy.clone();
        ctx.set_request_repaint_callback(move |info| {
            let _ = proxy.send_event(UserEvent::Repaint(Instant::now() + info.delay));
        });
        let window = match egui_winit::create_window(&ctx, el, &self.builder) {
            Ok(w) => Rc::new(w),
            Err(e) => {
                eprintln!("window: {e}");
                return;
            }
        };
        // centre on the screen it opened on
        if let Some(m) = window.current_monitor() {
            let (ms, mp, ws) = (m.size(), m.position(), window.outer_size());
            let x = mp.x + (ms.width as i32 - ws.width as i32) / 2;
            let y = mp.y + (ms.height as i32 - ws.height as i32) / 2;
            window.set_outer_position(winit::dpi::PhysicalPosition::new(x.max(mp.x), y.max(mp.y)));
        }
        let surface = match softbuffer::Surface::new(&self.sb, window.clone()) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("surface: {e}");
                return;
            }
        };
        self.host.attach(&ctx);
        let state = egui_winit::State::new(ctx.clone(), egui::ViewportId::ROOT, &window, Some(window.scale_factor() as f32), None, None);
        window.set_visible(true);
        window.focus_window();
        self.win = Some(Win { surface, state, window });
        self.ctx = Some(ctx);
        self.request_paint(Instant::now());
    }

    fn close(&mut self) {
        self.win = None;
        self.host.detach();
        self.ctx = None;
        // a new renderer: the old one's textures (the font atlas) belonged to the old context
        self.renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra);
        trim_memory();
    }

    fn request_paint(&mut self, at: Instant) {
        self.next_paint = Some(self.next_paint.map_or(at, |n| n.min(at)));
    }

    /// Logic (when there is no window to paint), window open/close, quit.
    fn tick(&mut self, el: &ActiveEventLoop) {
        if self.win.is_none() {
            self.host.logic();
        }
        if self.host.want_quit() {
            self.win = None;
            el.exit();
            return;
        }
        match (self.host.want_window(), self.win.is_some()) {
            (true, false) => self.open(el),
            (false, true) => self.close(),
            (true, true) if self.host.take_raise() => self.open(el),
            _ => {}
        }
    }

    fn paint(&mut self, el: &ActiveEventLoop) {
        let (Some(w), Some(ctx)) = (&mut self.win, self.ctx.clone()) else { return };
        let t0 = Instant::now();
        let raw = w.state.take_egui_input(&w.window);
        let host = &mut self.host;
        host.logic();
        let out = ctx.run_ui(raw, |ui| host.ui(ui));
        w.state.handle_platform_output_with_event_loop(&w.window, el, out.platform_output);
        if let Some(vo) = out.viewport_output.get(&egui::ViewportId::ROOT) {
            if vo.repaint_delay < Duration::from_secs(3600) {
                let at = Instant::now() + vo.repaint_delay;
                self.next_paint = Some(self.next_paint.map_or(at, |n| n.min(at)));
            }
        }
        let size = w.window.inner_size();
        let (Some(width), Some(height)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        let t1 = Instant::now();
        let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
        let t2 = Instant::now();
        if w.surface.resize(width, height).is_err() {
            return;
        }
        let (pw, ph) = (width.get() as usize, height.get() as usize);
        self.renderer.render_to_canvas(pw, ph, &jobs, &out.textures_delta, out.pixels_per_point);
        let tc = Instant::now();
        let Ok(mut buf) = w.surface.buffer_mut() else { return };
        // the window keeps its pixels between frames: only the changed 64-pixel tiles are redrawn
        let everything = buf.age() != 1 || self.renderer.redrew_everything();
        let [r, g, b] = self.host.clear_color();
        let damage = {
            // softbuffer pixels are 0x00RRGGBB, i.e. B, G, R, 0 in memory
            let px: &mut [[u8; 4]] = as_bytes(&mut buf);
            let mut target = BufferMutRef::new(px, pw, ph);
            self.renderer.blit_changed_to_buffer(&mut target, [b, g, r, 0], everything)
        };
        let t3 = Instant::now();
        if !damage.is_empty() {
            let rects: Vec<softbuffer::Rect> = damage.iter().filter_map(|d| Some(softbuffer::Rect {
                x: d[0] as u32, y: d[1] as u32, width: NonZeroU32::new(d[2] as u32)?, height: NonZeroU32::new(d[3] as u32)?,
            })).collect();
            w.window.pre_present_notify();
            let _ = if everything { buf.present() } else { buf.present_with_damage(&rects) };
        }
        if *PROF {
            let t4 = Instant::now();
            eprintln!("ui {:?} tess {:?} canvas {:?} blit {:?} present {:?} all {everything} tiles {}", t1 - t0, t2 - t1, tc - t2, t3 - tc, t4 - t3, damage.len());
        }
    }
}

/// Gives the memory freed with the window back to Windows right away (otherwise it is only
/// handed back when Windows needs it, and Task Manager keeps showing it).
fn trim_memory() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapCompact};
        use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        HeapCompact(GetProcessHeap(), 0);
        K32EmptyWorkingSet(GetCurrentProcess());
    }
}

fn as_bytes(b: &mut [u32]) -> &mut [[u8; 4]] {
    // SAFETY: u32 and [u8; 4] have the same size, and [u8; 4] has no alignment requirement
    unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut [u8; 4], b.len()) }
}

impl<H: Host> ApplicationHandler<UserEvent> for Runner<H> {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        self.tick(el);
    }

    fn user_event(&mut self, el: &ActiveEventLoop, ev: UserEvent) {
        match ev {
            UserEvent::Repaint(at) => self.request_paint(at),
            UserEvent::Wake => {
                self.tick(el);
                self.request_paint(Instant::now());
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(w) = &mut self.win else { return };
        match &event {
            WindowEvent::CloseRequested => {
                if self.host.close_requested() {
                    self.close();
                }
                self.tick(el);
                return;
            }
            WindowEvent::RedrawRequested => {
                self.paint(el);
                return;
            }
            _ => {}
        }
        let resp = w.state.on_window_event(&w.window, &event);
        if resp.repaint || matches!(event, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            self.request_paint(Instant::now());
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if self.win.is_some() {
            if let Some(at) = self.next_paint {
                if at <= now {
                    self.next_paint = None;
                    if let Some(w) = &self.win {
                        w.window.request_redraw();
                    }
                }
            }
        } else if self.next_paint.is_some_and(|at| at <= now) {
            self.next_paint = None;
            self.tick(el);
        }
        if el.exiting() {
            return;
        }
        let idle = now + self.idle_tick;
        let wake_at = match (self.win.is_some(), self.next_paint) {
            (true, Some(at)) => Some(at),
            (true, None) => None,
            (false, Some(at)) => Some(at.min(idle)),
            (false, None) => Some(idle),
        };
        el.set_control_flow(match wake_at {
            Some(at) => ControlFlow::WaitUntil(at),
            None => ControlFlow::Wait,
        });
        if self.win.is_none() && self.next_paint.is_none() {
            self.next_paint = Some(idle);
        }
    }
}
