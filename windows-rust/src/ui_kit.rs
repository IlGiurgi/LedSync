// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Animated controls for the window (the twins of the phone's Ui.java): springs, switches, sliders,
//! segmented choices, chips, colour orbs, the play button, LED strips and line icons.

use egui::{pos2, vec2, Align2, Color32, FontId, Id, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, Ui};
use std::f32::consts::{PI, TAU};

pub const BG: Color32 = Color32::from_rgb(0x0E, 0x10, 0x16);
pub const CARD: Color32 = Color32::from_rgb(0x15, 0x18, 0x21);
pub const CARD_2: Color32 = Color32::from_rgb(0x1F, 0x23, 0x2F);
pub const HOVER: Color32 = Color32::from_rgb(0x29, 0x2E, 0x3D);
pub const TEXT: Color32 = Color32::from_rgb(0xED, 0xEE, 0xF3);
pub const TEXT_2: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xB4);
pub const TEXT_3: Color32 = Color32::from_rgb(0x6B, 0x71, 0x89);
pub const ACCENT: Color32 = Color32::from_rgb(0x8B, 0x5C, 0xF6);
pub const ACCENT_2: Color32 = Color32::from_rgb(0xEC, 0x48, 0x99);
pub const GREEN: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
pub const AMBER: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);

// ================================================================ motion

/// A bouncy spring (a little overshoot): switches, highlights, the play button.
pub const SPRING: (f32, f32) = (300.0, 19.0);
/// A soft spring with no bounce: fades, page changes, bubbles.
pub const SOFT: (f32, f32) = (190.0, 27.0);

/// Moves a value towards `target` like a spring, frame by frame; keeps the window redrawing while it moves.
pub fn spring(ui: &Ui, id: Id, target: f32, (k, d): (f32, f32)) -> f32 {
    let ctx = ui.ctx();
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let (mut x, mut v) = ctx.data(|m| m.get_temp::<(f32, f32)>(id)).unwrap_or((target, 0.0));
    let steps = 4;
    let h = dt / steps as f32;
    for _ in 0..steps {
        let a = -k * (x - target) - d * v;
        v += a * h;
        x += v * h;
    }
    if (x - target).abs() < 0.0015 && v.abs() < 0.02 {
        x = target;
        v = 0.0;
    } else {
        ctx.request_repaint_after(frame_gap());
    }
    ctx.data_mut(|m| m.insert_temp(id, (x, v)));
    x
}

/// Time to the next frame while something moves: about 60 frames a second, 30 while the lights are on
/// (the window is drawn by the CPU, and then it is redrawing for the music anyway).
pub fn frame_gap() -> std::time::Duration {
    std::time::Duration::from_millis(if crate::engine::running() { 33 } else { 16 })
}

/// Sets a spring's value at once (for example a pulse that then settles back).
pub fn kick(ui: &Ui, id: Id, value: f32) {
    ui.ctx().data_mut(|m| m.insert_temp(id, (value, 0.0f32)));
    ui.ctx().request_repaint_after(frame_gap());
}

/// How much a control is pressed in (1 = normal size, a bit smaller while the mouse button is down).
pub fn press(ui: &Ui, r: &Response) -> f32 {
    let down = r.is_pointer_button_down_on();
    spring(ui, r.id.with("press"), if down { 0.95 } else { 1.0 }, SPRING)
}

/// Hover glow 0..1.
pub fn hover(ui: &Ui, r: &Response) -> f32 {
    spring(ui, r.id.with("hover"), if r.hovered() { 1.0 } else { 0.0 }, SOFT)
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

pub fn scale_rect(r: Rect, s: f32) -> Rect {
    Rect::from_center_size(r.center(), r.size() * s)
}

pub fn lerp_stops(stops: &[Color32], u: f32) -> Color32 {
    if stops.len() == 1 {
        return stops[0];
    }
    let f = u.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (f as usize).min(stops.len() - 2);
    lerp(stops[i], stops[i + 1], f - i as f32)
}

/// Fills a rounded rectangle with a left-to-right gradient through `stops`.
pub fn gradient_rounded(painter: &egui::Painter, r: Rect, radius: f32, stops: &[Color32]) {
    let rad = radius.min(r.height() / 2.0).min(r.width() / 2.0);
    // columns: dense in the rounded ends (so small pills stay round), even in the middle
    let mut xs: Vec<f32> = Vec::with_capacity(64);
    let ends = if rad > 0.5 { 10 } else { 0 };
    for k in 0..ends {
        let a = std::f32::consts::FRAC_PI_2 * k as f32 / ends as f32;
        xs.push(r.left() + rad * (1.0 - a.cos()));
    }
    let mid = 30;
    for k in 0..=mid {
        xs.push(r.left() + rad + (r.width() - 2.0 * rad) * k as f32 / mid as f32);
    }
    for k in (0..ends).rev() {
        let a = std::f32::consts::FRAC_PI_2 * k as f32 / ends as f32;
        xs.push(r.right() - rad * (1.0 - a.cos()));
    }
    let mut mesh = Mesh::default();
    for (i, &x) in xs.iter().enumerate() {
        let u = (x - r.left()) / r.width().max(0.001);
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
    painter.add(Shape::mesh(mesh));
}

/// A disc filled with colours going round it (like a colour wheel), turned by `rot` radians.
pub fn sweep_disc(painter: &egui::Painter, c: Pos2, radius: f32, stops: &[Color32], rot: f32, fade: f32) {
    let n = 48;
    let mut mesh = Mesh::default();
    let centre = lerp(lerp_stops(stops, 0.5), Color32::WHITE, 0.25);
    mesh.colored_vertex(c, alpha(centre, fade));
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let a = rot + u * TAU;
        // there and back through the stops, so the colours join without a seam
        let col = lerp_stops(stops, 1.0 - (1.0 - 2.0 * u).abs());
        mesh.colored_vertex(c + vec2(a.cos(), a.sin()) * radius, alpha(col, fade));
        if i > 0 {
            mesh.add_triangle(0, i as u32, i as u32 + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// A soft round glow: full colour in the middle, fading to nothing at the edge.
pub fn radial_glow(painter: &egui::Painter, c: Pos2, radius: f32, col: Color32) {
    let n = 48;
    let rings = [(0.0f32, 1.0f32), (0.35, 0.75), (0.65, 0.35), (1.0, 0.0)];
    let mut mesh = Mesh::default();
    for (ri, &(f, a)) in rings.iter().enumerate() {
        for i in 0..n {
            let ang = i as f32 * TAU / n as f32;
            mesh.colored_vertex(c + vec2(ang.cos(), ang.sin()) * radius * f, alpha(col, a));
            if ri > 0 {
                let (cur, prev) = ((ri * n) as u32, ((ri - 1) * n) as u32);
                let (i0, i1) = (i as u32, ((i + 1) % n) as u32);
                mesh.add_triangle(prev + i0, prev + i1, cur + i0);
                mesh.add_triangle(prev + i1, cur + i1, cur + i0);
            }
        }
    }
    painter.add(Shape::mesh(mesh));
}

// ================================================================ icons

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Home,
    Spark,
    Palette,
    Bulb,
    Wave,
    Clock,
    Bolt,
    Tune,
    Help,
    Globe,
    Mic,
    Speaker,
    Loop,
    Plus,
    Chain,
    Search,
    Sun,
}

/// A simple line icon, `s` pixels wide, centred on `c`.
pub fn icon(painter: &egui::Painter, ic: Icon, c: Pos2, s: f32, col: Color32) {
    let w = (s * 0.09).max(1.4);
    let st = Stroke::new(w, col);
    let p = |x: f32, y: f32| c + vec2(x * s / 2.0, y * s / 2.0);
    let line = |a: Pos2, b: Pos2| {
        painter.line_segment([a, b], st);
    };
    let poly = |pts: Vec<Pos2>, closed: bool| {
        if closed {
            painter.add(Shape::closed_line(pts, st));
        } else {
            painter.add(Shape::line(pts, st));
        }
    };
    let arc = |cx: Pos2, r: f32, a0: f32, a1: f32| {
        let n = 20;
        let pts: Vec<Pos2> = (0..=n).map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            cx + vec2(a.cos(), a.sin()) * r
        }).collect();
        painter.add(Shape::line(pts, st));
    };
    match ic {
        Icon::Home => {
            poly(vec![p(-0.8, -0.05), p(0.0, -0.8), p(0.8, -0.05)], false);
            poly(vec![p(-0.6, -0.2), p(-0.6, 0.8), p(0.6, 0.8), p(0.6, -0.2)], false);
            poly(vec![p(-0.18, 0.8), p(-0.18, 0.3), p(0.18, 0.3), p(0.18, 0.8)], false);
        }
        Icon::Spark => {
            let pts = vec![p(0.0, -0.9), p(0.22, -0.22), p(0.9, 0.0), p(0.22, 0.22), p(0.0, 0.9), p(-0.22, 0.22), p(-0.9, 0.0), p(-0.22, -0.22)];
            poly(pts, true);
        }
        Icon::Palette => {
            arc(c, s * 0.42, 0.0, TAU);
            for (x, y) in [(-0.35, -0.2), (0.0, -0.45), (0.35, -0.2)] {
                painter.circle_filled(p(x, y), s * 0.07, col);
            }
            painter.circle_filled(p(0.3, 0.3), s * 0.1, col);
        }
        Icon::Bulb => {
            arc(p(0.0, -0.2), s * 0.32, PI * 0.8, PI * 2.2);
            line(p(-0.3, 0.2), p(-0.3, 0.45));
            line(p(0.3, 0.2), p(0.3, 0.45));
            line(p(-0.3, 0.45), p(0.3, 0.45));
            line(p(-0.2, 0.7), p(0.2, 0.7));
        }
        Icon::Wave => {
            let pts: Vec<Pos2> = (0..=24).map(|i| {
                let u = i as f32 / 24.0;
                p(-0.9 + 1.8 * u, -(u * TAU * 1.5).sin() * 0.45 * (1.0 - (2.0 * u - 1.0).abs()).sqrt())
            }).collect();
            poly(pts, false);
        }
        Icon::Clock => {
            arc(c, s * 0.42, 0.0, TAU);
            line(c, p(0.0, -0.5));
            line(c, p(0.35, 0.15));
        }
        Icon::Bolt => poly(vec![p(0.15, -0.9), p(-0.45, 0.1), p(0.0, 0.1), p(-0.15, 0.9), p(0.45, -0.1), p(0.0, -0.1)], true),
        Icon::Tune => {
            for (y, k) in [(-0.5, -0.3), (0.0, 0.35), (0.5, -0.1)] {
                line(p(-0.8, y), p(0.8, y));
                painter.circle_filled(p(k, y), s * 0.11, col);
            }
        }
        Icon::Help => {
            arc(c, s * 0.42, 0.0, TAU);
            arc(p(0.0, -0.18), s * 0.14, PI, PI * 2.4);
            line(p(0.05, 0.0), p(0.0, 0.18));
            painter.circle_filled(p(0.0, 0.42), s * 0.05, col);
        }
        Icon::Globe => {
            arc(c, s * 0.42, 0.0, TAU);
            line(p(-0.84, 0.0), p(0.84, 0.0));
            let pts: Vec<Pos2> = (0..=16).map(|i| {
                let a = -PI / 2.0 + PI * i as f32 / 16.0;
                c + vec2(a.cos() * s * 0.18, a.sin() * s * 0.42)
            }).collect();
            poly(pts.clone(), false);
            poly(pts.iter().map(|q| pos2(2.0 * c.x - q.x, q.y)).collect(), false);
        }
        Icon::Mic => {
            painter.rect_stroke(Rect::from_center_size(p(0.0, -0.25), vec2(s * 0.32, s * 0.6)), s * 0.16, st, egui::StrokeKind::Middle);
            arc(p(0.0, -0.1), s * 0.3, 0.0, PI);
            line(p(0.0, 0.5), p(0.0, 0.8));
        }
        Icon::Speaker => {
            poly(vec![p(-0.8, -0.25), p(-0.4, -0.25), p(0.05, -0.65), p(0.05, 0.65), p(-0.4, 0.25), p(-0.8, 0.25)], true);
            arc(p(0.05, 0.0), s * 0.25, -0.8, 0.8);
            arc(p(0.05, 0.0), s * 0.42, -0.8, 0.8);
        }
        Icon::Loop => {
            arc(c, s * 0.38, 0.4, TAU - 0.2);
            let a = p(0.76 * 0.92, 0.3);
            line(a, a + vec2(-s * 0.2, -s * 0.02));
            line(a, a + vec2(s * 0.02, -s * 0.2));
        }
        Icon::Plus => {
            line(p(-0.6, 0.0), p(0.6, 0.0));
            line(p(0.0, -0.6), p(0.0, 0.6));
        }
        Icon::Chain => {
            painter.rect_stroke(Rect::from_center_size(p(-0.3, 0.0), vec2(s * 0.55, s * 0.32)), s * 0.16, st, egui::StrokeKind::Middle);
            painter.rect_stroke(Rect::from_center_size(p(0.3, 0.0), vec2(s * 0.55, s * 0.32)), s * 0.16, st, egui::StrokeKind::Middle);
        }
        Icon::Search => {
            arc(p(-0.15, -0.15), s * 0.3, 0.0, TAU);
            line(p(0.28, 0.28), p(0.75, 0.75));
        }
        Icon::Sun => {
            painter.circle_stroke(c, s * 0.2, st);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                line(c + d * s * 0.32, c + d * s * 0.45);
            }
        }
    }
}

// ================================================================ controls

/// An on/off switch with a springy knob that stretches as it travels. Returns a response marked changed when flipped.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(48.0, 28.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = spring(ui, resp.id, if *on { 1.0 } else { 0.0 }, SPRING);
    let h = hover(ui, &resp);
    let painter = ui.painter();
    let track = lerp(lerp(Color32::from_rgb(0x34, 0x39, 0x4A), Color32::from_rgb(0x40, 0x46, 0x5A), h), ACCENT, t);
    if t > 0.01 {
        painter.rect_filled(rect.expand(3.0 * t.min(1.0)), 17, alpha(ACCENT, 0.18 * t.min(1.0)));
    }
    painter.rect_filled(rect, 14, track);
    // the knob is longer while it is moving
    let speed = ui.ctx().data(|m| m.get_temp::<(f32, f32)>(resp.id)).map(|(_, v)| v.abs()).unwrap_or(0.0);
    let stretch = (speed * 0.9).min(9.0) + if resp.is_pointer_button_down_on() { 4.0 } else { 0.0 };
    let x = rect.left() + 14.0 + t * (rect.width() - 28.0);
    let knob = Rect::from_center_size(pos2(x, rect.center().y), vec2(22.0 + stretch, 22.0));
    painter.rect_filled(knob.translate(vec2(0.0, 1.0)), 11, Color32::from_black_alpha(60));
    painter.rect_filled(knob, 11, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A slider: gradient fill, a knob that grows under the mouse, and a value bubble while dragging.
pub fn slider(ui: &mut Ui, value: &mut i32, min: i32, max: i32, fmt: &dyn Fn(i32) -> String) -> Response {
    let w = ui.available_width();
    let (rect, mut resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click_and_drag());
    let pad = 12.0;
    let (x0, x1) = (rect.left() + pad, rect.right() - pad);
    if let Some(pos) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() || resp.drag_started() {
            let f = ((pos.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            let v = min + ((max - min) as f32 * f).round() as i32;
            if v != *value {
                *value = v;
                resp.mark_changed();
            }
        }
    }
    let f = (*value - min) as f32 / (max - min).max(1) as f32;
    let dragging = resp.dragged() || resp.is_pointer_button_down_on();
    let shown = spring(ui, resp.id.with("v"), f, if dragging { (900.0, 60.0) } else { SPRING });
    let grow = spring(ui, resp.id.with("g"), if dragging { 1.0 } else if resp.hovered() { 0.5 } else { 0.0 }, SPRING);
    let bubble = spring(ui, resp.id.with("b"), if dragging { 1.0 } else { 0.0 }, SOFT);
    let cy = rect.center().y + 4.0;
    let painter = ui.painter();
    let track = Rect::from_min_max(pos2(x0, cy - 3.0), pos2(x1, cy + 3.0));
    painter.rect_filled(track, 3, Color32::from_rgb(0x2B, 0x30, 0x3F));
    let kx = x0 + (x1 - x0) * shown.clamp(0.0, 1.0);
    if kx > x0 + 1.0 {
        gradient_rounded(painter, Rect::from_min_max(track.min, pos2(kx, track.max.y)), 3.0, &[ACCENT, ACCENT_2]);
    }
    let r = 8.0 + 3.0 * grow;
    painter.circle_filled(pos2(kx, cy), r + 5.0 * grow, alpha(ACCENT_2, 0.18 * grow));
    painter.circle_filled(pos2(kx, cy + 1.0), r, Color32::from_black_alpha(70));
    painter.circle_filled(pos2(kx, cy), r, Color32::WHITE);
    if bubble > 0.02 {
        let text = fmt(*value);
        let g = painter.layout_no_wrap(text, FontId::new(12.0, crate::ui::bold()), Color32::from_rgb(0x11, 0x13, 0x18));
        let bw = g.size().x + 16.0;
        let br = Rect::from_center_size(pos2(kx, cy - 26.0 - 6.0 * bubble), vec2(bw, 22.0) * (0.6 + 0.4 * bubble));
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, resp.id.with("bubble")));
        painter.rect_filled(br, 11, alpha(Color32::WHITE, bubble));
        if bubble > 0.5 {
            painter.galley(br.center() - g.size() / 2.0, g, Color32::BLACK);
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A row of equal choices with a highlight that slides (and squashes a little) to the chosen one.
pub fn segmented(ui: &mut Ui, id: &str, labels: &[&str], selected: &mut usize) -> bool {
    let w = ui.available_width();
    let h = 38.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let id = ui.scope_id().with(id);
    let n = labels.len().max(1);
    let seg = w / n as f32;
    let mut changed = false;
    for i in 0..n {
        let r = Rect::from_min_size(pos2(rect.left() + seg * i as f32, rect.top()), vec2(seg, h));
        let resp = ui.interact(r, id.with(i), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() && *selected != i {
            *selected = i;
            changed = true;
        }
    }
    let pos = spring(ui, id.with("pos"), *selected as f32, SPRING);
    let squash = ((pos - *selected as f32).abs()).min(1.0);
    let painter = ui.painter();
    painter.rect_filled(rect, 19, CARD_2);
    let hr = Rect::from_min_size(pos2(rect.left() + seg * pos + 3.0, rect.top() + 3.0), vec2(seg - 6.0, h - 6.0));
    let hr = Rect::from_center_size(hr.center(), vec2(hr.width() * (1.0 + 0.1 * squash), hr.height() * (1.0 - 0.12 * squash)));
    gradient_rounded(painter, hr, 16.0, &[ACCENT, ACCENT_2]);
    for (i, l) in labels.iter().enumerate() {
        let c = pos2(rect.left() + seg * (i as f32 + 0.5), rect.center().y);
        let near = 1.0 - (pos - i as f32).abs().min(1.0);
        painter.text(c, Align2::CENTER_CENTER, *l, FontId::new(13.0, crate::ui::bold()), lerp(TEXT_2, Color32::WHITE, near));
    }
    changed
}

/// A rounded chip: tinted when on, lifts on hover, squeezes when pressed. `pulse` (0..1) makes it glow (beats).
pub fn chip(ui: &mut Ui, text: &str, ic: Option<Icon>, on: bool, pulse: f32) -> Response {
    let font = FontId::new(13.5, crate::ui::bold());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, TEXT);
    let iw = if ic.is_some() { 22.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 32.0 + iw, 38.0), Sense::click());
    let t = spring(ui, resp.id.with("on"), if on { 1.0 } else { 0.0 }, SOFT);
    let h = hover(ui, &resp);
    let s = press(ui, &resp) * (1.0 + 0.06 * pulse);
    let r = scale_rect(rect, s);
    let painter = ui.painter();
    if pulse > 0.01 {
        painter.rect_filled(r.expand(5.0 * pulse), 24, alpha(ACCENT_2, 0.25 * pulse));
    }
    painter.rect_filled(r, 19, lerp(lerp(CARD_2, HOVER, h), Color32::from_rgb(0x3A, 0x2A, 0x5C), t));
    painter.rect_stroke(r, 19, Stroke::new(1.0, lerp(Color32::from_white_alpha(22), alpha(ACCENT, 0.9), t)), egui::StrokeKind::Inside);
    let col = lerp(TEXT_2, Color32::WHITE, t.max(h * 0.6));
    let mut x = r.left() + 16.0;
    if let Some(ic) = ic {
        icon(painter, ic, pos2(x + 8.0, r.center().y), 16.0, lerp(TEXT_2, ACCENT_2, t));
        x += iw;
    }
    painter.galley(pos2(x, r.center().y - g.size().y / 2.0), g, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A colour circle: the gradient going round it, a ring that springs in when chosen, slowly turning when chosen.
pub fn orb(ui: &mut Ui, stops: &[Color32], selected: bool, label: &str, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size + 24.0, size + 30.0), Sense::click());
    let t = spring(ui, resp.id.with("sel"), if selected { 1.0 } else { 0.0 }, SPRING);
    let h = hover(ui, &resp);
    let s = press(ui, &resp);
    let c = pos2(rect.center().x, rect.top() + size / 2.0 + 4.0);
    let painter = ui.painter();
    let time = ui.input(|i| i.time) as f32;
    // the chosen colour turns slowly, at whatever pace the window is redrawn anyway
    let rot = if selected { time * 0.6 } else { 0.0 };
    let rad = size / 2.0 * s * (1.0 + 0.05 * h);
    if t > 0.01 {
        painter.circle_filled(c, rad + 8.0 * t, alpha(lerp_stops(stops, 0.3), 0.22 * t));
        painter.circle_stroke(c, rad + 4.0 * t, Stroke::new(2.5, alpha(Color32::WHITE, t.min(1.0))));
    }
    sweep_disc(painter, c, rad - 3.0 * t.clamp(0.0, 1.0), stops, rot, 1.0);
    let font = FontId::new(12.5, if selected { crate::ui::bold() } else { egui::FontFamily::Proportional });
    painter.text(pos2(c.x, rect.bottom() - 9.0), Align2::CENTER_CENTER, label, font, lerp(TEXT_2, TEXT, t.max(h)));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The round play / pause button: the triangle morphs into two bars; a ring beats with the bass while playing.
pub fn play_button(ui: &mut Ui, on: bool, bass: f32, peak: bool, d: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(d + 16.0, d + 16.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let m = spring(ui, resp.id.with("m"), if on { 1.0 } else { 0.0 }, SPRING);
    let s = press(ui, &resp);
    let h = hover(ui, &resp);
    let ring_id = resp.id.with("ring");
    if on && peak {
        kick(ui, ring_id, 1.0);
    }
    let ring = spring(ui, ring_id, 0.0, (60.0, 9.0));
    let c = rect.center();
    let r = d / 2.0 * s * (1.0 + 0.04 * h + 0.05 * bass * m);
    let painter = ui.painter();
    if m > 0.01 {
        painter.circle_filled(c, r + 6.0 + 4.0 * bass, alpha(ACCENT_2, 0.16 * m * (0.5 + bass)));
        if ring > 0.02 {
            painter.circle_stroke(c, r + 2.0 + 8.0 * (1.0 - ring), Stroke::new(2.0, alpha(Color32::WHITE, 0.5 * ring)));
        }
    }
    gradient_rounded(painter, Rect::from_center_size(c, vec2(r * 2.0, r * 2.0)), r, &[ACCENT, ACCENT_2]);
    // play triangle (two halves) -> pause bars
    let k = r / 26.0;
    let lerp2 = |a: Pos2, b: Pos2| pos2(a.x + (b.x - a.x) * m, a.y + (b.y - a.y) * m);
    let o = |x: f32, y: f32| c + vec2(x * k, y * k);
    let left = [lerp2(o(-7.0, -12.0), o(-9.0, -11.0)), lerp2(o(3.0, -6.0), o(-3.0, -11.0)), lerp2(o(3.0, 6.0), o(-3.0, 11.0)), lerp2(o(-7.0, 12.0), o(-9.0, 11.0))];
    let right = [lerp2(o(3.0, -6.0), o(3.0, -11.0)), lerp2(o(13.0, 0.0), o(9.0, -11.0)), lerp2(o(13.0, 0.0), o(9.0, 11.0)), lerp2(o(3.0, 6.0), o(3.0, 11.0))];
    painter.add(Shape::convex_polygon(left.to_vec(), Color32::WHITE, Stroke::NONE));
    painter.add(Shape::convex_polygon(right.to_vec(), Color32::WHITE, Stroke::NONE));
    resp
}

/// LED strip: one rounded pill per LED, with a soft glow under the lit ones.
pub fn strip(painter: &egui::Painter, r: Rect, px: &[u8], n: usize, gamma: &[u8; 256], dim: f32, glow: bool) {
    if n == 0 {
        return;
    }
    let lw = r.width() / n as f32;
    let gap = (lw * 0.22).clamp(1.0, 4.0);
    for i in 0..n {
        let (a, b, c) = (px[i * 3] as usize, px[i * 3 + 1] as usize, px[i * 3 + 2] as usize);
        let col = Color32::from_rgb(gamma[a], gamma[b], gamma[c]);
        let col = lerp(Color32::from_rgb(0x1E, 0x22, 0x2C), col, dim);
        let x = r.left() + i as f32 * lw;
        let led = Rect::from_min_size(pos2(x, r.top()), vec2((lw - gap).max(1.0), r.height()));
        if glow {
            let lum = (a.max(b).max(c)) as f32 / 255.0 * dim;
            if lum > 0.08 {
                painter.rect_filled(led.expand2(vec2(gap * 0.5, r.height() * 0.6)), lw, alpha(col, 0.09 * lum));
            }
        }
        painter.rect_filled(led, (lw - gap).min(r.height()) / 2.0, col);
    }
}
