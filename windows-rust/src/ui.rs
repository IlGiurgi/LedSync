// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! The LedSync window, laid out like the phone app: a side menu with pages, a home page with only the
//! everyday controls (what is playing, play, brightness, effects, colours, scenes), a mini player on the
//! other pages, and animated controls (see ui_kit).

use crate::analyzer::Frame;
use crate::discovery;
use crate::effects::{self, DirectEffects, CATEGORIES, CATEGORY_NAMES, DESCRIPTIONS, GRADIENTS, GRADIENT_NAMES, NAMES, PULSE};
use crate::engine;
use crate::i18n::{p, t};
use crate::lights::{self, hue, wled, yeelight};
use crate::prefs;
use crate::settings::Settings;
use crate::tuning::{self, Tuning};
use egui::{self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Id, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use crate::ui_kit::*;

/// Results of background work (search, device info, Hue pairing…), handled by the window.
pub enum Msg {
    Found(String, String, &'static str),
    SearchDone,
    DeviceInfo(String, String, i64),
    Info(String),
    HuePaired(String, String, Vec<(String, String)>),
    WledEffects(Vec<i64>, Vec<String>, i64),
    StartSync,
}

/// What a dialog does when confirmed.
#[derive(Clone)]
enum Act {
    Rename(String),
    LedCount(String),
    Matrix(String),
    AddIpKind,
    AddIp(usize),
    SaveFavourite,
    DeleteFavourite(usize),
    Remove(String),
    PairHue(String),
    Language,
}

enum Dialog {
    Info(String),
    Ask { text: String, value: String, act: Act },
    Choose { text: String, options: Vec<String>, selected: usize, act: Act },
    Confirm { text: String, act: Act },
    Device(String),
    Brightness(String),
    /// Shown the first time the window is closed: LedSync keeps running next to the clock.
    TrayHint,
    /// Choosing the lights of the joined strip, in order.
    Chain(Vec<String>),
}

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Home,
    Effects,
    Colours,
    Devices,
    Audio,
    Clock,
    Auto,
    Advanced,
}

const SIDE_W: f32 = 232.0;
const STAGE_LEDS: usize = 60;
/// 20 ms of the made-up groove per step, like the real capture.
const GROOVE_HOP: usize = crate::audio::SAMPLE_RATE as usize / 50;

/// A live preview strip of an effect, fed with the same audio frames as the lights.
struct Preview {
    fx: DirectEffects,
    px: Vec<u8>,
    lit: bool,
}

const PREVIEW_LEDS: usize = 30;

pub struct App {
    st: Settings,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
    page: Page,
    page_moved: bool,
    fx_filter: usize,
    stage: Preview,
    groove: Groove,
    /// 1 = previews follow the real music, less = the made-up groove while stopped (dimmed).
    lit: f32,
    bass: f32,
    beat: bool,
    last_peaks: u64,
    shown_effect: usize,
    dialogs: Vec<Dialog>,
    discovered: Vec<(String, String)>,
    discovered_kind: HashMap<String, &'static str>,
    wled_ok: HashSet<String>,
    searching: bool,
    previews: Vec<Preview>,
    last_frame_no: u64,
    wled_fx: (Vec<i64>, Vec<String>),
    wled_fx_sel: Option<usize>,
    pending_sends: HashMap<String, (Instant, String)>,
    pub demo: bool,
    pub has_tray: bool,
    pub hide_requested: bool,
    logo: Option<egui::TextureHandle>,
    gamma: [u8; 256],
    autostart_on: bool,
}

impl App {
    pub fn new(demo: bool) -> Self {
        let (tx, rx) = channel();
        let st = Settings::load();
        let mut gamma = [0u8; 256];
        for (i, g) in gamma.iter_mut().enumerate() {
            *g = crate::jmath::round(255.0 * (i as f64 / 255.0).powf(0.55)) as u8;
        }
        let mut app = App {
            st, tx, rx, ctx: egui::Context::default(), page: Page::Home, page_moved: false, fx_filter: 0,
            stage: Preview { fx: DirectEffects::default(), px: vec![0; STAGE_LEDS * 3], lit: false }, groove: Groove::new(), lit: 0.55, bass: 0.0,
            beat: false, last_peaks: 0, shown_effect: usize::MAX, dialogs: Vec::new(), discovered: Vec::new(),
            discovered_kind: HashMap::new(), wled_ok: HashSet::new(), searching: false,
            previews: (0..effects::COUNT).map(|_| Preview { fx: DirectEffects::default(), px: vec![0; PREVIEW_LEDS * 3], lit: false }).collect(),
            last_frame_no: 0, wled_fx: (Vec::new(), Vec::new()), wled_fx_sel: None, pending_sends: HashMap::new(), demo,
            has_tray: false, hide_requested: false, logo: None, gamma, autostart_on: crate::autostart::is_on(),
        };
        app.refresh_device_info();
        if prefs::get_bool("auto_start_sync", false) && !app.st.devices.is_empty() {
            app.start_sync();
        }
        app
    }

    /// A window opened: its egui context gets the fonts, the style and the logo.
    pub fn attach(&mut self, ctx: &egui::Context) {
        setup_style(ctx);
        self.logo = crate::icons::rgba(crate::icons::ICON_256).map(|(w, h, rgba)| {
            ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba), egui::TextureOptions::LINEAR)
        });
        self.ctx = ctx.clone();
    }

    /// The window closed: let its context (fonts, caches, images) go.
    pub fn detach(&mut self) {
        self.logo = None;
        self.ctx = egui::Context::default();
        for pv in self.previews.iter_mut() {
            pv.lit = false;
        }
    }

    fn info(&mut self, text: impl Into<String>) {
        self.dialogs.push(Dialog::Info(text.into()));
    }

    fn ask(&mut self, text: String, value: String, act: Act) {
        self.dialogs.push(Dialog::Ask { text, value, act });
    }

    fn send(&self) -> (Sender<Msg>, egui::Context) {
        (self.tx.clone(), self.ctx.clone())
    }

    // ================================================================ start / stop

    pub fn toggle(&mut self) {
        if engine::running() {
            std::thread::spawn(engine::stop);
            return;
        }
        if self.st.devices.is_empty() && tuning::snapshot().direct_mode {
            self.info(t("Aggiungi prima un dispositivo: premi \"Cerca in rete\".", "Add a device first: click \"Search network\"."));
            return;
        }
        self.start_sync();
    }

    pub fn start_sync(&mut self) {
        if engine::running() {
            return;
        }
        let keys: Vec<String> = self.st.devices.iter().map(|(k, _)| k.clone()).collect();
        let empty = keys.is_empty();
        engine::start(keys, empty, self.demo);
        self.ctx.request_repaint();
    }

    /// Device list changed while syncing: start again so the new list is used (takes a moment).
    fn restart_if_running(&self) {
        if !engine::running() {
            return;
        }
        let (tx, ctx) = self.send();
        std::thread::spawn(move || {
            engine::stop();
            let _ = tx.send(Msg::StartSync);
            ctx.request_repaint();
        });
    }

    // ================================================================ background results

    fn handle_messages(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Found(key, name, kind) => {
                    if let Some(b) = key.strip_prefix("hb:") {
                        if hue::USERS.lock().unwrap().contains_key(b) {
                            continue;
                        }
                    }
                    if !self.discovered.iter().any(|(k, _)| *k == key) {
                        self.discovered.push((key.clone(), name));
                    }
                    self.discovered_kind.insert(key, kind);
                }
                Msg::SearchDone => {
                    self.searching = false;
                    let any = self.discovered.iter().any(|(k, _)| self.st.device(k).is_none());
                    if !any {
                        self.info(t("Nessuna nuova luce trovata. Puoi aggiungerla con \"Aggiungi IP\".\n\nSe Windows ha chiesto il permesso del firewall, consenti l'accesso alle reti private e riprova.",
                            "No new lights found. You can add one with \"Add IP\".\n\nIf Windows asked for firewall permission, allow private networks and try again."));
                    }
                }
                Msg::DeviceInfo(ip, name, leds) => {
                    self.wled_ok.insert(ip.clone());
                    if self.st.device(&ip).is_some() {
                        self.st.set_device(&ip, format!("{name}|{leds}"));
                        self.st.save_devices();
                    }
                }
                Msg::Info(s) => self.info(s),
                Msg::HuePaired(bridge, user, found) => {
                    hue::USERS.lock().unwrap().insert(bridge.clone(), user);
                    self.st.save_hue_users();
                    self.discovered.retain(|(k, _)| *k != format!("hb:{bridge}"));
                    for (id, name) in &found {
                        let key = format!("h:{bridge}#{id}");
                        if self.st.device(&key).is_none() {
                            self.st.set_device(&key, format!("{name}|"));
                        }
                    }
                    self.st.save_devices();
                    self.restart_if_running();
                    self.info(if found.is_empty() {
                        t("Nessuna luce colorata sul bridge", "No colour lights on the bridge").to_string()
                    } else {
                        format!("{}{}", found.len(), t(" luci Hue aggiunte (spegni quelle che non vuoi)", " Hue lights added (switch off the ones you don't want)"))
                    });
                }
                Msg::WledEffects(ids, labels, cur) => {
                    self.wled_fx_sel = ids.iter().position(|&i| i == cur);
                    let n = ids.len();
                    self.wled_fx = (ids, labels);
                    self.info(format!("{n}{}", t(" effetti audio trovati", " audio effects found")));
                }
                Msg::StartSync => self.start_sync(),
            }
        }
    }

    /// Reads name and LED count of every added WLED, one thread each so a light that is off holds up nothing.
    fn refresh_device_info(&self) {
        for (ip, _) in &self.st.devices {
            if lights::is_color_key(ip) {
                continue;
            }
            let (ip, (tx, ctx)) = (ip.clone(), self.send());
            std::thread::spawn(move || {
                if let Some(info) = wled::info(&ip, 3000) {
                    let name = info["name"].as_str().unwrap_or(&ip).to_string();
                    let leds = info["leds"]["count"].as_i64().unwrap_or(0);
                    let _ = tx.send(Msg::DeviceInfo(ip, name, leds));
                    ctx.request_repaint();
                }
            });
        }
    }

    fn discover(&mut self) {
        if self.searching {
            return;
        }
        self.searching = true;
        self.discovered.clear();
        let (tx, ctx) = self.send();
        let (tx2, ctx2) = self.send();
        discovery::run(
            move |k, n, kind| {
                let _ = tx.send(Msg::Found(k, n, kind));
                ctx.request_repaint();
            },
            move || {
                let _ = tx2.send(Msg::SearchDone);
                ctx2.request_repaint();
            },
        );
    }

    fn add_device(&mut self, key: &str, name: Option<&str>) {
        self.st.set_device(key, format!("{}|", name.unwrap_or(key)));
        self.st.save_devices();
        self.refresh_device_info();
        self.restart_if_running();
    }

    fn pair_hue(&mut self, bridge: String) {
        let (tx, ctx) = self.send();
        std::thread::spawn(move || {
            let known = hue::USERS.lock().unwrap().get(&bridge).cloned();
            let r = known.map(Ok).unwrap_or_else(|| hue::pair(&bridge)).and_then(|u| hue::lights(&bridge, &u).map(|l| (u, l)));
            let _ = tx.send(match r {
                Ok((u, l)) => Msg::HuePaired(bridge, u, l),
                Err(e) => Msg::Info(format!("Hue: {e}")),
            });
            ctx.request_repaint();
        });
    }

    fn set_device_on(&mut self, key: &str, on: bool) {
        tuning::edit(|t| if on { t.disabled.remove(key); } else { t.disabled.insert(key.to_string()); });
        self.st.save_device_settings();
        let running = engine::running();
        let key = key.to_string();
        std::thread::spawn(move || {
            if lights::is_color_key(&key) {
                if !running {
                    lights::power(&key, on);
                }
            } else {
                let _ = crate::http::post(&format!("http://{key}/json/state"), &format!("{{\"on\":{on}}}"));
            }
        });
    }

    fn wled_hosts(&self) -> Vec<String> {
        self.st.devices.iter().filter(|(k, _)| self.wled_ok.contains(k)).map(|(k, _)| k.clone()).collect()
    }

    fn send_wled(&self, json: String) {
        let hosts = self.wled_hosts();
        std::thread::spawn(move || {
            for h in hosts {
                let _ = crate::http::post(&format!("http://{h}/json/state"), &json);
            }
        });
    }

    /// Slider moves fire many events: only send the last value after 150 ms of quiet.
    fn send_wled_debounced(&mut self, json: String) {
        let key: String = json.chars().take(12).collect();
        self.pending_sends.insert(key, (Instant::now() + Duration::from_millis(150), json));
        self.ctx.request_repaint_after(Duration::from_millis(160));
    }

    fn flush_debounced(&mut self) {
        let now = Instant::now();
        let due: Vec<String> = self.pending_sends.iter().filter(|(_, (at, _))| *at <= now).map(|(k, _)| k.clone()).collect();
        for k in due {
            if let Some((_, json)) = self.pending_sends.remove(&k) {
                self.send_wled(json);
            }
        }
        if !self.pending_sends.is_empty() {
            self.ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    fn load_wled_effects(&mut self) {
        let hosts = self.wled_hosts();
        let Some(h) = hosts.first().cloned() else {
            self.info(t("Nessun WLED raggiungibile", "No WLED reachable"));
            return;
        };
        let (tx, ctx) = self.send();
        std::thread::spawn(move || {
            let _ = tx.send(match wled::audio_effects(&h) {
                Ok((ids, labels, cur)) => Msg::WledEffects(ids, labels, cur),
                Err(e) => Msg::Info(format!("{}{e}", t("WLED non raggiungibile: ", "WLED not reachable: "))),
            });
            ctx.request_repaint();
        });
    }

    fn select_effect(&mut self, index: usize) {
        tuning::edit(|t| {
            t.direct_effect = index;
            t.direct_mode = true;
        });
        prefs::put("d_effect", index as i64);
        prefs::put("mode_direct", true);
    }

    // ================================================================ dialogs

    fn run_act(&mut self, act: Act, value: String, choice: usize) {
        match act {
            Act::Rename(key) => {
                if value.trim().is_empty() {
                    self.st.custom_names.remove(&key);
                } else {
                    self.st.custom_names.insert(key, Value::String(value.trim().to_string()));
                }
                self.st.save_device_settings();
            }
            Act::LedCount(key) => {
                let n: i32 = value.trim().parse().unwrap_or(0);
                tuning::edit(|t| if n > 0 && n <= 2000 { t.led_count.insert(key, n); } else { t.led_count.remove(&key); });
                self.st.save_device_settings();
                self.restart_if_running();
            }
            Act::Matrix(key) => {
                let n: i32 = value.trim().parse().unwrap_or(0);
                tuning::edit(|t| if n > 1 && n <= 200 { t.matrix_width.insert(key, n); } else { t.matrix_width.remove(&key); });
                self.st.save_device_settings();
            }
            Act::AddIpKind => {
                let hint = match choice {
                    1 => t("IP della Yeelight (es. 192.168.1.60)", "Yeelight IP (e.g. 192.168.1.60)"),
                    2 => t("IP della Govee (es. 192.168.1.70)", "Govee IP (e.g. 192.168.1.70)"),
                    3 => t("IP del bridge Hue (es. 192.168.1.2)", "Hue bridge IP (e.g. 192.168.1.2)"),
                    _ => t("IP del WLED (es. 192.168.1.50)", "WLED IP (e.g. 192.168.1.50)"),
                };
                self.ask(hint.into(), String::new(), Act::AddIp(choice));
            }
            Act::AddIp(kind) => {
                let ip = value.trim().to_string();
                if ip.is_empty() {
                    return;
                }
                match kind {
                    0 => self.add_device(&ip, None),
                    1 => self.add_device(&format!("y:{ip}"), None),
                    2 => self.add_device(&format!("g:{ip}"), None),
                    _ => self.dialogs.push(Dialog::Confirm { text: hue_press_text(), act: Act::PairHue(ip) }),
                }
            }
            Act::SaveFavourite => {
                let n = value.trim();
                self.st.save_favourite(if n.is_empty() { t("Preferito", "Favourite") } else { n });
            }
            Act::DeleteFavourite(i) => self.st.delete_favourite(i),
            Act::Remove(key) => {
                self.st.remove_device(&key);
                tuning::edit(|t| {
                    t.disabled.remove(&key);
                    t.flipped.remove(&key);
                    t.led_count.remove(&key);
                    t.matrix_width.remove(&key);
                    t.device_effect.remove(&key);
                    t.device_brightness.remove(&key);
                });
                self.st.custom_names.remove(&key);
                self.st.save_device_settings();
                self.st.save_devices();
                self.restart_if_running();
            }
            Act::PairHue(bridge) => self.pair_hue(bridge),
            Act::Language => {
                let codes = ["", "it", "en"];
                let code = codes[choice.min(2)];
                if code != prefs::get_string("lang", "") {
                    prefs::put("lang", code);
                    self.info(t("La nuova lingua si vede al prossimo avvio di LedSync.", "The new language shows the next time LedSync starts."));
                }
            }
        }
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        let Some(top) = self.dialogs.last_mut() else { return };
        let mut close = false;
        let mut confirm: Option<(Act, String, usize)> = None;
        let mut then: Option<Box<dyn FnOnce(&mut App)>> = None;
        let frame = egui::Frame::new().fill(CARD).corner_radius(18).inner_margin(22).stroke(Stroke::new(1.0, Color32::from_white_alpha(30)));
        let resp = egui::Modal::new(Id::unique("dialog")).frame(frame).show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.set_min_width(340.0);
            match top {
                Dialog::Info(text) => {
                    ui.label(RichText::new(text.as_str()).size(14.0).color(TEXT));
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "OK", true).clicked() {
                            close = true;
                        }
                    });
                }
                Dialog::TrayHint => {
                    ui.label(RichText::new(t("LedSync resta acceso qui, vicino all'orologio. Clic destro sull'icona per fermarlo o uscire.",
                        "LedSync keeps running here, next to the clock. Right-click the icon to stop it or exit.")).size(14.0).color(TEXT));
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "OK", true).clicked() {
                            close = true;
                            then = Some(Box::new(|a: &mut App| a.hide_requested = true));
                        }
                    });
                }
                Dialog::Ask { text, value, act } => {
                    ui.label(RichText::new(text.as_str()).size(14.0).color(TEXT));
                    ui.add_space(10.0);
                    let r = ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY).font(FontId::proportional(15.0)));
                    r.request_focus();
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "OK", true).clicked() || enter {
                            confirm = Some((act.clone(), value.clone(), 0));
                        }
                        if pill(ui, t("Annulla", "Cancel"), false).clicked() {
                            close = true;
                        }
                    });
                }
                Dialog::Choose { text, options, selected, act } => {
                    ui.label(RichText::new(text.as_str()).size(14.0).color(TEXT));
                    ui.add_space(8.0);
                    for (i, o) in options.iter().enumerate() {
                        if ui.radio(*selected == i, RichText::new(o.as_str()).size(14.0)).clicked() {
                            *selected = i;
                        }
                    }
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "OK", true).clicked() {
                            confirm = Some((act.clone(), String::new(), *selected));
                        }
                        if pill(ui, t("Annulla", "Cancel"), false).clicked() {
                            close = true;
                        }
                    });
                }
                Dialog::Confirm { text, act } => {
                    ui.label(RichText::new(text.as_str()).size(14.0).color(TEXT));
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "OK", true).clicked() {
                            confirm = Some((act.clone(), String::new(), 0));
                        }
                        if pill(ui, t("Annulla", "Cancel"), false).clicked() {
                            close = true;
                        }
                    });
                }
                Dialog::Brightness(key) => {
                    let key = key.clone();
                    let cur = tuning::snapshot().device_brightness.get(&key).copied().unwrap_or(100);
                    ui.label(RichText::new(format!("{}{}", t("Luminosità di ", "Brightness of "), self_name(&key))).size(16.0).strong().color(TEXT));
                    ui.label(RichText::new(t("In proporzione alla luminosità generale (100% = uguale alle altre).",
                        "Relative to the overall brightness (100% = same as the others).")).size(12.5).color(TEXT_2));
                    ui.add_space(8.0);
                    let mut v = cur;
                    ui.spacing_mut().slider_width = 300.0;
                    if ui.add(egui::Slider::new(&mut v, 5..=100).suffix("%")).changed() {
                        tuning::edit(|t| if v >= 100 { t.device_brightness.remove(&key); } else { t.device_brightness.insert(key.clone(), v); });
                    }
                    ui.add_space(14.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "OK", true).clicked() {
                            close = true;
                            then = Some(Box::new(|a: &mut App| a.st.save_device_settings()));
                        }
                    });
                }
                Dialog::Chain(picked) => {
                    ui.label(RichText::new(t("Unica striscia", "One joined strip")).size(17.0).family(bold()).color(TEXT));
                    ui.add_space(4.0);
                    ui.label(RichText::new(t("Clicca le luci nell'ordine in cui l'effetto deve passare: per esempio striscia del divano, lampada, striscia della TV. Meteore, Scroll e gli altri effetti scorrono da una luce all'altra invece di ripetersi uguali. Vale l'effetto della prima luce; una lampada conta come un pezzo corto di striscia.",
                        "Click the lights in the order the effect should travel through them: for example sofa strip, lamp, TV strip. Meteor, Scroll and the other effects run from one light into the next instead of repeating. The first light's effect is used; a lamp counts as a short piece of strip.")).size(12.5).color(TEXT_2));
                    ui.add_space(10.0);
                    let tu = tuning::snapshot();
                    for (key, info) in self.st.devices.clone() {
                        let at = picked.iter().position(|k| *k == key);
                        let size = if lights::is_color_key(&key) {
                            t("lampada", "lamp").to_string()
                        } else if let Some(n) = tu.led_count.get(&key) {
                            format!("{n} LED")
                        } else {
                            match info.split('|').nth(1) { Some(n) if !n.is_empty() && n != "0" => format!("{n} LED"), _ => "WLED".into() }
                        };
                        let sub = match at {
                            Some(i) => format!("{}{} · {size}", t("Posizione ", "Position "), i + 1),
                            None => format!("{}{size}", t("Non unita · ", "Not joined · ")),
                        };
                        let r = ui.add_sized(vec2(ui.available_width(), 52.0), |ui: &mut Ui| {
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
                            let h = hover(ui, &resp);
                            let on = spring(ui, resp.id.with("on"), if at.is_some() { 1.0 } else { 0.0 }, SPRING);
                            let painter = ui.painter();
                            painter.rect_filled(rect, 12, lerp(CARD_2, HOVER, h));
                            let c = pos2(rect.left() + 26.0, rect.center().y);
                            painter.circle_filled(c, 15.0, lerp(Color32::from_rgb(0x2A, 0x2F, 0x3E), ACCENT, on));
                            match at {
                                Some(i) => { painter.text(c, Align2::CENTER_CENTER, (i + 1).to_string(), FontId::new(13.0, bold()), Color32::WHITE); }
                                None => icon(painter, Icon::Plus, c, 14.0, TEXT_2),
                            }
                            fit_text(painter, pos2(rect.left() + 52.0, rect.top() + 8.0), &self_name(&key), FontId::new(14.0, bold()), TEXT, rect.width() - 60.0);
                            fit_text(painter, pos2(rect.left() + 52.0, rect.top() + 29.0), &sub, FontId::proportional(12.0), TEXT_2, rect.width() - 60.0);
                            resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                        });
                        if r.clicked() {
                            if let Some(i) = at { picked.remove(i); } else { picked.push(key.clone()); }
                        }
                        ui.add_space(6.0);
                    }
                    ui.add_space(10.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, t("Salva", "Save"), true).clicked() {
                            close = true;
                            let list = picked.clone();
                            then = Some(Box::new(move |a: &mut App| {
                                let n = list.len();
                                tuning::edit(|t| t.chain = if n >= 2 { list } else { Vec::new() });
                                a.st.save_chain();
                                if n == 1 {
                                    a.info(t("Servono almeno due luci: nessuna unione.", "At least two lights are needed: nothing joined."));
                                }
                            }));
                        }
                        if pill(ui, t("Separa tutte", "Split all"), false).clicked() {
                            close = true;
                            then = Some(Box::new(|a: &mut App| {
                                tuning::edit(|t| t.chain.clear());
                                a.st.save_chain();
                            }));
                        }
                        if pill(ui, t("Annulla", "Cancel"), false).clicked() {
                            close = true;
                        }
                    });
                }
                Dialog::Device(key) => {
                    let key = key.clone();
                    then = device_menu(ui, &key, &mut close);
                }
            }
        });
        if resp.should_close() && !matches!(top, Dialog::TrayHint) {
            close = true;
        }
        if close || confirm.is_some() {
            self.dialogs.pop();
        }
        if let Some((act, value, choice)) = confirm {
            self.run_act(act, value, choice);
        }
        if let Some(f) = then {
            f(self);
        }
    }

    // ================================================================ the window

    fn go(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            self.page_moved = true;
        }
    }

    /// Feeds the effect previews: the real music while the lights are on, a made-up groove (dimmed) while stopped.
    fn step_previews(&mut self, live: Option<&Arc<Frame>>) {
        let tu = tuning::snapshot();
        let frame = match live {
            Some(f) => {
                let n = engine::LIVE.frame_no.load(std::sync::atomic::Ordering::SeqCst);
                if n == self.last_frame_no {
                    return;
                }
                self.last_frame_no = n;
                self.lit = 1.0;
                f.clone()
            }
            None => {
                self.lit = 0.55;
                match self.groove.step(&tu) {
                    Some(f) => Arc::new(f),
                    None => return,
                }
            }
        };
        for (e, pv) in self.previews.iter_mut().enumerate() {
            pv.fx.update(&frame, &tu);
            pv.fx.render(e, PREVIEW_LEDS, tu.hue as f64, &tu, &mut pv.px);
            pv.lit = true;
        }
        self.stage.fx.update(&frame, &tu);
        self.stage.fx.render(tu.direct_effect, STAGE_LEDS, tu.hue as f64, &tu, &mut self.stage.px);
        self.stage.fx.apply_drop(&mut self.stage.px, STAGE_LEDS);
        self.stage.lit = true;
        self.bass = frame.bands[0].max(frame.bands[1]) as f32 / 255.0;
    }

    /// The whole window, every frame.
    pub fn draw(&mut self, ui: &mut Ui) {
        self.handle_messages();
        self.flush_debounced();
        let frame = engine::LIVE.frame.lock().unwrap().clone();
        let on = engine::running();
        self.step_previews(if on { frame.as_ref() } else { None });
        // keep moving: 30 frames/s with music, a calmer 12 for the made-up groove while stopped
        ui.ctx().request_repaint_after(Duration::from_millis(if on || self.searching { 33 } else { 80 }));
        let peaks = engine::LIVE.peaks.load(std::sync::atomic::Ordering::SeqCst);
        self.beat = on && peaks != self.last_peaks;
        self.last_peaks = peaks;
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0, BG);
        // soft colour glow in the corner, in the colours of the effect
        let tu = tuning::snapshot();
        let c = effects::preview_color(tu.direct_effect, 0.2, &tu);
        let glow = Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8);
        // (still: a glow that moved with the music would make the whole window redraw on every frame)
        radial_glow(ui.painter(), pos2(full.right() - 140.0, full.top() + 30.0), 520.0, alpha(glow, 0.14));

        let side = Rect::from_min_max(full.min, pos2(full.left() + SIDE_W, full.bottom()));
        self.sidebar(ui, side);
        let content = Rect::from_min_max(pos2(side.right() + 28.0, full.top() + 18.0), pos2(full.right() - 22.0, full.bottom() - 14.0));
        let mini_h = if self.page == Page::Home { 0.0 } else { 74.0 };
        let page_rect = Rect::from_min_max(content.min, pos2(content.right(), content.bottom() - mini_h));
        let pid = Id::unique("page-move");
        if self.page_moved {
            self.page_moved = false;
            kick(ui, pid, 0.0);
        }
        let t = spring(ui, pid, 1.0, SOFT);
        ui.scope_builder(egui::UiBuilder::new().max_rect(page_rect.translate(vec2(0.0, (1.0 - t) * 18.0))), |ui| {
            ui.multiply_opacity(t.clamp(0.0, 1.0));
            self.top_bar(ui);
            ui.add_space(14.0);
            let id = match self.page {
                Page::Home => "home", Page::Effects => "fx", Page::Colours => "col", Page::Devices => "dev",
                Page::Audio => "audio", Page::Clock => "clock", Page::Auto => "auto", Page::Advanced => "adv",
            };
            egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width() - 14.0);
                match self.page {
                    Page::Home => self.home(ui, frame.as_deref()),
                    Page::Effects => self.effects_page(ui),
                    Page::Colours => self.colours_page(ui),
                    Page::Devices => self.devices_page(ui),
                    Page::Audio => self.audio_page(ui),
                    Page::Clock => self.clock_page(ui),
                    Page::Auto => self.auto_page(ui),
                    Page::Advanced => self.advanced_page(ui),
                }
                ui.add_space(12.0);
            });
        });
        let mini = spring(ui, Id::unique("mini"), if self.page == Page::Home { 0.0 } else { 1.0 }, SPRING);
        if mini > 0.01 {
            let r = Rect::from_min_max(pos2(content.left(), content.bottom() - 62.0), content.max).translate(vec2(0.0, (1.0 - mini) * 80.0));
            self.mini_player(ui, r);
        }
        self.show_dialogs(&ctx);
    }

    // ---------------------------------------------------------------- side menu

    fn sidebar(&mut self, ui: &mut Ui, r: Rect) {
        let painter = ui.painter_at(r);
        painter.rect_filled(r, 0, Color32::from_rgb(0x0B, 0x0D, 0x12));
        painter.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1.0, Color32::from_white_alpha(10)));
        let mut y = r.top() + 22.0;
        if let Some(logo) = &self.logo {
            egui::Image::new(logo).paint_at(ui, Rect::from_min_size(pos2(r.left() + 22.0, y), vec2(32.0, 32.0)));
        }
        painter.text(pos2(r.left() + 64.0, y + 16.0), Align2::LEFT_CENTER, "LedSync", FontId::new(18.0, bold()), TEXT);
        y += 62.0;
        let items = [
            (Page::Home, Icon::Home, t("Home", "Home")),
            (Page::Effects, Icon::Spark, t("Effetti", "Effects")),
            (Page::Colours, Icon::Palette, t("Colori e scene", "Colours and scenes")),
            (Page::Devices, Icon::Bulb, t("Dispositivi", "Devices")),
            (Page::Audio, Icon::Wave, t("Audio", "Audio")),
            (Page::Clock, Icon::Clock, t("Orologio a parole", "Word clock")),
            (Page::Auto, Icon::Bolt, t("Drop e automatismi", "Drops and automation")),
            (Page::Advanced, Icon::Tune, t("Avanzate", "Advanced")),
        ];
        let row_h = 44.0;
        let sel = items.iter().position(|(p, _, _)| *p == self.page).unwrap_or(0);
        let hy = spring(ui, Id::unique("menu-hl"), sel as f32, SPRING);
        let hl = Rect::from_min_size(pos2(r.left() + 12.0, y + hy * (row_h + 4.0)), vec2(r.width() - 24.0, row_h));
        painter.rect_filled(hl, 12, CARD_2);
        gradient_rounded(&painter, Rect::from_min_size(hl.min + vec2(0.0, 10.0), vec2(3.0, row_h - 20.0)), 1.5, &[ACCENT, ACCENT_2]);
        for (i, (page, ic, label)) in items.iter().enumerate() {
            let row = Rect::from_min_size(pos2(r.left() + 12.0, y + i as f32 * (row_h + 4.0)), vec2(r.width() - 24.0, row_h));
            let resp = ui.interact(row, Id::unique(("menu", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let h = hover(ui, &resp);
            let near = 1.0 - (hy - i as f32).abs().min(1.0);
            if h > 0.01 && i != sel {
                painter.rect_filled(row, 12, alpha(CARD_2, 0.6 * h));
            }
            let nudge = 3.0 * h + 2.0 * near;
            icon(&painter, *ic, pos2(row.left() + 24.0 + nudge, row.center().y), 18.0, lerp(TEXT_2, lerp(TEXT, ACCENT_2, 0.35), near.max(h * 0.5)));
            painter.text(pos2(row.left() + 46.0 + nudge, row.center().y), Align2::LEFT_CENTER, *label, FontId::new(14.0, if i == sel { bold() } else { egui::FontFamily::Proportional }),
                lerp(TEXT_2, TEXT, near.max(h)));
            if resp.clicked() {
                self.go(*page);
            }
        }
        // bottom: guide and language
        let mut by = r.bottom() - 24.0 - 2.0 * 38.0;
        for (i, (ic, label)) in [(Icon::Help, t("Come funziona", "How it works")), (Icon::Globe, t("Lingua", "Language"))].into_iter().enumerate() {
            let row = Rect::from_min_size(pos2(r.left() + 12.0, by), vec2(r.width() - 24.0, 36.0));
            let resp = ui.interact(row, Id::unique(("menu-b", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let h = hover(ui, &resp);
            painter.rect_filled(row, 10, alpha(CARD_2, 0.6 * h));
            icon(&painter, ic, pos2(row.left() + 24.0, row.center().y), 16.0, lerp(TEXT_3, TEXT, h));
            painter.text(pos2(row.left() + 46.0, row.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.0), lerp(TEXT_3, TEXT, h));
            if resp.clicked() {
                if i == 0 {
                    self.info(guide_text());
                } else {
                    let cur = prefs::get_string("lang", "");
                    let selected = ["", "it", "en"].iter().position(|c| *c == cur).unwrap_or(0);
                    self.dialogs.push(Dialog::Choose {
                        text: t("Lingua", "Language").into(),
                        options: vec![t("Automatica (lingua di Windows)", "Automatic (Windows language)").into(), "Italiano".into(), "English".into()],
                        selected,
                        act: Act::Language,
                    });
                }
            }
            by += 38.0;
        }
    }

    /// Page title on the left, the lights chip on the right (opens the devices).
    fn top_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(40.0);
            let title = match self.page {
                Page::Home => if engine::running() { t("In riproduzione", "Playing") } else { t("Ciao!", "Hi!") },
                Page::Effects => t("Effetti", "Effects"),
                Page::Colours => t("Colori e scene", "Colours and scenes"),
                Page::Devices => t("Dispositivi", "Devices"),
                Page::Audio => t("Audio", "Audio"),
                Page::Clock => t("Orologio a parole", "Word clock"),
                Page::Auto => t("Drop e automatismi", "Drops and automation"),
                Page::Advanced => t("Avanzate", "Advanced"),
            };
            ui.label(RichText::new(title).size(24.0).family(bold()).color(TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let tu = tuning::snapshot();
                let n = self.st.devices.iter().filter(|(k, _)| !tu.disabled.contains(k)).count();
                let label = format!("{n} {}", if n == 1 { t("luce", "light") } else { t("luci", "lights") });
                if self.lights_chip(ui, &label).clicked() {
                    self.go(Page::Devices);
                }
            });
        });
    }

    fn lights_chip(&mut self, ui: &mut Ui, label: &str) -> egui::Response {
        let on = engine::running();
        let g = ui.painter().layout_no_wrap(label.to_string(), FontId::new(13.5, bold()), TEXT);
        let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 50.0, 38.0), Sense::click());
        let h = hover(ui, &resp);
        let r = scale_rect(rect, press(ui, &resp));
        let painter = ui.painter();
        painter.rect_filled(r, 19, lerp(CARD, HOVER, h));
        // the dot breathes while playing; it has room to grow so it is never cut
        let time = ui.input(|i| i.time) as f32;
        let b = if on { 0.5 + 0.5 * (time * 4.8).sin() } else { 0.0 };
        let dc = pos2(r.left() + 20.0, r.center().y);
        let col = if on { GREEN } else { TEXT_3 };
        if on {
            painter.circle_filled(dc, 4.0 + 4.0 * b, alpha(GREEN, 0.35 * (1.0 - b)));
        }
        painter.circle_filled(dc, 4.0, col);
        painter.galley(pos2(r.left() + 34.0, r.center().y - g.size().y / 2.0), g, TEXT);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    // ---------------------------------------------------------------- home

    fn home(&mut self, ui: &mut Ui, frame: Option<&Frame>) {
        let tu = tuning::snapshot();
        let on = engine::running();
        let peak = self.beat;
        // the stage: what is playing, its strip, play and brightness
        stage_card(ui, |ui| {
            ui.horizontal(|ui| {
                let label = if on { t("IN RIPRODUZIONE", "NOW PLAYING") } else { t("PRONTO", "READY") };
                ui.label(RichText::new(label).size(12.0).family(bold()).color(if on { GREEN } else { TEXT_2 }).extra_letter_spacing(1.6));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let d = tu.drop_effects;
                    if chip(ui, if d { t("Drop attivi", "Drops on") } else { t("Drop spenti", "Drops off") }, Some(Icon::Bolt), d, 0.0).clicked() {
                        self.set_drop(!d);
                    }
                });
            });
            // the effect name slides in when it changes
            let nid = Id::unique("stage-name");
            if self.shown_effect != tu.direct_effect {
                if self.shown_effect != usize::MAX {
                    kick(ui, nid, 0.0);
                }
                self.shown_effect = tu.direct_effect;
            }
            let nt = spring(ui, nid, 1.0, SPRING);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
            let painter = ui.painter_at(r.expand2(vec2(0.0, 8.0)));
            painter.text(pos2(r.left() + (1.0 - nt) * 24.0, r.center().y), Align2::LEFT_CENTER, p(NAMES[tu.direct_effect]), FontId::new(38.0, bold()), alpha(TEXT, nt));
            let status = engine::status();
            let grad = if tu.direct_effect == PULSE { t("Colore singolo", "Single colour") } else { p(GRADIENT_NAMES[tu.gradient]) };
            let sub = if on || status.starts_with(t("Errore", "Error")) || status.starts_with(t("Fermato dopo", "Stopped after")) {
                status
            } else {
                format!("{grad}{}", t(" · premi play per iniziare", " · press play to start"))
            };
            ui.label(RichText::new(sub).size(14.0).color(TEXT_2));
            ui.add_space(18.0);
            // the strip: click it for the next effect
            let (sr, sresp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
            let sresp = sresp.on_hover_text(t("Clic per l'effetto successivo", "Click for the next effect")).on_hover_cursor(egui::CursorIcon::PointingHand);
            let s = press(ui, &sresp);
            let painter = ui.painter_at(sr.expand(6.0));
            let strip_r = Rect::from_center_size(sr.center(), vec2(sr.width() * s, 16.0));
            if self.stage.lit {
                strip(&painter, strip_r, &self.stage.px, STAGE_LEDS, &self.gamma, self.lit, true);
            }
            if sresp.clicked() {
                engine::next_effect();
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                let bass = if on { frame.map(|f| f.bands[0].max(f.bands[1]) as f32 / 255.0).unwrap_or(0.0) } else { 0.0 };
                if play_button(ui, on, bass, peak, 58.0).on_hover_text(t("Avvia / ferma", "Start / stop")).clicked() {
                    self.toggle();
                }
                ui.add_space(14.0);
                let (ir, _) = ui.allocate_exact_size(vec2(22.0, 74.0), Sense::hover());
                icon(ui.painter(), Icon::Sun, ir.center(), 20.0, TEXT_2);
                ui.add_space(6.0);
                let w = ui.available_width() - 62.0;
                let mut bri = crate::jmath::round(tu.brightness * 100.0) as i32;
                ui.allocate_ui_with_layout(vec2(w, 74.0), Layout::left_to_right(Align::Center), |ui| {
                    if slider(ui, &mut bri, 1, 100, &|v| format!("{v}%")).changed() {
                        self.set_brightness(bri);
                    }
                });
                ui.label(RichText::new(format!("{bri}%")).size(14.0).family(bold()).color(TEXT_2));
            });
        });
        ui.add_space(14.0);
        // quick switches
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            let mic = tu.mic_mode;
            if chip(ui, if mic { t("Microfono", "Microphone") } else { t("Audio del PC", "PC audio") }, Some(if mic { Icon::Mic } else { Icon::Speaker }), true, 0.0)
                .on_hover_text(t("Clic per cambiare sorgente", "Click to change the source")).clicked() {
                self.set_mic(!mic);
            }
            let pid = Id::unique("beat-chip");
            if peak && tu.beat_colors {
                kick(ui, pid, 1.0);
            }
            let pulse = spring(ui, pid, 0.0, (220.0, 16.0)).max(0.0);
            if chip(ui, t("Colori a tempo", "Colours on the beat"), Some(Icon::Palette), tu.beat_colors, pulse).clicked() {
                self.set_beat_colors(!tu.beat_colors);
            }
            let cyc = tu.auto_cycle_sec;
            let label = if cyc == 0 { t("Cambio auto", "Auto change").to_string() } else { format!("{}{cyc} s", t("Cambio ogni ", "Change every ")) };
            if chip(ui, &label, Some(Icon::Loop), cyc > 0, 0.0).clicked() {
                let opts = [0, 15, 30, 60];
                let at = opts.iter().position(|&o| o == cyc).unwrap_or(0);
                self.set_cycle(opts[(at + 1) % opts.len()]);
            }
        });
        if tu.beat_colors && !effects::follows_beat_colors(tu.direct_effect) {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{}{}", p(NAMES[tu.direct_effect]), t(" ha colori suoi: \"Colori a tempo\" non lo cambia.", " has its own colours: \"Colours on the beat\" does not change it."))).size(12.5).color(AMBER));
        }
        ui.add_space(22.0);
        // effects you use the most
        if section_link(ui, t("Effetti", "Effects"), &format!("{}{} ›", t("Tutti ", "All "), effects::COUNT)) {
            self.go(Page::Effects);
        }
        let mut list: Vec<usize> = effects::MAIN_EFFECTS.to_vec();
        if !list.contains(&tu.direct_effect) {
            list.insert(0, tu.direct_effect);
        }
        let gap = 12.0;
        let w = ((ui.available_width() - gap * (list.len() - 1) as f32) / list.len() as f32).floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &e in &list {
                if self.effect_card(ui, e, w, 92.0, false, &tu).clicked() {
                    self.select_effect(e);
                }
            }
        });
        ui.add_space(22.0);
        if section_link(ui, t("Colori", "Colours"), t("Altro ›", "More ›")) {
            self.go(Page::Colours);
        }
        self.orb_row(ui, &tu, 54.0);
        ui.add_space(18.0);
        section_link(ui, t("Scene", "Scenes"), "");
        self.scenes(ui, &tu);
    }

    fn orb_row(&mut self, ui: &mut Ui, tu: &Tuning, size: f32) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 8.0);
            for g in 0..GRADIENTS.len() {
                let stops: Vec<Color32> = GRADIENTS[g].iter().map(|&c| rgb(c)).collect();
                if orb(ui, &stops, tu.gradient == g, p(GRADIENT_NAMES[g]), size).clicked() {
                    tuning::edit(|t| t.gradient = g);
                    prefs::put("d_gradient", g as i64);
                }
            }
        });
    }

    fn scenes(&mut self, ui: &mut Ui, tu: &Tuning) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            for (i, f) in self.st.favourites().iter().enumerate() {
                let name = f["name"].as_str().unwrap_or(t("Scena", "Scene")).to_string();
                let r = chip(ui, &name, None, false, 0.0).on_hover_text(t("Clic destro per cancellare", "Right-click to delete"));
                if r.clicked() {
                    self.st.apply_favourite(f);
                }
                if r.secondary_clicked() {
                    self.dialogs.push(Dialog::Confirm { text: format!("{}{name}\"?", t("Cancellare \"", "Delete \"")), act: Act::DeleteFavourite(i) });
                }
            }
            if chip(ui, t("Salva scena", "Save scene"), Some(Icon::Plus), false, 0.0).clicked() {
                self.ask(t("Nome della scena (es. Festa, Relax, Film)", "Scene name (e.g. Party, Relax, Movie)").into(), p(NAMES[tu.direct_effect]).into(), Act::SaveFavourite);
            }
        });
    }

    fn mini_player(&mut self, ui: &mut Ui, r: Rect) {
        let tu = tuning::snapshot();
        let on = engine::running();
        let painter = ui.painter_at(r.expand(8.0));
        painter.rect_filled(r.translate(vec2(0.0, 3.0)), 20, Color32::from_black_alpha(70));
        painter.rect_filled(r, 20, CARD);
        painter.rect_stroke(r, 20, Stroke::new(1.0, Color32::from_white_alpha(14)), egui::StrokeKind::Inside);
        let body = ui.interact(Rect::from_min_max(r.min, pos2(r.right() - 80.0, r.bottom())), Id::unique("mini-body"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if body.clicked() {
            self.go(Page::Home);
        }
        let strip_r = Rect::from_min_size(pos2(r.left() + 18.0, r.center().y - 4.0), vec2(90.0, 8.0));
        if self.stage.lit {
            // the first LEDs of the stage strip
            strip(&painter, strip_r, &self.stage.px, 20, &self.gamma, self.lit, false);
        }
        fit_text(&painter, pos2(r.left() + 124.0, r.top() + 12.0), p(NAMES[tu.direct_effect]), FontId::new(15.0, bold()), TEXT, r.width() - 230.0);
        let sub = if on { engine::status() } else { t("In pausa", "Paused").to_string() };
        fit_text(&painter, pos2(r.left() + 124.0, r.top() + 34.0), &sub, FontId::proportional(12.5), TEXT_2, r.width() - 230.0);
        let br = Rect::from_center_size(pos2(r.right() - 40.0, r.center().y), vec2(58.0, 58.0));
        let bass = if on { self.bass } else { 0.0 };
        let beat = self.beat;
        let resp = ui.scope_builder(egui::UiBuilder::new().max_rect(br), |ui| play_button(ui, on, bass, beat, 42.0)).inner;
        if resp.clicked() {
            self.toggle();
        }
    }

    // ---------------------------------------------------------------- effects

    fn effects_page(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        let mut labels: Vec<&str> = vec![t("Tutti", "All")];
        labels.extend(CATEGORY_NAMES.iter().map(|c| p(*c)));
        let mut f = self.fx_filter;
        if segmented(ui, "fx-filter", &labels, &mut f) {
            self.fx_filter = f;
        }
        ui.add_space(16.0);
        let list: Vec<usize> = if self.fx_filter == 0 { (0..effects::COUNT).collect() } else { CATEGORIES[self.fx_filter - 1].to_vec() };
        let gap = 12.0;
        let cols = ((ui.available_width() + gap) / 230.0).floor().max(2.0) as usize;
        let w = ((ui.available_width() - gap * (cols - 1) as f32) / cols as f32).floor();
        for row in list.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &e in row {
                    if self.effect_card(ui, e, w, 104.0, true, &tu).clicked() {
                        self.select_effect(e);
                    }
                }
            });
            ui.add_space(gap);
        }
    }

    /// An effect card: name, (description), and its live preview strip. Lifts on hover, glows when chosen.
    fn effect_card(&mut self, ui: &mut Ui, effect: usize, w: f32, h: f32, desc: bool, tu: &Tuning) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let resp = resp.on_hover_text(p(DESCRIPTIONS[effect])).on_hover_cursor(egui::CursorIcon::PointingHand);
        let sel = tu.direct_effect == effect;
        let st = spring(ui, resp.id.with("sel"), if sel { 1.0 } else { 0.0 }, SPRING);
        let hv = hover(ui, &resp);
        let s = press(ui, &resp);
        let r = scale_rect(rect, s).translate(vec2(0.0, -2.0 * hv));
        let painter = ui.painter_at(rect.expand(8.0));
        if st > 0.01 {
            painter.rect_filled(r.expand(4.0 * st), 20, alpha(ACCENT_2, 0.12 * st));
        }
        painter.rect_filled(r, 16, lerp(CARD, HOVER, hv * 0.7));
        if st > 0.01 {
            let pv = &self.previews[effect];
            let c0 = Color32::from_rgb(pv.px[0], pv.px[1], pv.px[2]);
            let _ = c0;
            gradient_rounded(&painter, r, 16.0, &[alpha(ACCENT, 0.28 * st), alpha(ACCENT_2, 0.22 * st)]);
            painter.rect_stroke(r, 16, Stroke::new(2.0, alpha(ACCENT_2, st.min(1.0))), egui::StrokeKind::Inside);
        } else {
            painter.rect_stroke(r, 16, Stroke::new(1.0, Color32::from_white_alpha(14)), egui::StrokeKind::Inside);
        }
        let inner = r.width() - 28.0;
        fit_text(&painter, pos2(r.left() + 14.0, r.top() + 13.0), p(NAMES[effect]), FontId::new(14.5, bold()), TEXT, inner);
        if desc {
            fit_text(&painter, pos2(r.left() + 14.0, r.top() + 36.0), p(DESCRIPTIONS[effect]), FontId::proportional(12.0), TEXT_2, inner);
        }
        let sr = Rect::from_min_size(pos2(r.left() + 14.0, r.bottom() - 24.0), vec2(inner, 8.0));
        let pv = &self.previews[effect];
        if pv.lit {
            let dim = if sel { 1.0f32.max(self.lit) } else { self.lit * 0.85 };
            strip(&painter, sr, &pv.px, PREVIEW_LEDS, &self.gamma, dim, sel);
        } else {
            for i in 0..PREVIEW_LEDS {
                let c = effects::preview_color(effect, i as f64 / (PREVIEW_LEDS - 1) as f64, tu);
                let lw = inner / PREVIEW_LEDS as f32;
                painter.rect_filled(Rect::from_min_size(pos2(sr.left() + i as f32 * lw, sr.top()), vec2((lw - 1.5).max(1.0), sr.height())), 2,
                    Color32::from_rgb((c[0] / 3) as u8, (c[1] / 3) as u8, (c[2] / 3) as u8));
            }
        }
        resp
    }

    // ---------------------------------------------------------------- colours

    fn colours_page(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            section_title(ui, t("Colori", "Colours"));
            ui.add_space(6.0);
            self.orb_row(ui, &tu, 62.0);
            if tu.direct_effect == PULSE {
                let mut hue_v = tu.hue;
                if labelled_slider(ui, t("Colore della pulsazione", "Pulse colour"), &mut hue_v, 0, 359, &|v| format!("{v}°")) {
                    tuning::edit(|t| t.hue = hue_v);
                    prefs::put("d_hue", hue_v);
                }
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            let mut bri = crate::jmath::round(tu.brightness * 100.0) as i32;
            if labelled_slider(ui, t("Luminosità", "Brightness"), &mut bri, 1, 100, &|v| format!("{v}%")) {
                self.set_brightness(bri);
            }
            ui.add_space(6.0);
            let works = effects::follows_beat_colors(tu.direct_effect);
            let sub = if works {
                t("I colori avanzano a ogni battito", "Colours step forward on every beat").to_string()
            } else {
                format!("{}{}{}", t("Non vale per ", "Does not apply to "), p(NAMES[tu.direct_effect]), t(", che ha colori suoi", ", which has its own colours"))
            };
            let mut bc = tu.beat_colors;
            if toggle_row(ui, t("Colori a tempo", "Colours on the beat"), Some((&sub, if works { TEXT_2 } else { AMBER })), &mut bc) {
                self.set_beat_colors(bc);
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Scene", "Scenes"));
            ui.label(RichText::new(t("Salva effetto e colori che ti piacciono. Clic destro su una scena per cancellarla.",
                "Save the effect and colours you like. Right-click a scene to delete it.")).size(12.5).color(TEXT_2));
            ui.add_space(10.0);
            self.scenes(ui, &tu);
        });
    }

    // ---------------------------------------------------------------- devices

    fn devices_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if chip(ui, if self.searching { t("Cerco…", "Searching…") } else { t("Cerca in rete", "Search network") }, Some(Icon::Search), self.searching, 0.0).clicked() {
                self.discover();
            }
            if chip(ui, t("Aggiungi IP", "Add IP"), Some(Icon::Plus), false, 0.0).clicked() {
                self.dialogs.push(Dialog::Choose {
                    text: t("Che dispositivo è?", "What kind of device?").into(),
                    options: vec![t("WLED (o ESPHome, orologio…)", "WLED (or ESPHome, clock…)").into(), "Yeelight".into(), "Govee".into(), "Philips Hue (bridge)".into()],
                    selected: 0,
                    act: Act::AddIpKind,
                });
            }
            let joined = !tuning::snapshot().chain.is_empty();
            if chip(ui, if joined { t("Unica striscia: attiva", "Joined strip: on") } else { t("Unica striscia", "Joined strip") }, Some(Icon::Chain), joined, 0.0).clicked() {
                if self.st.devices.len() < 2 {
                    self.info(t("Servono almeno due luci.", "You need at least two lights."));
                } else {
                    let tu = tuning::snapshot();
                    self.dialogs.push(Dialog::Chain(tu.chain.iter().filter(|k| self.st.device(k).is_some()).cloned().collect()));
                }
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            ui.label(RichText::new(t("Clicca un dispositivo per le sue opzioni (nome, LED, griglia, effetto…).", "Click a device for its options (name, LEDs, grid, effect…).")).size(12.5).color(TEXT_2));
            ui.add_space(10.0);
            if self.st.devices.is_empty() && self.discovered.is_empty() {
                ui.label(RichText::new(if self.searching { t("Cerco le luci in rete…", "Searching for lights…") } else {
                    t("Nessun dispositivo. Premi \"Cerca in rete\".", "No devices. Click \"Search network\".")
                }).size(13.5).color(TEXT_2));
                ui.add_space(8.0);
            }
            let tu = tuning::snapshot();
            let devices = self.st.devices.clone();
            for (key, _) in &devices {
                let name = self.st.display_name(key);
                let kind = match tu.led_count.get(key) {
                    Some(&n) if n > 0 => format!("{n} LED"),
                    _ => self.st.kind(key),
                };
                let mut sub = format!("{kind} · {}", lights::host_of(key));
                if let Some(at) = tu.chain.iter().position(|k| k == key) {
                    sub += &format!("{}{}", t(" · striscia unica, pezzo ", " · joined strip, part "), at + 1);
                }
                if let Some(w) = tu.matrix_width.get(key) {
                    sub += &format!("{}{w}", t(" · griglia larga ", " · grid width "));
                }
                if let Some(&fx) = tu.device_effect.get(key) {
                    sub += &format!(" · {}", p(NAMES[fx]));
                }
                if tu.flipped.contains(key) {
                    sub += t(" · invertito", " · reversed");
                }
                if let Some(b) = tu.device_brightness.get(key) {
                    sub += &format!(" · {b}%");
                }
                let on = !tu.disabled.contains(key);
                let (clicked, toggled) = device_row(ui, true, &name, &sub, on);
                if let Some(v) = toggled {
                    self.set_device_on(key, v);
                } else if clicked {
                    self.dialogs.push(Dialog::Device(key.clone()));
                }
                ui.add_space(8.0);
            }
            let found = self.discovered.clone();
            for (key, name) in &found {
                if self.st.device(key).is_some() {
                    continue;
                }
                let kind = self.discovered_kind.get(key).copied().unwrap_or("wled");
                let sub = if key.starts_with("y:") {
                    t("Yeelight trovata · clicca per aggiungere", "Yeelight found · click to add")
                } else if key.starts_with("g:") {
                    t("Govee trovata · clicca per aggiungere", "Govee found · click to add")
                } else if key.starts_with("hb:") {
                    t("Bridge Philips Hue · clicca per associare", "Philips Hue bridge · click to pair")
                } else if kind == "esphome" {
                    t("ESPHome trovato · clicca per aggiungere", "ESPHome found · click to add")
                } else if kind == "esp" {
                    t("Dispositivo ESP trovato · clicca per aggiungere", "ESP device found · click to add")
                } else {
                    t("WLED trovato · clicca per aggiungere", "WLED found · click to add")
                };
                let host = lights::host_of(key.strip_prefix("hb:").unwrap_or(key)).to_string();
                let (clicked, _) = device_row(ui, false, name, &format!("{sub} · {host}"), false);
                if clicked {
                    if let Some(b) = key.strip_prefix("hb:") {
                        self.dialogs.push(Dialog::Confirm { text: hue_press_text(), act: Act::PairHue(b.to_string()) });
                    } else {
                        self.add_device(key, Some(name));
                        // not a WLED: its LED count cannot be read, so ask for it right away
                        if kind == "esphome" || kind == "esp" {
                            let note = if kind == "esphome" {
                                t("Ricorda: in ESPHome la luce deve essere accesa con l'effetto \"wled\".\n\n", "Remember: in ESPHome the light must be on with the \"wled\" effect.\n\n")
                            } else {
                                ""
                            };
                            self.ask(led_count_text(note, name), String::new(), Act::LedCount(key.clone()));
                        }
                    }
                }
                ui.add_space(8.0);
            }
        });
    }

    // ---------------------------------------------------------------- audio

    fn audio_page(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            section_title(ui, t("Cosa ascoltare", "What to listen to"));
            ui.add_space(6.0);
            let mut s = if tu.mic_mode { 1 } else { 0 };
            if segmented(ui, "src", &[t("Audio del PC", "PC audio"), t("Microfono", "Microphone")], &mut s) {
                self.set_mic(s == 1);
            }
            let dev = engine::LIVE.audio_device.lock().unwrap().clone();
            if let (true, Some(d)) = (engine::running(), dev) {
                ui.add_space(8.0);
                ui.label(RichText::new(format!("{}{d}", t("Sto ascoltando: ", "Listening to: "))).size(12.5).color(TEXT_2));
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Regolazioni", "Tuning"));
            let mut v = 50 - tu.range_db as i32;
            if labelled_slider(ui, t("Reattività", "Responsiveness"), &mut v, 0, 40, &|v| format!("{}%", crate::jmath::round(v as f64 * 2.5))) {
                tuning::edit(|t| t.range_db = (50 - v) as f64);
                prefs::put("t_range", 50 - v);
            }
            for (label, key, cur) in [(t("Bassi", "Bass"), "t_bass", tu.bass_db), (t("Medi", "Mids"), "t_mid", tu.mid_db), (t("Alti", "Highs"), "t_treble", tu.treble_db)] {
                let mut v = cur as i32 + 12;
                if labelled_slider(ui, label, &mut v, 0, 24, &|v| { let db = v - 12; format!("{}{db} dB", if db > 0 { "+" } else { "" }) }) {
                    let db = (v - 12) as f64;
                    tuning::edit(|t| match key { "t_bass" => t.bass_db = db, "t_mid" => t.mid_db = db, _ => t.treble_db = db });
                    prefs::put(key, v - 12);
                }
            }
            let mut v = tu.gate as i32;
            if labelled_slider(ui, t("Soglia rumore", "Noise gate"), &mut v, 0, 150, &|v| format!("{}%", crate::jmath::round(v as f64 / 2.55))) {
                tuning::edit(|t| t.gate = v as f64);
                prefs::put("t_gate", v);
            }
            let mut v = crate::jmath::round(tu.decay * 100.0) as i32;
            if labelled_slider(ui, t("Scia", "Trail"), &mut v, 50, 95, &|v| if v <= 60 { t("corta", "short").into() } else if v >= 88 { t("lunga", "long").into() } else { t("media", "medium").into() }) {
                tuning::edit(|t| t.decay = v as f64 / 100.0);
                prefs::put("t_decay", v);
            }
            let mut v = 200 - crate::jmath::round(tu.beat_ratio * 100.0) as i32;
            if labelled_slider(ui, t("Sensibilità battito", "Beat sensitivity"), &mut v, 0, 90, &|v| format!("{}%", crate::jmath::round(v as f64 / 0.9))) {
                tuning::edit(|t| t.beat_ratio = (200 - v) as f64 / 100.0);
                prefs::put("t_beat", 200 - v);
            }
            let mut v = tu.delay_ms / 10;
            if labelled_slider(ui, t("Ritardo luci (casse Bluetooth)", "Light delay (Bluetooth speakers)"), &mut v, 0, 50, &|v| format!("{} ms", v * 10)) {
                tuning::edit(|t| t.delay_ms = v * 10);
                prefs::put("t_delay", v * 10);
            }
            ui.add_space(10.0);
            if chip(ui, t("Ripristina valori audio", "Reset audio settings"), Some(Icon::Loop), false, 0.0).clicked() {
                self.st.reset_audio_tuning();
            }
        });
    }

    // ---------------------------------------------------------------- word clock

    fn clock_page(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            let mut v = tu.clock_time_only;
            if toggle_row(ui, t("Solo l'ora", "Only the time"), Some((t("Gli effetti accendono solo le parole dell'ora; sul drop si accende tutto l'orologio.",
                "Effects light only the words of the time; on a drop the whole clock lights up."), TEXT_2)), &mut v) {
                tuning::edit(|t| t.clock_time_only = v);
                prefs::put("clock_time", v);
            }
            ui.add_space(4.0);
            ui.label(RichText::new(t("Spegni \"colora solo l'ora\" nelle impostazioni dell'orologio, altrimenti nasconde il resto.",
                "Turn off \"colour only time\" in the clock's own settings, otherwise it hides the rest.")).size(12.0).color(TEXT_3));
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Sul drop", "On a drop"));
            ui.add_space(6.0);
            let mut s = tu.clock_drop.clamp(0, 2) as usize;
            if segmented(ui, "clock-drop", &[t("Niente", "Nothing"), t("Tutto acceso", "All lit"), t("Effetto ovunque 5 s", "Effect everywhere 5 s")], &mut s) {
                tuning::edit(|t| t.clock_drop = s as i32);
                prefs::put("clock_drop", s as i64);
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Parole a tempo", "Words on the beat"));
            ui.label(RichText::new(t("L'effetto fatto per l'orologio: le parole si accendono a tempo e ogni due battute compare l'ora. In Dispositivi imposta la griglia dell'orologio a 11 colonne.",
                "The effect made for the clock: words light up on the beat and every two bars the time shows. In Devices set the clock's grid to 11 columns.")).size(12.5).color(TEXT_2));
            ui.add_space(10.0);
            let sel = tu.direct_effect == effects::WORDS;
            if chip(ui, if sel { t("In uso", "In use") } else { t("Usa Parole a tempo", "Use Words on the beat") }, Some(Icon::Clock), sel, 0.0).clicked() {
                self.select_effect(effects::WORDS);
            }
        });
    }

    // ---------------------------------------------------------------- drops and automation

    fn auto_page(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            let mut d = tu.drop_effects;
            if toggle_row(ui, t("Riconosci i drop", "Detect drops"), Some((t("Nella salita le luci si calmano, sul drop esplodono.", "Lights calm down in the build-up and burst on the drop."), TEXT_2)), &mut d) {
                self.set_drop(d);
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Cambio automatico", "Automatic change"));
            ui.add_space(6.0);
            let opts = [0, 15, 30, 60];
            let mut s = opts.iter().position(|&o| o == tu.auto_cycle_sec).unwrap_or(0);
            if segmented(ui, "cycle", &[t("Spento", "Off"), "15 s", "30 s", "60 s"], &mut s) {
                self.set_cycle(opts[s]);
            }
            ui.add_space(6.0);
            ui.label(RichText::new(t("Cambia effetto da solo, sempre sul battito.", "Changes effect by itself, always on the beat.")).size(12.0).color(TEXT_3));
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Spegni col silenzio", "Stop on silence"));
            ui.add_space(6.0);
            let opts = [0, 5, 15, 30];
            let mut s = opts.iter().position(|&o| o == tu.auto_off_min).unwrap_or(0);
            if segmented(ui, "off", &[t("Mai", "Never"), "5 min", "15 min", "30 min"], &mut s) {
                tuning::edit(|t| t.auto_off_min = opts[s]);
                prefs::put("auto_off", opts[s]);
            }
        });
    }

    // ---------------------------------------------------------------- advanced

    fn advanced_page(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            section_title(ui, "Windows");
            let mut auto = self.autostart_on;
            if toggle_row(ui, t("Avvia LedSync insieme a Windows", "Start LedSync with Windows"), Some((t("Resta vicino all'orologio, pronto.", "It waits next to the clock."), TEXT_2)), &mut auto) {
                if crate::autostart::set(auto) {
                    self.autostart_on = auto;
                } else {
                    self.info(t("Non sono riuscito a cambiare l'avvio automatico.", "Could not change the automatic start."));
                }
            }
            let mut ass = prefs::get_bool("auto_start_sync", false);
            if toggle_row(ui, t("Accendi le luci appena LedSync si apre", "Start the lights as soon as LedSync opens"), None, &mut ass) {
                prefs::put("auto_start_sync", ass);
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Forma dell'effetto", "Effect shape"));
            let mut v = tu.mirror;
            if toggle_row(ui, t("Specchia dal centro", "Mirror from the centre"), None, &mut v) {
                tuning::edit(|t| t.mirror = v);
                prefs::put("d_mirror", v);
            }
            let mut v = tu.additive;
            if toggle_row(ui, t("Energy: mescola i colori", "Energy: blend colours"), None, &mut v) {
                tuning::edit(|t| t.additive = v);
                prefs::put("d_additive", v);
            }
            let mut v = tu.blur;
            if labelled_slider(ui, t("Sfocatura", "Blur"), &mut v, 0, 10, &|v| v.to_string()) {
                tuning::edit(|t| t.blur = v);
                prefs::put("d_blur", v);
            }
            let mut v = tu.roll;
            if labelled_slider(ui, t("Rotazione colori", "Colour roll"), &mut v, 0, 10, &|v| if v == 0 { t("ferma", "off").into() } else { v.to_string() }) {
                tuning::edit(|t| t.roll = v);
                prefs::put("d_roll", v);
            }
            let mut v = tu.scroll_speed;
            if labelled_slider(ui, t("Velocità di scorrimento", "Scroll speed"), &mut v, 1, 10, &|v| v.to_string()) {
                tuning::edit(|t| t.scroll_speed = v);
                prefs::put("d_speed", v);
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Effetti di WLED", "WLED effects"));
            ui.label(RichText::new(t("In alternativa agli effetti dell'app, il PC può mandare solo l'audio e lasciare l'effetto a WLED (Sound Reactive, Sync \"Receive\" porta 11988).",
                "Instead of the app's effects, the PC can send just the audio and let WLED run the effect (Sound Reactive, Sync \"Receive\" port 11988).")).size(12.5).color(TEXT_2));
            let mut use_wled = !tu.direct_mode;
            if toggle_row(ui, t("Usa gli effetti di WLED", "Use WLED's effects"), None, &mut use_wled) {
                tuning::edit(|t| t.direct_mode = !use_wled);
                prefs::put("mode_direct", !use_wled);
            }
            if use_wled {
                if chip(ui, t("Carica effetti audio di WLED", "Load WLED audio effects"), Some(Icon::Search), false, 0.0).clicked() {
                    self.load_wled_effects();
                }
                ui.add_space(8.0);
                let labels = self.wled_fx.1.clone();
                let shown = self.wled_fx_sel.and_then(|i| labels.get(i).cloned()).unwrap_or_else(|| "—".into());
                egui::ComboBox::from_id_salt("wledfx").width(420.0).selected_text(shown).show_ui(ui, |ui| {
                    for (i, l) in labels.iter().enumerate() {
                        if ui.selectable_label(self.wled_fx_sel == Some(i), l.as_str()).clicked() {
                            self.wled_fx_sel = Some(i);
                            let id = self.wled_fx.0[i];
                            self.send_wled(format!("{{\"seg\":{{\"fx\":{id}}}}}"));
                        }
                    }
                });
                let mut sx = prefs::get_int("wled_sx", 128) as i32;
                if labelled_slider(ui, t("Velocità effetto", "Effect speed"), &mut sx, 0, 255, &|v| v.to_string()) {
                    prefs::put("wled_sx", sx);
                    self.send_wled_debounced(format!("{{\"seg\":{{\"sx\":{sx}}}}}"));
                }
                let mut ix = prefs::get_int("wled_ix", 180) as i32;
                if labelled_slider(ui, t("Intensità effetto", "Effect intensity"), &mut ix, 0, 255, &|v| v.to_string()) {
                    prefs::put("wled_ix", ix);
                    self.send_wled_debounced(format!("{{\"seg\":{{\"ix\":{ix}}}}}"));
                }
            }
        });
    }

    // ---------------------------------------------------------------- one setting, one place to change it

    fn set_brightness(&mut self, bri: i32) {
        tuning::edit(|t| t.brightness = bri as f64 / 100.0);
        prefs::put("app_bri", bri);
        if !tuning::snapshot().direct_mode {
            self.send_wled_debounced(format!("{{\"on\":true,\"bri\":{}}}", crate::jmath::round(bri as f64 * 2.55)));
        }
    }

    fn set_beat_colors(&mut self, on: bool) {
        tuning::edit(|t| t.beat_colors = on);
        prefs::put("beat_colors", on);
    }

    fn set_drop(&mut self, on: bool) {
        tuning::edit(|t| t.drop_effects = on);
        prefs::put("drop_fx", on);
    }

    fn set_cycle(&mut self, sec: i32) {
        tuning::edit(|t| t.auto_cycle_sec = sec);
        prefs::put("auto_cycle", sec);
    }

    fn set_mic(&mut self, mic: bool) {
        tuning::edit(|t| t.mic_mode = mic);
        prefs::put("mic_mode", mic);
        self.restart_if_running();
    }

    pub fn show_tray_hint_once(&mut self) -> bool {
        if prefs::get_bool("tray_hint_seen", false) {
            return false;
        }
        prefs::put("tray_hint_seen", true);
        self.dialogs.push(Dialog::TrayHint);
        true
    }
}

fn self_name(key: &str) -> String {
    Settings::load_names_only().display_name(key)
}

fn hue_press_text() -> String {
    t("Premi il pulsante rotondo sul bridge Philips Hue, poi clicca OK entro 30 secondi.",
        "Press the round button on the Philips Hue bridge, then click OK within 30 seconds.").into()
}

fn led_count_text(note: &str, name: &str) -> String {
    format!("{note}{}{name}{}", t("Quanti LED ha ", "How many LEDs does "), t("? (vuoto = leggilo dal WLED)", " have? (empty = read it from WLED)"))
}

/// The options of one device, shown as a dialog when it is clicked.
fn device_menu(ui: &mut Ui, key: &str, close: &mut bool) -> Option<Box<dyn FnOnce(&mut App)>> {
    let st = Settings::load_names_only();
    let name = st.display_name(key);
    let tu = tuning::snapshot();
    let mut then: Option<Box<dyn FnOnce(&mut App)>> = None;
    ui.label(RichText::new(name.as_str()).size(18.0).strong().color(TEXT));
    ui.label(RichText::new(format!("{} · {}", st.kind(key), lights::host_of(key))).size(12.0).color(TEXT_2));
    ui.add_space(12.0);
    let k = key.to_string();
    let n = name.clone();
    if menu_item(ui, t("Rinomina", "Rename")) {
        let (k, n) = (k.clone(), n.clone());
        then = Some(Box::new(move |a: &mut App| a.ask(t("Nuovo nome", "New name").into(), n, Act::Rename(k))));
    }
    let own = tu.device_brightness.get(key).copied().unwrap_or(100);
    if menu_item(ui, &format!("{}{own}%", t("Luminosità: ", "Brightness: "))) {
        let k = k.clone();
        then = Some(Box::new(move |a: &mut App| a.dialogs.push(Dialog::Brightness(k))));
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("Effetto:", "Effect:")).size(14.0).color(TEXT));
        let cur = tu.device_effect.get(key).copied();
        let shown = cur.map(|e| p(NAMES[e])).unwrap_or(t("come gli altri", "same as the others"));
        egui::ComboBox::from_id_salt("devfx").width(240.0).selected_text(shown).height(400.0).show_ui(ui, |ui| {
            if ui.selectable_label(cur.is_none(), t("Come gli altri", "Same as the others")).clicked() {
                tuning::edit(|t| t.device_effect.remove(key));
                st.save_device_settings();
            }
            ui.separator();
            for (i, nm) in NAMES.iter().enumerate() {
                if ui.selectable_label(cur == Some(i), p(*nm)).clicked() {
                    tuning::edit(|t| t.device_effect.insert(key.to_string(), i));
                    st.save_device_settings();
                }
            }
        });
    });
    ui.add_space(4.0);
    if !lights::is_color_key(key) {
        let mut flip = tu.flipped.contains(key);
        if ui.checkbox(&mut flip, RichText::new(t("Direzione invertita", "Reversed direction")).size(14.0)).changed() {
            tuning::edit(|t| if flip { t.flipped.insert(key.to_string()); } else { t.flipped.remove(key); });
            st.save_device_settings();
        }
        let leds = tu.led_count.get(key).map(|n| n.to_string()).unwrap_or_else(|| t("automatico", "automatic").into());
        if menu_item(ui, &format!("{}{leds}", t("Numero di LED: ", "Number of LEDs: "))) {
            let (k, n) = (k.clone(), n.clone());
            let cur = tu.led_count.get(key).map(|n| n.to_string()).unwrap_or_default();
            then = Some(Box::new(move |a: &mut App| a.ask(led_count_text("", &n), cur, Act::LedCount(k))));
        }
        let shape = match tu.matrix_width.get(key) {
            Some(w) => format!("{}{w}{}", t("griglia da ", "grid of "), t(" colonne", " columns")),
            None => t("striscia", "strip").into(),
        };
        if menu_item(ui, &format!("{}{shape}", t("Forma: ", "Shape: "))) {
            let (k, n) = (k.clone(), n.clone());
            let cur = tu.matrix_width.get(key).map(|n| n.to_string()).unwrap_or_default();
            then = Some(Box::new(move |a: &mut App| a.ask(format!("{}{n}{}", t("Se ", "If "),
                t(" è una griglia (LED riga per riga dall'alto a sinistra), scrivi quante colonne ha.\nVuoto = striscia.",
                    " is a grid (LEDs row by row from the top left), enter how many columns it has.\nEmpty = strip.")), cur, Act::Matrix(k))));
        }
        if menu_item(ui, t("Apri la pagina di WLED", "Open the WLED page")) {
            crate::open_url(&format!("http://{key}"));
        }
    }
    if let Some(ip) = key.strip_prefix("y:") {
        if menu_item(ui, t("Prova luce (controlla il collegamento)", "Test light (check the connection)")) {
            let (ip, n) = (ip.to_string(), n.clone());
            then = Some(Box::new(move |a: &mut App| {
                if engine::running() {
                    a.info(t("Premi Ferma prima della prova", "Click Stop before the test"));
                    return;
                }
                let (tx, ctx) = a.send();
                std::thread::spawn(move || {
                    let rep = yeelight::test(&ip);
                    let _ = tx.send(Msg::Info(format!("{}{n}\n\n{rep}", t("Prova ", "Test "))));
                    ctx.request_repaint();
                });
                a.info(t("Controllo in corso… la luce dovrebbe diventare rossa, poi verde, poi lampeggiare blu/rossa.",
                    "Checking… the light should turn red, then green, then flash blue/red."));
            }));
        }
    }
    ui.add_space(6.0);
    ui.separator();
    if menu_item(ui, t("Togli dispositivo", "Remove device")) {
        let (k, n) = (k.clone(), n.clone());
        then = Some(Box::new(move |a: &mut App| a.dialogs.push(Dialog::Confirm { text: format!("{}{n}?", t("Togliere ", "Remove ")), act: Act::Remove(k) })));
    }
    ui.add_space(12.0);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if pill(ui, t("Chiudi", "Close"), true).clicked() {
            *close = true;
        }
    });
    if then.is_some() {
        *close = true;
    }
    then
}

fn guide_text() -> String {
    t("Come funziona\n\n\
1. Premi \"Cerca in rete\": LedSync trova da solo WLED, Yeelight, Govee e il bridge Philips Hue. Se una luce non compare, usa \"Aggiungi IP\".\n\
    PC e luci devono essere sulla stessa rete di casa. Se Windows chiede il permesso del firewall, consenti le reti private.\n\n\
2. Prepara le luci (una volta sola):\n\
    • WLED: niente da fare.\n\
    • Yeelight: nell'app Yeelight attiva \"Controllo LAN\".\n\
    • Govee: nell'app Govee Home attiva \"LAN Control\".\n\
    • Philips Hue: aggiungi il bridge e premi il suo pulsante quando te lo chiedo.\n\n\
3. Fai partire la musica (Spotify, YouTube, giochi, film: qualsiasi cosa suoni sul PC) e premi Avvia.\n\n\
Chiudendo la finestra LedSync resta acceso vicino all'orologio: clic destro sull'icona per fermarlo o uscire.",
        "How it works\n\n\
1. Click \"Search network\": LedSync finds WLED, Yeelight, Govee and the Philips Hue bridge by itself. If a light is missing, use \"Add IP\".\n\
    PC and lights must be on the same home network. If Windows asks for firewall permission, allow private networks.\n\n\
2. Prepare your lights (only once):\n\
    • WLED: nothing to do.\n\
    • Yeelight: enable \"LAN Control\" in the Yeelight app.\n\
    • Govee: enable \"LAN Control\" in the Govee Home app.\n\
    • Philips Hue: add the bridge and press its button when asked.\n\n\
3. Play some music (Spotify, YouTube, games, films: anything playing on the PC) and click Start.\n\n\
Closing the window keeps LedSync running next to the clock: right-click its icon to stop it or exit.").into()
}

// ==================================================================== look & widgets

pub fn bold() -> egui::FontFamily {
    egui::FontFamily::Name("bold".into())
}

fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // Segoe UI on Windows (the system font), DejaVu elsewhere; symbols (✓ ♪ ●) from Segoe UI Symbol
    let candidates: &[(&str, &[&str])] = &[
        ("regular", &["C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]),
        ("bold", &["C:\\Windows\\Fonts\\seguisb.ttf", "C:\\Windows\\Fonts\\segoeuib.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"]),
        ("symbols", &["C:\\Windows\\Fonts\\seguisym.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]),
    ];
    let mut loaded = HashMap::new();
    for (name, paths) in candidates {
        if let Some(data) = paths.iter().find_map(|p| std::fs::read(p).ok()) {
            fonts.font_data.insert(name.to_string(), Arc::new(egui::FontData::from_owned(data)));
            loaded.insert(*name, true);
        }
    }
    let prop = fonts.families.entry(egui::FontFamily::Proportional).or_default();
    if loaded.contains_key("regular") {
        prop.insert(0, "regular".into());
    }
    if loaded.contains_key("symbols") {
        prop.push("symbols".into());
    }
    let mut b: Vec<String> = Vec::new();
    if loaded.contains_key("bold") {
        b.push("bold".into());
    }
    b.extend(fonts.families[&egui::FontFamily::Proportional].iter().cloned());
    fonts.families.insert(bold(), b);
    ctx.set_fonts(fonts);

    ctx.global_style_mut(|s| {
        s.visuals = egui::Visuals::dark();
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = Color32::from_rgb(0x12, 0x14, 0x1C);
        v.faint_bg_color = CARD_2;
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(1.0, TEXT);
        v.hyperlink_color = ACCENT;
        v.window_corner_radius = CornerRadius::same(14);
        v.menu_corner_radius = CornerRadius::same(10);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
            w.corner_radius = CornerRadius::same(8);
        }
        v.widgets.inactive.bg_fill = CARD_2;
        v.widgets.inactive.weak_bg_fill = CARD_2;
        v.widgets.hovered.bg_fill = Color32::from_rgb(0x2C, 0x31, 0x42);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2C, 0x31, 0x42);
        v.widgets.active.bg_fill = ACCENT;
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(14.0, 7.0);
        s.spacing.slider_width = 260.0;
        s.spacing.interact_size.y = 26.0;
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(14.0));
    });
}

fn rgb(c: i32) -> Color32 {
    Color32::from_rgb((c >> 16 & 255) as u8, (c >> 8 & 255) as u8, (c & 255) as u8)
}

/// A rounded group of settings.
fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(CARD).corner_radius(20).inner_margin(20).stroke(Stroke::new(1.0, Color32::from_white_alpha(10))).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// The home page's big card, a little brighter at the top.
fn stage_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(Color32::from_rgb(0x17, 0x1A, 0x25)).corner_radius(24).inner_margin(egui::Margin { left: 26, right: 26, top: 20, bottom: 12 })
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(14))).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn section_title(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(16.0).family(bold()).color(TEXT));
    ui.add_space(4.0);
}

/// A section heading with a link on the right ("All 37 ›"); true when the link is clicked.
fn section_link(ui: &mut Ui, title: &str, link: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(17.0).family(bold()).color(TEXT));
        if !link.is_empty() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.add(egui::Label::new(RichText::new(link).size(13.5).color(TEXT_2)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
                if r.hovered() {
                    ui.painter().line_segment([r.rect.left_bottom(), r.rect.right_bottom()], Stroke::new(1.0, TEXT_2));
                }
                clicked = r.clicked();
            });
        }
    });
    ui.add_space(10.0);
    clicked
}

fn pill(ui: &mut Ui, text: &str, primary: bool) -> egui::Response {
    let font = FontId::new(13.5, bold());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::WHITE);
    let (rect, resp) = ui.allocate_exact_size(vec2((g.size().x + 32.0).max(72.0), 36.0), Sense::click());
    let h = hover(ui, &resp);
    let r = scale_rect(rect, press(ui, &resp));
    let painter = ui.painter();
    if primary {
        gradient_rounded(painter, r, 18.0, &[lerp(ACCENT, Color32::WHITE, 0.1 * h), lerp(ACCENT_2, Color32::WHITE, 0.1 * h)]);
    } else {
        painter.rect_filled(r, 18, lerp(CARD_2, HOVER, h));
        painter.rect_stroke(r, 18, Stroke::new(1.0, Color32::from_white_alpha(30)), egui::StrokeKind::Inside);
    }
    painter.galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn menu_item(ui: &mut Ui, text: &str) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let h = hover(ui, &resp);
    ui.painter().rect_filled(rect, 10, alpha(CARD_2, h));
    ui.painter().text(pos2(rect.left() + 12.0 + 3.0 * h, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(14.0), TEXT);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Paints a text cut with "…" to fit the width.
fn fit_text(painter: &egui::Painter, at: Pos2, s: &str, font: FontId, color: Color32, width: f32) {
    let mut text = s.to_string();
    let mut g = painter.layout_no_wrap(text.clone(), font.clone(), color);
    if g.size().x > width {
        while text.chars().count() > 1 {
            text.pop();
            g = painter.layout_no_wrap(format!("{}…", text.trim_end()), font.clone(), color);
            if g.size().x <= width {
                break;
            }
        }
    }
    painter.galley(at, g, color);
}

/// A setting with a switch on the right and an optional line under its name; true when flipped.
fn toggle_row(ui: &mut Ui, label: &str, sub: Option<(&str, Color32)>, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(48.0);
        let w = ui.available_width() - 60.0;
        ui.allocate_ui_with_layout(vec2(w, 40.0), Layout::top_down(Align::Min), |ui| {
            ui.set_min_width(w);
            ui.add(egui::Label::new(RichText::new(label).size(14.5).family(bold()).color(TEXT)).wrap());
            if let Some((s, c)) = sub {
                ui.add(egui::Label::new(RichText::new(s).size(12.5).color(c)).wrap());
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            changed = toggle(ui, value).changed();
        });
    });
    changed
}

/// Name and value on a line, the animated slider under it; true when moved.
fn labelled_slider(ui: &mut Ui, label: &str, value: &mut i32, min: i32, max: i32, fmt: &dyn Fn(i32) -> String) -> bool {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(14.5).family(bold()).color(TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(fmt(*value)).size(13.5).color(TEXT_2));
        });
    });
    slider(ui, value, min, max, fmt).changed()
}

/// One device in the list: its icon, name and details, and an on/off switch for added ones.
/// Returns (row clicked, switch flipped to).
fn device_row(ui: &mut Ui, added: bool, title: &str, subtitle: &str, on: bool) -> (bool, Option<bool>) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 62.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let h = hover(ui, &resp);
    let lit = spring(ui, resp.id.with("lit"), if on { 1.0 } else { 0.0 }, SOFT);
    let r = rect.translate(vec2(2.0 * h, 0.0));
    let painter = ui.painter();
    if added {
        painter.rect_filled(r, 14, lerp(CARD_2, HOVER, h));
    } else {
        // dashed outline for lights found but not added yet
        let s = Stroke::new(1.0, Color32::from_white_alpha((68.0 + 60.0 * h) as u8));
        let q = r.shrink(0.5);
        for (a, b) in [(q.left_top(), q.right_top()), (q.right_top(), q.right_bottom()), (q.right_bottom(), q.left_bottom()), (q.left_bottom(), q.left_top())] {
            painter.add(egui::Shape::dashed_line(&[a, b], s, 6.0, 4.0));
        }
    }
    let ic = pos2(r.left() + 30.0, r.center().y);
    painter.circle_filled(ic, 18.0, lerp(Color32::from_rgb(0x2A, 0x2F, 0x3E), alpha(GREEN, 0.18), lit));
    icon(painter, if added { Icon::Bulb } else { Icon::Plus }, ic, 18.0, if added { lerp(TEXT_3, GREEN, lit) } else { ACCENT_2 });
    let text_w = w - 70.0 - if added { 70.0 } else { 8.0 };
    fit_text(painter, pos2(r.left() + 60.0, r.top() + 11.0), title, FontId::new(14.5, bold()), TEXT, text_w);
    fit_text(painter, pos2(r.left() + 60.0, r.top() + 34.0), subtitle, FontId::proportional(12.0), TEXT_2, text_w);
    let mut flipped = None;
    if added {
        let sw = Rect::from_center_size(pos2(rect.right() - 38.0, rect.center().y), vec2(48.0, 28.0));
        let mut v = on;
        let r = ui.place(sw, |ui: &mut Ui| toggle(ui, &mut v));
        if r.changed() {
            flipped = Some(v);
        }
    }
    (resp.clicked() && flipped.is_none(), flipped)
}

/// A made-up song (kick, bass line, hi-hat, lead) for the effect previews while the lights are stopped,
/// so the window always shows what each effect does.
struct Groove {
    an: crate::analyzer::AudioAnalyzer,
    pos: u64,
    started: Option<Instant>,
    noise: crate::jmath::JRandom,
    buf: Vec<i16>,
    packet: [u8; crate::analyzer::PACKET_SIZE],
}

impl Groove {
    fn new() -> Self {
        Groove {
            an: crate::analyzer::AudioAnalyzer::new(crate::audio::SAMPLE_RATE),
            pos: 0,
            started: None,
            noise: crate::jmath::JRandom::new(7),
            buf: vec![0; GROOVE_HOP],
            packet: [0; crate::analyzer::PACKET_SIZE],
        }
    }

    /// Catches up with the clock (at most a few hops after a pause); None when no new hop is due.
    fn step(&mut self, tu: &Tuning) -> Option<crate::analyzer::Frame> {
        let rate = crate::audio::SAMPLE_RATE as f64;
        let start = *self.started.get_or_insert_with(Instant::now);
        let due = (start.elapsed().as_secs_f64() * rate) as u64;
        if due < self.pos + GROOVE_HOP as u64 {
            return None;
        }
        // after a pause (window hidden) skip ahead instead of replaying it all
        if due > self.pos + 4 * GROOVE_HOP as u64 {
            self.pos = due - 2 * GROOVE_HOP as u64;
        }
        while self.pos + GROOVE_HOP as u64 <= due {
            for i in 0..GROOVE_HOP {
                let t = (self.pos + i as u64) as f64 / rate;
                let beat = t % 0.5;
                let kick = (2.0 * std::f64::consts::PI * (50.0 + 80.0 * (-beat * 30.0).exp()) * beat).sin() * (-beat * 8.0).exp();
                let bass = 0.3 * (2.0 * std::f64::consts::PI * (55.0 * (1.0 + ((t / 2.0) as i64 % 4) as f64 / 4.0)) * t).sin();
                let hat = if t % 0.25 > 0.125 && t % 0.25 < 0.15 { (self.noise.next_double() - 0.5) * 0.4 } else { 0.0 };
                let lead = 0.15 * (2.0 * std::f64::consts::PI * 660.0 * (1.0 + ((t * 4.0) as i64 % 3) as f64 / 6.0) * t).sin();
                self.buf[i] = ((kick * 0.8 + bass + hat + lead) * 12000.0).clamp(-32767.0, 32767.0) as i16;
            }
            self.an.process(&self.buf, tu, &mut self.packet);
            self.pos += GROOVE_HOP as u64;
        }
        Some(self.an.frame())
    }
}
