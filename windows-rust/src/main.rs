// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! LedSync for Windows: one instance only, the window, and the icon next to the clock
//! (start/stop, next effect, open, exit). "--tray" (used when starting with Windows) opens just the icon,
//! "--scan" prints a network diagnosis, "--demo" plays synthetic music instead of the PC's audio.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod analyzer;
mod audio;
mod autostart;
mod beat;
mod discovery;
mod effects;
mod engine;
mod http;
mod i18n;
mod icons;
mod jmath;
mod lights;
mod netif;
mod prefs;
mod settings;
mod tuning;
mod ui;
#[cfg(test)]
mod golden_test;

use eframe::egui;
#[cfg(windows)]
use i18n::t;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// Local port used only to tell an already running LedSync to show its window.
const INSTANCE_PORT: u16 = 47913;

static CTX: OnceLock<egui::Context> = OnceLock::new();
static SHOW: AtomicBool = AtomicBool::new(false);

fn wake() {
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

/// True if this is the only LedSync; otherwise asks the running one to show itself and returns false.
fn become_the_only_instance() -> bool {
    match TcpListener::bind((Ipv4Addr::LOCALHOST, INSTANCE_PORT)) {
        Ok(l) => {
            std::thread::spawn(move || {
                for s in l.incoming().flatten() {
                    let mut b = [0u8; 1];
                    let mut s = s;
                    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                    if s.read_exact(&mut b).is_ok() && b[0] == b'S' {
                        SHOW.store(true, Ordering::SeqCst);
                        wake();
                    }
                }
            });
            true
        }
        Err(_) => match TcpStream::connect((Ipv4Addr::LOCALHOST, INSTANCE_PORT)) {
            Ok(mut s) => {
                let _ = s.write_all(b"S");
                false
            }
            Err(_) => true, // the port is taken by something else: just run
        },
    }
}

/// Errors go to %APPDATA%\LedSync\log.txt (there is no console), kept small.
fn log_to_file() {
    let _ = std::fs::create_dir_all(prefs::dir());
    let path = prefs::dir().join("log.txt");
    let append = std::fs::metadata(&path).map(|m| m.len() < 512 * 1024).unwrap_or(false);
    let Ok(mut f) = std::fs::OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(&path) else { return };
    let _ = writeln!(f, "---- LedSync {} (Rust) {} · {}", env!("CARGO_PKG_VERSION"), now_text(), std::env::consts::OS);
    #[cfg(windows)]
    unsafe {
        use std::os::windows::io::IntoRawHandle;
        use windows_sys::Win32::System::Console::{SetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE};
        let h = f.into_raw_handle();
        SetStdHandle(STD_ERROR_HANDLE, h as _);
        SetStdHandle(STD_OUTPUT_HANDLE, h as _);
    }
    #[cfg(not(windows))]
    drop(f);
}

fn now_text() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rem) = (s / 86400, s % 86400);
    // civil date from days since 1970 (Howard Hinnant's algorithm), UTC
    let z = days as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y}-{m:02}-{d:02} {:02}:{:02} UTC", rem / 3600, rem % 3600 / 60)
}

/// "--scan" is run from a terminal: write to it.
fn attach_console() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS, GetStdHandle, SetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE};
        // output redirected to a file or a pipe: keep writing there
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if !h.is_null() && h as isize != -1 {
            return;
        }
        if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
            if let Ok(f) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
                use std::os::windows::io::IntoRawHandle;
                let h = f.into_raw_handle();
                SetStdHandle(STD_OUTPUT_HANDLE, h as _);
                SetStdHandle(STD_ERROR_HANDLE, h as _);
            }
        }
    }
}

pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).creation_flags(0x0800_0000).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

// ==================================================================== tray icon

#[cfg(windows)]
mod tray {
    use super::*;
    use std::sync::Mutex;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    #[derive(Clone, Copy)]
    pub enum Cmd {
        Toggle,
        Next,
        Open,
        Quit,
    }

    pub static CMDS: Mutex<Vec<Cmd>> = Mutex::new(Vec::new());

    pub struct Tray {
        icon: TrayIcon,
        toggle: MenuItem,
        shown_running: Option<bool>,
    }

    impl Tray {
        pub fn new() -> Option<Tray> {
            let toggle = MenuItem::new(t("Avvia le luci", "Start the lights"), true, None);
            let next = MenuItem::new(t("Effetto successivo", "Next effect"), true, None);
            let open = MenuItem::new(t("Apri LedSync", "Open LedSync"), true, None);
            let quit = MenuItem::new(t("Esci", "Exit"), true, None);
            let menu = Menu::new();
            menu.append_items(&[&toggle, &next, &PredefinedMenuItem::separator(), &open, &quit]).ok()?;
            let ids = [(toggle.id().clone(), Cmd::Toggle), (next.id().clone(), Cmd::Next), (open.id().clone(), Cmd::Open), (quit.id().clone(), Cmd::Quit)];
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
                if let Some((_, c)) = ids.iter().find(|(id, _)| *id == e.id) {
                    CMDS.lock().unwrap().push(*c);
                    wake();
                }
            })));
            TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
                let open = matches!(e, TrayIconEvent::DoubleClick { button: MouseButton::Left, .. })
                    || matches!(e, TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. });
                if open {
                    CMDS.lock().unwrap().push(Cmd::Open);
                    wake();
                }
            }));
            let (w, h, rgba) = icons::rgba(icons::ICON_32)?;
            let icon = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_icon(Icon::from_rgba(rgba, w, h).ok()?)
                .with_tooltip("LedSync")
                .build()
                .map_err(|e| eprintln!("tray: {e}"))
                .ok()?;
            let mut tr = Tray { icon, toggle, shown_running: None };
            tr.update();
            Some(tr)
        }

        /// Keeps the menu and tooltip in step with the window's button.
        pub fn update(&mut self) {
            let on = engine::running();
            if self.shown_running == Some(on) {
                return;
            }
            self.shown_running = Some(on);
            self.toggle.set_text(if on { t("Ferma le luci", "Stop the lights") } else { t("Avvia le luci", "Start the lights") });
            let _ = self.icon.set_tooltip(Some(if on { t("LedSync: luci a tempo di musica", "LedSync: lights in time with the music") } else { t("LedSync: fermo", "LedSync: stopped") }));
        }

        pub fn take() -> Vec<Cmd> {
            std::mem::take(&mut *CMDS.lock().unwrap())
        }
    }
}

// ==================================================================== the app shell

struct Shell {
    app: ui::App,
    #[cfg(windows)]
    tray: Option<tray::Tray>,
    visible: bool,
    quitting: bool,
    /// eframe shows the window after its first frame: started with --tray, hide it again.
    hide_frames: u8,
}

impl Shell {
    fn show_window(&mut self, ctx: &egui::Context) {
        self.visible = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        self.visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        engine::stop();
        #[cfg(windows)]
        drop(self.tray.take());
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.hide_frames > 0 {
            self.hide_frames -= 1;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            ctx.request_repaint();
        }
        if SHOW.swap(false, Ordering::SeqCst) {
            self.hide_frames = 0;
            self.show_window(ctx);
        }
        #[cfg(windows)]
        {
            for c in tray::Tray::take() {
                match c {
                    tray::Cmd::Toggle => self.app.toggle(),
                    tray::Cmd::Next => engine::next_effect(),
                    tray::Cmd::Open => self.show_window(ctx),
                    tray::Cmd::Quit => self.quit(ctx),
                }
            }
            if let Some(tr) = &mut self.tray {
                tr.update();
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            if self.app.has_tray {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                if !self.app.show_tray_hint_once() {
                    self.hide_window(ctx);
                }
            } else {
                engine::stop();
            }
        }
        if std::mem::take(&mut self.app.hide_requested) {
            self.hide_window(ctx);
        }
        // keep the tray menu label fresh while hidden
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.visible {
            self.app.draw(ui);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(ui::BG).to_array()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--scan") {
        attach_console();
        discovery::diagnose();
        return;
    }
    let tray_only = has("--tray");
    let demo = has("--demo");
    if !become_the_only_instance() {
        return;
    }
    if !has("--console") {
        log_to_file();
    }
    i18n::init(&prefs::get_string("lang", ""));

    let mut vp = egui::ViewportBuilder::default()
        .with_title("LedSync")
        .with_inner_size([1180.0, 820.0])
        .with_min_inner_size([980.0, 640.0])
        ;
    if let Some((w, h, rgba)) = icons::rgba(icons::ICON_256) {
        vp = vp.with_icon(egui::IconData { rgba, width: w, height: h });
    }
    let options = eframe::NativeOptions { viewport: vp, centered: true, ..Default::default() };
    let r = eframe::run_native("LedSync", options, Box::new(move |cc| {
        let _ = CTX.set(cc.egui_ctx.clone());
        #[allow(unused_mut)]
        let mut app = ui::App::new(cc, demo);
        #[cfg(windows)]
        let tray = tray::Tray::new();
        #[cfg(windows)]
        {
            app.has_tray = tray.is_some();
        }
        let visible = !tray_only || !app.has_tray;
        Ok(Box::new(Shell {
            app,
            #[cfg(windows)]
            tray,
            visible,
            quitting: false,
            hide_frames: if visible { 0 } else { 3 },
        }))
    }));
    if let Err(e) = r {
        eprintln!("window: {e}");
    }
    engine::stop();
}
