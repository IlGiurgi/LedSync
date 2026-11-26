// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! The LedSync window: start/stop, devices, effects, colours and settings (same layout as the earlier
//! Java version for Windows: a left column with the big button and the devices, tabs on the right).

use crate::analyzer::Frame;
use crate::discovery;
use crate::effects::{self, DirectEffects, CATEGORIES, CATEGORY_NAMES, DESCRIPTIONS, GRADIENTS, GRADIENT_NAMES, NAMES, PULSE};
use crate::engine;
use crate::i18n::{p, t};
use crate::lights::{self, hue, wled, yeelight};
use crate::prefs;
use crate::settings::Settings;
use crate::tuning::{self, Tuning};
use egui::{self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Id, Layout, Mesh, Pos2, Rect, RichText, Sense, Stroke, Ui};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const BG: Color32 = Color32::from_rgb(0x0E, 0x10, 0x16);
pub const CARD: Color32 = Color32::from_rgb(0x18, 0x1B, 0x24);
pub const CARD_2: Color32 = Color32::from_rgb(0x22, 0x26, 0x33);
pub const TEXT: Color32 = Color32::from_rgb(0xED, 0xEE, 0xF3);
pub const TEXT_2: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xB4);
pub const ACCENT: Color32 = Color32::from_rgb(0x8B, 0x5C, 0xF6);
pub const ACCENT_2: Color32 = Color32::from_rgb(0xEC, 0x48, 0x99);
pub const GREEN: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);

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
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Effects,
    Colours,
    Settings,
}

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
    tab: Tab,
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
            st, tx, rx, ctx: egui::Context::default(), tab: Tab::Effects, dialogs: Vec::new(), discovered: Vec::new(),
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

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if let Some(logo) = &self.logo {
                ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(44.0, 44.0)));
            }
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("LedSync").size(26.0).strong().color(TEXT));
                ui.label(RichText::new(t("Le tue luci a tempo con la musica del PC", "Your lights in time with your PC's music")).size(13.5).color(TEXT_2));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, t("Come funziona", "How it works"), false).clicked() {
                    self.info(guide_text());
                }
                if pill(ui, if crate::i18n::is_it() { "IT" } else { "EN" }, false).clicked() {
                    let cur = prefs::get_string("lang", "");
                    let selected = ["", "it", "en"].iter().position(|c| *c == cur).unwrap_or(0);
                    self.dialogs.push(Dialog::Choose {
                        text: t("Lingua", "Language").into(),
                        options: vec![t("Automatica (lingua di Windows)", "Automatic (Windows language)").into(), "Italiano".into(), "English".into()],
                        selected,
                        act: Act::Language,
                    });
                }
            });
        });
    }

    fn hero(&mut self, ui: &mut Ui, frame: Option<&Frame>) {
        card(ui, |ui| {
            ui.vertical_centered(|ui| {
                if power_button(ui, engine::running()).clicked() {
                    self.toggle();
                }
                ui.add_space(10.0);
                let on = engine::running();
                let s = engine::status();
                let text = if on || s.starts_with(t("Errore", "Error")) || s.starts_with(t("Fermato dopo", "Stopped after")) {
                    s
                } else {
                    t("Pronto. Fai partire la musica e premi Avvia.", "Ready. Play some music and click Start.").to_string()
                };
                centered_text(ui, &text, 13.0, TEXT_2);
                let dev = engine::LIVE.audio_device.lock().unwrap().clone();
                let src = match (on, dev) {
                    (true, Some(d)) => format!("{}{d}", if tuning::snapshot().mic_mode { t("Microfono: ", "Microphone: ") } else { t("Ascolto: ", "Listening to: ") }),
                    _ => " ".into(),
                };
                centered_text(ui, &src, 12.0, TEXT_2);
                ui.add_space(12.0);
                bars(ui, frame);
            });
        });
    }

    fn devices(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            section_title(ui, t("Dispositivi", "Devices"));
            ui.label(RichText::new(t("Clicca un dispositivo per le sue opzioni.", "Click a device for its options.")).size(12.0).color(TEXT_2));
            ui.add_space(10.0);
            if self.st.devices.is_empty() && self.discovered.is_empty() {
                ui.label(RichText::new(if self.searching { t("Cerco le luci in rete…", "Searching for lights…") } else {
                    t("Nessun dispositivo. Premi \"Cerca in rete\".", "No devices. Click \"Search network\".")
                }).size(13.0).color(TEXT_2));
                ui.add_space(8.0);
            }
            let tu = tuning::snapshot();
            let devices = self.st.devices.clone();
            for (key, _) in &devices {
                let name = self.st.display_name(key);
                let mut sub = format!("{} · {}", self.st.kind(key), lights::host_of(key));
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
            ui.add_space(6.0);
            ui.columns(2, |c| {
                if wide_pill(&mut c[0], t("Cerca in rete", "Search network")).clicked() {
                    self.discover();
                }
                if wide_pill(&mut c[1], t("Aggiungi IP", "Add IP")).clicked() {
                    self.dialogs.push(Dialog::Choose {
                        text: t("Che dispositivo è?", "What kind of device?").into(),
                        options: vec![t("WLED (o ESPHome, orologio…)", "WLED (or ESPHome, clock…)").into(), "Yeelight".into(), "Govee".into(), "Philips Hue (bridge)".into()],
                        selected: 0,
                        act: Act::AddIpKind,
                    });
                }
            });
        });
    }

    fn effects_tab(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            section_title(ui, t("Preferiti", "Favourites"));
            ui.label(RichText::new(t("Salva l'effetto e i colori che ti piacciono. Clic destro per cancellare.",
                "Save the effect and colours you like. Right-click to delete.")).size(12.0).color(TEXT_2));
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for (i, f) in self.st.favourites().iter().enumerate() {
                    let name = f["name"].as_str().unwrap_or(t("Preferito", "Favourite")).to_string();
                    let r = pill(ui, &name, false);
                    if r.clicked() {
                        self.st.apply_favourite(f);
                    }
                    if r.secondary_clicked() {
                        self.dialogs.push(Dialog::Confirm { text: format!("{}{name}\"?", t("Cancellare \"", "Delete \"")), act: Act::DeleteFavourite(i) });
                    }
                }
                if pill(ui, t("+ Salva attuale", "+ Save current"), true).clicked() {
                    self.ask(t("Nome del preferito (es. Festa, Relax, Film)", "Favourite name (e.g. Party, Relax, Movie)").into(),
                        p(NAMES[tu.direct_effect]).into(), Act::SaveFavourite);
                }
            });
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Effetto", "Effect"));
            for (c, list) in CATEGORIES.iter().enumerate() {
                sub_title(ui, p(CATEGORY_NAMES[c]));
                let gap = 10.0;
                let w = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
                for row in list.chunks(3) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for &e in row {
                            if self.effect_tile(ui, e, w, &tu).clicked() {
                                self.select_effect(e);
                            }
                        }
                    });
                    ui.add_space(gap);
                }
            }
            sub_title(ui, t("Automatico", "Automatic"));
            let cycle = [t("Cambio automatico effetto: spento", "Automatic effect change: off"), t("Cambia effetto ogni 15 s", "Change effect every 15 s"),
                t("Cambia effetto ogni 30 s", "Change effect every 30 s"), t("Cambia effetto ogni minuto", "Change effect every minute")];
            if let Some(v) = combo(ui, "cycle", &cycle, &[0, 15, 30, 60], tu.auto_cycle_sec) {
                tuning::edit(|t| t.auto_cycle_sec = v);
                prefs::put("auto_cycle", v);
            }
            ui.add_space(8.0);
            let off = [t("Spegni col silenzio: mai", "Stop on silence: never"), t("Ferma dopo 5 min di silenzio", "Stop after 5 min of silence"),
                t("Ferma dopo 15 min di silenzio", "Stop after 15 min of silence"), t("Ferma dopo 30 min di silenzio", "Stop after 30 min of silence")];
            if let Some(v) = combo(ui, "off", &off, &[0, 5, 15, 30], tu.auto_off_min) {
                tuning::edit(|t| t.auto_off_min = v);
                prefs::put("auto_off", v);
            }
        });
    }

    /// An effect: name, description and a small live preview strip.
    fn effect_tile(&mut self, ui: &mut Ui, effect: usize, w: f32, tu: &Tuning) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 84.0), Sense::click());
        let resp = resp.on_hover_text(p(DESCRIPTIONS[effect])).on_hover_cursor(egui::CursorIcon::PointingHand);
        let painter = ui.painter_at(rect.expand(2.0));
        let sel = tu.direct_effect == effect;
        let r = rect.shrink(1.0);
        if sel {
            gradient_rounded(&painter, r, 11.0, &[ACCENT.gamma_multiply(0.33), ACCENT_2.gamma_multiply(0.33)]);
            painter.rect_stroke(r, 11, Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
        } else {
            painter.rect_filled(r, 11, if resp.hovered() { Color32::from_rgb(0x2A, 0x2F, 0x3E) } else { CARD_2 });
            painter.rect_stroke(r, 11, Stroke::new(1.0, Color32::from_white_alpha(34)), egui::StrokeKind::Inside);
        }
        let inner = w - 26.0;
        fit_text(&painter, pos2(r.left() + 12.0, r.top() + 10.0), p(NAMES[effect]), FontId::new(14.0, bold()), TEXT, inner);
        fit_text(&painter, pos2(r.left() + 12.0, r.top() + 31.0), p(DESCRIPTIONS[effect]), FontId::proportional(12.0), TEXT_2, inner);
        // the strip: live with the music, otherwise the colours of the effect, dimmed
        let (sx, sy, sh) = (r.left() + 12.0, r.bottom() - 21.0, 8.0);
        let lw = inner / PREVIEW_LEDS as f32;
        let pv = &self.previews[effect];
        let painter = ui.painter_at(Rect::from_min_size(pos2(sx, sy), vec2(inner, sh)));
        for i in 0..PREVIEW_LEDS {
            let c = if pv.lit {
                let g = &self.gamma;
                Color32::from_rgb(g[pv.px[i * 3] as usize], g[pv.px[i * 3 + 1] as usize], g[pv.px[i * 3 + 2] as usize])
            } else {
                let c = effects::preview_color(effect, i as f64 / (PREVIEW_LEDS - 1) as f64, tu);
                Color32::from_rgb((c[0] / 3) as u8, (c[1] / 3) as u8, (c[2] / 3) as u8)
            };
            painter.rect_filled(Rect::from_min_size(pos2(sx + i as f32 * lw, sy), vec2((lw - 1.5).max(1.0), sh)), 2, c);
        }
        resp
    }

    fn colours_tab(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            section_title(ui, t("Colori", "Colours"));
            let gap = 10.0;
            let w = ((ui.available_width() - 4.0 * gap) / 5.0).floor();
            for row in (0..GRADIENTS.len()).collect::<Vec<_>>().chunks(5) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &g in row {
                        let (rect, resp) = ui.allocate_exact_size(vec2(w, 74.0), Sense::click());
                        let painter = ui.painter_at(rect.expand(2.0));
                        let sel = tu.gradient == g;
                        if sel {
                            painter.rect_stroke(rect.shrink(1.0), 10, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
                        }
                        let colors: Vec<Color32> = GRADIENTS[g].iter().map(|&c| rgb(c)).collect();
                        gradient_rounded(&painter, Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(w - 12.0, 38.0)), 7.0, &colors);
                        let font = if sel { FontId::new(12.5, bold()) } else { FontId::proportional(12.5) };
                        painter.text(pos2(rect.center().x, rect.top() + 56.0), Align2::CENTER_CENTER, p(GRADIENT_NAMES[g]), font, if sel { TEXT } else { TEXT_2 });
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            tuning::edit(|t| t.gradient = g);
                            prefs::put("d_gradient", g as i64);
                        }
                    }
                });
                ui.add_space(gap);
            }
            if tu.direct_effect == PULSE {
                let mut hue_v = tu.hue;
                if slider(ui, t("Colore della pulsazione", "Pulse colour"), &mut hue_v, 0, 359, |v| format!("{v}°")) {
                    tuning::edit(|t| t.hue = hue_v);
                    prefs::put("d_hue", hue_v);
                }
            }
            let mut bri = crate::jmath::round(tu.brightness * 100.0) as i32;
            if slider(ui, t("Luminosità", "Brightness"), &mut bri, 1, 100, |v| format!("{v}%")) {
                tuning::edit(|t| t.brightness = bri as f64 / 100.0);
                prefs::put("app_bri", bri);
                if !tu.direct_mode {
                    self.send_wled_debounced(format!("{{\"on\":true,\"bri\":{}}}", crate::jmath::round(bri as f64 * 2.55)));
                }
            }
            let mut bc = tu.beat_colors;
            if toggle_row(ui, t("Colori a tempo (cambiano a ogni battito)", "Colours on the beat (change every beat)"), &mut bc) {
                tuning::edit(|t| t.beat_colors = bc);
                prefs::put("beat_colors", bc);
            }
        });
    }

    fn settings_tab(&mut self, ui: &mut Ui) {
        let tu = tuning::snapshot();
        card(ui, |ui| {
            section_title(ui, "Windows");
            let mut auto = self.autostart_on;
            if toggle_row(ui, t("Avvia LedSync insieme a Windows (vicino all'orologio)", "Start LedSync with Windows (next to the clock)"), &mut auto) {
                if crate::autostart::set(auto) {
                    self.autostart_on = auto;
                } else {
                    self.info(t("Non sono riuscito a cambiare l'avvio automatico.", "Could not change the automatic start."));
                }
            }
            let mut ass = prefs::get_bool("auto_start_sync", false);
            if toggle_row(ui, t("Fai partire le luci appena LedSync si apre", "Start the lights as soon as LedSync opens"), &mut ass) {
                prefs::put("auto_start_sync", ass);
            }
            let mut mic = tu.mic_mode;
            if toggle_row(ui, t("Ascolta col microfono invece dell'audio del PC", "Listen with the microphone instead of the PC's audio"), &mut mic) {
                tuning::edit(|t| t.mic_mode = mic);
                prefs::put("mic_mode", mic);
                self.restart_if_running();
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Forma dell'effetto", "Effect shape"));
            let mut v = tu.mirror;
            if toggle_row(ui, t("Specchia dal centro", "Mirror from the centre"), &mut v) {
                tuning::edit(|t| t.mirror = v);
                prefs::put("d_mirror", v);
            }
            let mut v = tu.additive;
            if toggle_row(ui, t("Energy: mescola i colori", "Energy: blend colours"), &mut v) {
                tuning::edit(|t| t.additive = v);
                prefs::put("d_additive", v);
            }
            let mut v = tu.blur;
            if slider(ui, t("Sfocatura", "Blur"), &mut v, 0, 10, |v| v.to_string()) {
                tuning::edit(|t| t.blur = v);
                prefs::put("d_blur", v);
            }
            let mut v = tu.roll;
            if slider(ui, t("Rotazione colori", "Colour roll"), &mut v, 0, 10, |v| if v == 0 { t("ferma", "off").into() } else { v.to_string() }) {
                tuning::edit(|t| t.roll = v);
                prefs::put("d_roll", v);
            }
            let mut v = tu.scroll_speed;
            if slider(ui, t("Velocità di scorrimento", "Scroll speed"), &mut v, 1, 10, |v| v.to_string()) {
                tuning::edit(|t| t.scroll_speed = v);
                prefs::put("d_speed", v);
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, "Audio");
            let mut v = 50 - tu.range_db as i32;
            if slider(ui, t("Reattività", "Responsiveness"), &mut v, 0, 40, |v| format!("{}%", crate::jmath::round(v as f64 * 2.5))) {
                tuning::edit(|t| t.range_db = (50 - v) as f64);
                prefs::put("t_range", 50 - v);
            }
            for (label, key, cur) in [(t("Bassi", "Bass"), "t_bass", tu.bass_db), (t("Medi", "Mids"), "t_mid", tu.mid_db), (t("Alti", "Highs"), "t_treble", tu.treble_db)] {
                let mut v = cur as i32 + 12;
                if slider(ui, label, &mut v, 0, 24, |v| { let db = v - 12; format!("{}{db} dB", if db > 0 { "+" } else { "" }) }) {
                    let db = (v - 12) as f64;
                    tuning::edit(|t| match key { "t_bass" => t.bass_db = db, "t_mid" => t.mid_db = db, _ => t.treble_db = db });
                    prefs::put(key, v - 12);
                }
            }
            let mut v = tu.gate as i32;
            if slider(ui, t("Soglia rumore", "Noise gate"), &mut v, 0, 150, |v| format!("{}%", crate::jmath::round(v as f64 / 2.55))) {
                tuning::edit(|t| t.gate = v as f64);
                prefs::put("t_gate", v);
            }
            let mut v = crate::jmath::round(tu.decay * 100.0) as i32;
            if slider(ui, t("Scia", "Trail"), &mut v, 50, 95, |v| if v <= 60 { t("corta", "short").into() } else if v >= 88 { t("lunga", "long").into() } else { t("media", "medium").into() }) {
                tuning::edit(|t| t.decay = v as f64 / 100.0);
                prefs::put("t_decay", v);
            }
            let mut v = 200 - crate::jmath::round(tu.beat_ratio * 100.0) as i32;
            if slider(ui, t("Sensibilità battito", "Beat sensitivity"), &mut v, 0, 90, |v| format!("{}%", crate::jmath::round(v as f64 / 0.9))) {
                tuning::edit(|t| t.beat_ratio = (200 - v) as f64 / 100.0);
                prefs::put("t_beat", 200 - v);
            }
            let mut v = tu.delay_ms / 10;
            if slider(ui, t("Ritardo luci (casse Bluetooth)", "Light delay (Bluetooth speakers)"), &mut v, 0, 50, |v| format!("{} ms", v * 10)) {
                tuning::edit(|t| t.delay_ms = v * 10);
                prefs::put("t_delay", v * 10);
            }
            ui.add_space(8.0);
            if pill(ui, t("Ripristina valori audio", "Reset audio settings"), false).clicked() {
                self.st.reset_audio_tuning();
            }
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, t("Effetti di WLED", "WLED effects"));
            ui.label(RichText::new(t("In alternativa agli effetti dell'app, il PC può mandare solo l'audio e lasciare l'effetto a WLED (Sound Reactive, Sync \"Receive\" porta 11988).",
                "Instead of the app's effects, the PC can send just the audio and let WLED run the effect (Sound Reactive, Sync \"Receive\" port 11988).")).size(12.5).color(TEXT_2));
            let mut use_wled = !tu.direct_mode;
            if toggle_row(ui, t("Usa gli effetti di WLED", "Use WLED's effects"), &mut use_wled) {
                tuning::edit(|t| t.direct_mode = !use_wled);
                prefs::put("mode_direct", !use_wled);
            }
            if use_wled {
                if pill(ui, t("Carica effetti audio di WLED", "Load WLED audio effects"), false).clicked() {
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
                if slider(ui, t("Velocità effetto", "Effect speed"), &mut sx, 0, 255, |v| v.to_string()) {
                    prefs::put("wled_sx", sx);
                    self.send_wled_debounced(format!("{{\"seg\":{{\"sx\":{sx}}}}}"));
                }
                let mut ix = prefs::get_int("wled_ix", 180) as i32;
                if slider(ui, t("Intensità effetto", "Effect intensity"), &mut ix, 0, 255, |v| v.to_string()) {
                    prefs::put("wled_ix", ix);
                    self.send_wled_debounced(format!("{{\"seg\":{{\"ix\":{ix}}}}}"));
                }
            }
        });
    }

    /// Feeds the newest audio frame to the effect previews.
    fn step_previews(&mut self, frame: Option<&Arc<Frame>>) {
        let n = engine::LIVE.frame_no.load(std::sync::atomic::Ordering::SeqCst);
        match frame {
            Some(f) if n != self.last_frame_no => {
                self.last_frame_no = n;
                let tu = tuning::snapshot();
                for (e, pv) in self.previews.iter_mut().enumerate() {
                    pv.fx.update(f, &tu);
                    pv.fx.render(e, PREVIEW_LEDS, tu.hue as f64, &tu, &mut pv.px);
                    pv.lit = true;
                }
            }
            None => {
                for pv in self.previews.iter_mut() {
                    pv.lit = false;
                }
            }
            _ => {}
        }
    }

    /// The whole window, every frame.
    pub fn draw(&mut self, ui: &mut Ui) {
        self.handle_messages();
        self.flush_debounced();
        let frame = engine::LIVE.frame.lock().unwrap().clone();
        self.step_previews(frame.as_ref());
        if engine::running() || self.searching {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
        let ctx = ui.ctx().clone();
        egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 18, right: 18, top: 16, bottom: 16 }).show(ui, |ui| {
            self.header(ui);
            ui.add_space(14.0);
            let h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(380.0, h), Layout::top_down(Align::Min), |ui| {
                    egui::ScrollArea::vertical().id_salt("left").auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_width(380.0 - 12.0);
                        self.hero(ui, frame.as_deref());
                        ui.add_space(14.0);
                        self.devices(ui);
                    });
                });
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        for (tab, label) in [(Tab::Effects, t("Effetti", "Effects")), (Tab::Colours, t("Colori", "Colours")), (Tab::Settings, t("Regolazioni", "Settings"))] {
                            if tab_button(ui, label, self.tab == tab).clicked() {
                                self.tab = tab;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical().id_salt(match self.tab { Tab::Effects => "fx", Tab::Colours => "col", Tab::Settings => "set" })
                        .auto_shrink([false, false]).show(ui, |ui| {
                            ui.set_width(ui.available_width() - 12.0);
                            match self.tab {
                                Tab::Effects => self.effects_tab(ui),
                                Tab::Colours => self.colours_tab(ui),
                                Tab::Settings => self.settings_tab(ui),
                            }
                            ui.add_space(8.0);
                        });
                });
            });
        });
        self.show_dialogs(&ctx);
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

fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(CARD).corner_radius(14).inner_margin(18).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

fn section_title(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(17.0).family(bold()).color(TEXT));
    ui.add_space(4.0);
}

fn sub_title(ui: &mut Ui, s: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(s).size(13.0).family(bold()).color(TEXT_2));
    ui.add_space(6.0);
}

fn pill(ui: &mut Ui, text: &str, primary: bool) -> egui::Response {
    let b = egui::Button::new(RichText::new(text).size(13.5).family(bold()).color(Color32::WHITE))
        .fill(if primary { ACCENT } else { CARD_2 })
        .stroke(if primary { Stroke::NONE } else { Stroke::new(1.0, Color32::from_white_alpha(40)) })
        .corner_radius(CornerRadius::same(18))
        .min_size(vec2(0.0, 34.0));
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn wide_pill(ui: &mut Ui, text: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 18, if resp.hovered() { Color32::from_rgb(0x2C, 0x31, 0x42) } else { CARD_2 });
    painter.rect_stroke(rect, 18, Stroke::new(1.0, Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, FontId::new(13.5, bold()), Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn tab_button(ui: &mut Ui, text: &str, selected: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::new(14.0, bold()), TEXT);
    let size = vec2(galley.size().x + 36.0, 42.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    if selected || resp.hovered() {
        painter.rect_filled(rect, 10, if selected { CARD } else { Color32::from_rgb(0x15, 0x18, 0x20) });
    }
    if selected {
        painter.rect_filled(Rect::from_min_max(pos2(rect.left() + 12.0, rect.bottom() - 3.0), pos2(rect.right() - 12.0, rect.bottom())), 2, ACCENT);
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, if selected { TEXT } else { TEXT_2 });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn menu_item(ui: &mut Ui, text: &str) -> bool {
    let w = ui.available_width();
    let b = egui::Button::new(RichText::new(text).size(14.0).color(TEXT)).fill(Color32::TRANSPARENT).min_size(vec2(w, 32.0)).frame_when_inactive(false);
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// A text centred line by line, wrapped to the available width.
fn centered_text(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    let w = ui.available_width();
    let mut job = egui::text::LayoutJob::simple(text.to_string(), FontId::proportional(size), color, w);
    job.halign = Align::Center;
    let galley = ui.painter().layout_job(job);
    let (rect, _) = ui.allocate_exact_size(vec2(w, galley.size().y), Sense::hover());
    ui.painter_at(rect.expand(1.0)).galley(pos2(rect.center().x, rect.top()), galley, color);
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

/// Fills a rounded rectangle with a left-to-right gradient through `stops`.
fn gradient_rounded(painter: &egui::Painter, r: Rect, radius: f32, stops: &[Color32]) {
    let n = 48;
    let rad = radius.min(r.height() / 2.0).min(r.width() / 2.0);
    let mut mesh = Mesh::default();
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let x = r.left() + u * r.width();
        // how far the rounded corners cut in at this x
        let dx = if x < r.left() + rad { r.left() + rad - x } else if x > r.right() - rad { x - (r.right() - rad) } else { 0.0 };
        let dy = rad - (rad * rad - dx * dx).max(0.0).sqrt();
        let c = lerp_stops(stops, u);
        mesh.colored_vertex(pos2(x, r.top() + dy), c);
        mesh.colored_vertex(pos2(x, r.bottom() - dy), c);
        if i > 0 {
            let b = (i * 2) as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b, b + 1);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn lerp_stops(stops: &[Color32], u: f32) -> Color32 {
    if stops.len() == 1 {
        return stops[0];
    }
    let f = u.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (f as usize).min(stops.len() - 2);
    let t = f - i as f32;
    let (a, b) = (stops[i], stops[i + 1]);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// The round Start / Stop button.
fn power_button(ui: &mut Ui, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(136.0, 136.0), Sense::click());
    let resp = resp.on_hover_text(t("Avvia / ferma", "Start / stop")).on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter_at(rect);
    let c = rect.center();
    let d = 132.0;
    if on {
        gradient_rounded(&painter, Rect::from_center_size(c, vec2(d, d)), d / 2.0, &[ACCENT, ACCENT_2]);
    } else {
        painter.circle_filled(c, d / 2.0, if resp.hovered() { Color32::from_rgb(0x2A, 0x2F, 0x3E) } else { CARD_2 });
        painter.circle_stroke(c, d / 2.0 - 1.5, Stroke::new(2.5, ACCENT));
    }
    let (cx, cy) = (c.x, c.y - 12.0);
    if on {
        painter.rect_filled(Rect::from_center_size(pos2(cx, cy), vec2(22.0, 22.0)), 3, Color32::WHITE);
    } else {
        painter.add(egui::Shape::convex_polygon(vec![pos2(cx - 9.0, cy - 13.0), pos2(cx + 14.0, cy), pos2(cx - 9.0, cy + 13.0)], Color32::WHITE, Stroke::NONE));
    }
    painter.text(pos2(cx, cy + 30.0), Align2::CENTER_CENTER, if on { t("Ferma", "Stop") } else { t("Avvia", "Start") }, FontId::new(16.0, bold()), Color32::WHITE);
    resp
}

/// 16-band visualiser of what the app hears, in the colours of the effect.
fn bars(ui: &mut Ui, frame: Option<&Frame>) {
    let w = ui.available_width();
    let h = 80.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    // its own clip rect: a separate mesh, so the rest of the column is not redrawn with every beat
    let painter = ui.painter_at(rect);
    let gap = w * 0.012;
    let bw = (w - gap * 15.0) / 16.0;
    let tu = tuning::snapshot();
    for i in 0..16 {
        let x = rect.left() + i as f32 * (bw + gap);
        painter.rect_filled(Rect::from_min_size(pos2(x, rect.top()), vec2(bw, h)), bw / 2.0, Color32::from_white_alpha(26));
        let v = frame.map(|f| f.bands[i]).unwrap_or(0);
        let bh = bw.max(h * v as f32 / 255.0);
        let c = effects::preview_color(tu.direct_effect, i as f64 / 15.0, &tu);
        let col = if v == 0 { Color32::from_rgba_unmultiplied(c[0] as u8, c[1] as u8, c[2] as u8, 0x33) } else { Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8) };
        painter.rect_filled(Rect::from_min_size(pos2(x, rect.bottom() - bh), vec2(bw, bh)), bw / 2.0, col);
    }
}

/// An on/off switch; returns true when flipped.
fn switch(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(46.0, 26.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let painter = ui.painter();
    let bg = lerp_stops(&[Color32::from_rgb(0x3A, 0x3F, 0x50), ACCENT], t);
    painter.rect_filled(rect, 13, bg);
    let x = rect.left() + 13.0 + t * (rect.width() - 26.0);
    painter.circle_filled(pos2(x, rect.center().y), 10.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn toggle_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        let w = ui.available_width() - 56.0;
        ui.allocate_ui_with_layout(vec2(w, 30.0), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_width(w);
            ui.add(egui::Label::new(RichText::new(label).size(14.0).color(TEXT)).wrap());
        });
        changed = switch(ui, value).changed();
    });
    changed
}

fn slider(ui: &mut Ui, label: &str, value: &mut i32, min: i32, max: i32, fmt: impl Fn(i32) -> String) -> bool {
    let mut changed = false;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(14.0).color(TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(fmt(*value)).size(13.0).family(bold()).color(ACCENT_2));
        });
    });
    ui.spacing_mut().slider_width = ui.available_width() - 8.0;
    let r = ui.add(egui::Slider::new(value, min..=max).show_value(false).trailing_fill(true));
    changed |= r.changed();
    ui.add_space(4.0);
    changed
}

fn combo(ui: &mut Ui, id: &str, labels: &[&str], values: &[i32], current: i32) -> Option<i32> {
    let mut out = None;
    let sel = values.iter().position(|&v| v == current).unwrap_or(0);
    egui::ComboBox::from_id_salt(id).width(420.0).selected_text(labels[sel]).show_ui(ui, |ui| {
        for (i, l) in labels.iter().enumerate() {
            if ui.selectable_label(i == sel, *l).clicked() {
                out = Some(values[i]);
            }
        }
    });
    out
}

/// One device in the list: a dot, name and details, and an on/off switch for added ones.
/// Returns (row clicked, switch flipped to).
fn device_row(ui: &mut Ui, added: bool, title: &str, subtitle: &str, on: bool) -> (bool, Option<bool>) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 58.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter();
    if added {
        painter.rect_filled(rect, 10, if resp.hovered() { Color32::from_rgb(0x2A, 0x2F, 0x3E) } else { CARD_2 });
    } else {
        // dashed outline for lights found but not added yet
        let s = Stroke::new(1.0, Color32::from_white_alpha(if resp.hovered() { 120 } else { 68 }));
        let r = rect.shrink(0.5);
        for (a, b) in [(r.left_top(), r.right_top()), (r.right_top(), r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), r.left_top())] {
            painter.add(egui::Shape::dashed_line(&[a, b], s, 6.0, 4.0));
        }
    }
    let dot = if added { if on { "●" } else { "○" } } else { "+" };
    painter.text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, dot, FontId::new(16.0, bold()), if added { GREEN } else { ACCENT });
    let text_w = w - 44.0 - if added { 60.0 } else { 8.0 };
    fit_text(painter, pos2(rect.left() + 38.0, rect.top() + 9.0), title, FontId::new(14.0, bold()), TEXT, text_w);
    fit_text(painter, pos2(rect.left() + 38.0, rect.top() + 31.0), subtitle, FontId::proportional(12.0), TEXT_2, text_w);
    let mut flipped = None;
    if added {
        let sw = Rect::from_center_size(pos2(rect.right() - 35.0, rect.center().y), vec2(46.0, 26.0));
        let mut v = on;
        let r = ui.place(sw, |ui: &mut Ui| switch(ui, &mut v));
        if r.changed() {
            flipped = Some(v);
        }
    }
    (resp.clicked() && flipped.is_none(), flipped)
}
