#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};
use font8x8::{UnicodeFonts, BASIC_FONTS};
use std::path::PathBuf;

const PALETTE: [Color32; 28] = [
    Color32::from_rgb(0, 0, 0),
    Color32::from_rgb(64, 64, 64),
    Color32::from_rgb(128, 128, 128),
    Color32::from_rgb(192, 192, 192),
    Color32::from_rgb(255, 255, 255),
    Color32::from_rgb(128, 0, 0),
    Color32::from_rgb(255, 0, 0),
    Color32::from_rgb(255, 128, 0),
    Color32::from_rgb(255, 255, 0),
    Color32::from_rgb(128, 255, 0),
    Color32::from_rgb(0, 192, 0),
    Color32::from_rgb(0, 128, 128),
    Color32::from_rgb(0, 0, 255),
    Color32::from_rgb(128, 0, 128),
    Color32::from_rgb(255, 255, 255),
    Color32::from_rgb(224, 224, 224),
    Color32::from_rgb(192, 192, 192),
    Color32::from_rgb(160, 160, 160),
    Color32::from_rgb(128, 128, 128),
    Color32::from_rgb(255, 200, 200),
    Color32::from_rgb(255, 160, 160),
    Color32::from_rgb(255, 224, 160),
    Color32::from_rgb(255, 255, 160),
    Color32::from_rgb(200, 255, 160),
    Color32::from_rgb(160, 255, 160),
    Color32::from_rgb(160, 255, 255),
    Color32::from_rgb(160, 200, 255),
    Color32::from_rgb(224, 160, 255),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pencil,
    Brush,
    Eraser,
    Fill,
    Picker,
    Line,
    Rect,
    Ellipse,
    Triangle,
    Select,
    Text,
}

impl Tool {
    fn label(self) -> &'static str {
        match self {
            Tool::Pencil => "Lapis",
            Tool::Brush => "Pincel",
            Tool::Eraser => "Borracha",
            Tool::Fill => "Balde",
            Tool::Picker => "Conta-gotas",
            Tool::Line => "Linha",
            Tool::Rect => "Retangulo",
            Tool::Ellipse => "Elipse",
            Tool::Triangle => "Triangulo",
            Tool::Select => "Selecao",
            Tool::Text => "Texto",
        }
    }
    fn is_shape(self) -> bool {
        matches!(self, Tool::Line | Tool::Rect | Tool::Ellipse | Tool::Triangle)
    }
}

struct Doc {
    w: usize,
    h: usize,
    px: Vec<Color32>,
}

impl Doc {
    fn new(w: usize, h: usize) -> Self {
        Self { w: w.max(1), h: h.max(1), px: vec![Color32::WHITE; w.max(1) * h.max(1)] }
    }
    fn inb(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h
    }
    fn get(&self, x: i32, y: i32) -> Color32 {
        if self.inb(x, y) {
            self.px[y as usize * self.w + x as usize]
        } else {
            Color32::WHITE
        }
    }
    fn set(&mut self, x: i32, y: i32, c: Color32) {
        if self.inb(x, y) {
            self.px[y as usize * self.w + x as usize] = c;
        }
    }
    fn stamp(&mut self, cx: i32, cy: i32, r: f32, c: Color32) {
        let ri = r.ceil() as i32;
        let r2 = r * r;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                if (dx * dx + dy * dy) as f32 <= r2 {
                    self.set(cx + dx, cy + dy, c);
                }
            }
        }
    }
    fn stroke(&mut self, a: (i32, i32), b: (i32, i32), t: f32, c: Color32) {
        let (mut x0, mut y0) = a;
        let (x1, y1) = b;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let r = (t / 2.0).max(0.5);
        loop {
            if t <= 1.5 {
                self.set(x0, y0, c);
            } else {
                self.stamp(x0, y0, r, c);
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
    fn filled_rect(&mut self, a: (i32, i32), b: (i32, i32), c: Color32) {
        let x0 = a.0.min(b.0);
        let x1 = a.0.max(b.0);
        let y0 = a.1.min(b.1);
        let y1 = a.1.max(b.1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, c);
            }
        }
    }
    fn rect_outline(&mut self, a: (i32, i32), b: (i32, i32), t: f32, c: Color32) {
        let x0 = a.0.min(b.0);
        let x1 = a.0.max(b.0);
        let y0 = a.1.min(b.1);
        let y1 = a.1.max(b.1);
        self.stroke((x0, y0), (x1, y0), t, c);
        self.stroke((x1, y0), (x1, y1), t, c);
        self.stroke((x1, y1), (x0, y1), t, c);
        self.stroke((x0, y1), (x0, y0), t, c);
    }
    fn ellipse(&mut self, a: (i32, i32), b: (i32, i32), t: f32, c: Color32, filled: bool) {
        let cx = (a.0 + b.0) as f32 / 2.0;
        let cy = (a.1 + b.1) as f32 / 2.0;
        let rx = (a.0 - b.0).abs() as f32 / 2.0;
        let ry = (a.1 - b.1).abs() as f32 / 2.0;
        if rx < 1.0 || ry < 1.0 {
            self.stroke(a, b, t, c);
            return;
        }
        if filled {
            let y0 = (cy - ry).floor() as i32;
            let y1 = (cy + ry).ceil() as i32;
            for y in y0..=y1 {
                let dy = (y as f32 - cy) / ry;
                if dy.abs() > 1.0 {
                    continue;
                }
                let dx = rx * (1.0 - dy * dy).sqrt();
                let x0 = (cx - dx).round() as i32;
                let x1 = (cx + dx).round() as i32;
                for x in x0..=x1 {
                    self.set(x, y, c);
                }
            }
        } else {
            let steps = ((rx.max(ry) * 4.0) as i32).max(32);
            for i in 0..=steps {
                let ang = i as f32 / steps as f32 * std::f32::consts::TAU;
                let x = cx + rx * ang.cos();
                let y = cy + ry * ang.sin();
                self.stamp(x.round() as i32, y.round() as i32, (t / 2.0).max(0.5), c);
            }
        }
    }
    fn triangle(&mut self, a: (i32, i32), b: (i32, i32), t: f32, c: Color32, filled: bool) {
        let apex = ((a.0 + b.0) / 2, a.1);
        let p1 = (a.0, b.1);
        let p2 = (b.0, b.1);
        if filled {
            let minx = p1.0.min(p2.0).min(apex.0);
            let maxx = p1.0.max(p2.0).max(apex.0);
            let miny = p1.1.min(p2.1).min(apex.1);
            let maxy = p1.1.max(p2.1).max(apex.1);
            for y in miny..=maxy {
                for x in minx..=maxx {
                    if in_tri(
                        (x as f32 + 0.5, y as f32 + 0.5),
                        (apex.0 as f32, apex.1 as f32),
                        (p1.0 as f32, p1.1 as f32),
                        (p2.0 as f32, p2.1 as f32),
                    ) {
                        self.set(x, y, c);
                    }
                }
            }
        } else {
            self.stroke(apex, p1, t, c);
            self.stroke(p1, p2, t, c);
            self.stroke(p2, apex, t, c);
        }
    }
    fn flood_fill(&mut self, x: i32, y: i32, c: Color32) {
        if !self.inb(x, y) {
            return;
        }
        let target = self.get(x, y);
        if target == c {
            return;
        }
        let mut stack = vec![(x, y)];
        while let Some((px, py)) = stack.pop() {
            if !self.inb(px, py) || self.get(px, py) != target {
                continue;
            }
            self.set(px, py, c);
            stack.push((px + 1, py));
            stack.push((px - 1, py));
            stack.push((px, py + 1));
            stack.push((px, py - 1));
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, c: Color32) {
        let mut cx = x;
        let mut cy = y;
        for ch in s.chars() {
            if ch == '\n' {
                cx = x;
                cy += 9 * scale;
                continue;
            }
            if let Some(glyph) = BASIC_FONTS.get(ch) {
                for (row, bits) in glyph.iter().enumerate() {
                    for col in 0..8 {
                        if (bits >> col) & 1 == 1 {
                            for dy in 0..scale {
                                for dx in 0..scale {
                                    self.set(cx + col * scale + dx, cy + row as i32 * scale + dy, c);
                                }
                            }
                        }
                    }
                }
            }
            cx += 8 * scale;
        }
    }
}

fn in_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let d1 = (p.0 - b.0) * (a.1 - b.1) - (a.0 - b.0) * (p.1 - b.1);
    let d2 = (p.0 - c.0) * (b.1 - c.1) - (b.0 - c.0) * (p.1 - c.1);
    let d3 = (p.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (p.1 - a.1);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

struct Snapshot {
    w: usize,
    h: usize,
    px: Vec<Color32>,
}

struct StrokeState {
    start: (i32, i32),
    last: (i32, i32),
    color: Color32,
}

struct FloatSel {
    w: usize,
    h: usize,
    px: Vec<Color32>,
    pos: (i32, i32),
    base: Vec<Color32>,
}

struct PaintApp {
    doc: Doc,
    tex: Option<egui::TextureHandle>,
    dirty: bool,
    tool: Tool,
    filled: bool,
    thickness: f32,
    zoom: f32,
    primary: Color32,
    secondary: Color32,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    stroke: Option<StrokeState>,
    sel: Option<(i32, i32, i32, i32)>,
    clipboard: Option<(usize, usize, Vec<Color32>)>,
    float: Option<FloatSel>,
    dragging: bool,
    drag_from: (i32, i32),
    float_from: (i32, i32),
    text_pos: Option<(i32, i32)>,
    text_buf: String,
    text_size: i32,
    show_text: bool,
    show_resize: bool,
    rs_w: usize,
    rs_h: usize,
    rs_blank: bool,
    show_about: bool,
    msg: String,
    file_path: Option<PathBuf>,
    hover: Option<(i32, i32)>,
}

impl PaintApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(6.0, 4.0);
        cc.egui_ctx.set_style(style);
        Self {
            doc: Doc::new(1000, 600),
            tex: None,
            dirty: true,
            tool: Tool::Pencil,
            filled: false,
            thickness: 4.0,
            zoom: 1.0,
            primary: Color32::BLACK,
            secondary: Color32::WHITE,
            undo: Vec::new(),
            redo: Vec::new(),
            stroke: None,
            sel: None,
            clipboard: None,
            float: None,
            dragging: false,
            drag_from: (0, 0),
            float_from: (0, 0),
            text_pos: None,
            text_buf: String::new(),
            text_size: 2,
            show_text: false,
            show_resize: false,
            rs_w: 1000,
            rs_h: 600,
            rs_blank: false,
            show_about: false,
            msg: String::from("Pronto"),
            file_path: None,
            hover: None,
        }
    }

    fn rebuild_texture(&mut self, ctx: &egui::Context) {
        if self.doc.px.len() != self.doc.w * self.doc.h {
            return;
        }
        let mut bytes = Vec::with_capacity(self.doc.px.len() * 4);
        for c in &self.doc.px {
            bytes.extend_from_slice(&c.to_array());
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([self.doc.w, self.doc.h], &bytes);
        match &mut self.tex {
            Some(t) => t.set(img, egui::TextureOptions::NEAREST),
            None => {
                self.tex = Some(ctx.load_texture("canvas", img, egui::TextureOptions::NEAREST))
            }
        }
        self.dirty = false;
    }

    fn push_undo(&mut self) {
        self.undo.push(Snapshot { w: self.doc.w, h: self.doc.h, px: self.doc.px.clone() });
        if self.undo.len() > 40 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn do_undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(Snapshot { w: self.doc.w, h: self.doc.h, px: self.doc.px.clone() });
            self.doc = Doc { w: s.w, h: s.h, px: s.px };
            self.tex = None;
            self.dirty = true;
            self.sel = None;
            self.float = None;
        }
    }

    fn do_redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(Snapshot { w: self.doc.w, h: self.doc.h, px: self.doc.px.clone() });
            self.doc = Doc { w: s.w, h: s.h, px: s.px };
            self.tex = None;
            self.dirty = true;
            self.sel = None;
            self.float = None;
        }
    }

    fn begin(&mut self, p: (i32, i32), secondary: bool) {
        let color = if secondary { self.secondary } else { self.primary };
        match self.tool {
            Tool::Picker => {
                let c = self.doc.get(p.0, p.1);
                if secondary {
                    self.secondary = c;
                } else {
                    self.primary = c;
                }
            }
            Tool::Text => {
                self.text_pos = Some(p);
                self.show_text = true;
            }
            Tool::Select => {
                let inside = self
                    .sel
                    .map(|(x0, y0, x1, y1)| p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1)
                    .unwrap_or(false);
                if inside {
                    if self.float.is_none() {
                        self.push_undo();
                        self.lift_sel();
                    }
                    self.dragging = true;
                    self.drag_from = p;
                    self.float_from = self.float.as_ref().map(|f| f.pos).unwrap_or(p);
                } else {
                    self.commit_float();
                    self.sel = Some((p.0, p.1, p.0, p.1));
                    self.dragging = false;
                }
            }
            _ => {
                self.push_undo();
                let c = if self.tool == Tool::Eraser { Color32::WHITE } else { color };
                match self.tool {
                    Tool::Fill => self.doc.flood_fill(p.0, p.1, c),
                    Tool::Pencil => self.doc.set(p.0, p.1, c),
                    Tool::Brush | Tool::Eraser => {
                        self.doc.stamp(p.0, p.1, (self.thickness / 2.0).max(0.5), c)
                    }
                    _ => {}
                }
                self.dirty = true;
            }
        }
        self.stroke = Some(StrokeState { start: p, last: p, color });
    }

    fn cont(&mut self, p: (i32, i32)) {
        let Some(mut s) = self.stroke.take() else { return };
        match self.tool {
            Tool::Pencil => {
                self.doc.stroke(s.last, p, 1.0, s.color);
                self.dirty = true;
            }
            Tool::Brush | Tool::Eraser => {
                let c = if self.tool == Tool::Eraser { Color32::WHITE } else { s.color };
                self.doc.stroke(s.last, p, self.thickness.max(1.0), c);
                self.dirty = true;
            }
            Tool::Select => {
                if self.dragging {
                    self.move_float(p);
                } else if let Some(sel) = &mut self.sel {
                    sel.2 = p.0;
                    sel.3 = p.1;
                }
            }
            _ => {}
        }
        s.last = p;
        self.stroke = Some(s);
    }

    fn end(&mut self) {
        let Some(s) = self.stroke.take() else { return };
        match self.tool {
            Tool::Line => self.doc.stroke(s.start, s.last, self.thickness, s.color),
            Tool::Rect => {
                if self.filled {
                    self.doc.filled_rect(s.start, s.last, s.color)
                } else {
                    self.doc.rect_outline(s.start, s.last, self.thickness, s.color)
                }
            }
            Tool::Ellipse => self.doc.ellipse(s.start, s.last, self.thickness, s.color, self.filled),
            Tool::Triangle => self.doc.triangle(s.start, s.last, self.thickness, s.color, self.filled),
            Tool::Select => {
                if self.dragging {
                    self.commit_float();
                    self.dragging = false;
                } else if s.start == s.last {
                    self.sel = None;
                } else {
                    self.normalize_sel();
                }
            }
            _ => {}
        }
        self.dirty = true;
    }

    fn lift_sel(&mut self) {
        if let Some((x0, y0, x1, y1)) = self.sel {
            let w = (x1 - x0 + 1) as usize;
            let h = (y1 - y0 + 1) as usize;
            let mut px = Vec::with_capacity(w * h);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    px.push(self.doc.get(x, y));
                }
            }
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.doc.set(x, y, Color32::WHITE);
                }
            }
            self.float = Some(FloatSel { w, h, px, pos: (x0, y0), base: self.doc.px.clone() });
            self.dirty = true;
        }
    }

    fn move_float(&mut self, p: (i32, i32)) {
        let dx = p.0 - self.drag_from.0;
        let dy = p.1 - self.drag_from.1;
        if let Some(f) = &mut self.float {
            f.pos = (self.float_from.0 + dx, self.float_from.1 + dy);
            self.doc.px.copy_from_slice(&f.base);
            for y in 0..f.h {
                for x in 0..f.w {
                    let c = f.px[y * f.w + x];
                    self.doc.set(f.pos.0 + x as i32, f.pos.1 + y as i32, c);
                }
            }
            self.sel = Some((f.pos.0, f.pos.1, f.pos.0 + f.w as i32 - 1, f.pos.1 + f.h as i32 - 1));
            self.dirty = true;
        }
    }

    fn commit_float(&mut self) {
        if let Some(f) = self.float.take() {
            self.sel = Some((f.pos.0, f.pos.1, f.pos.0 + f.w as i32 - 1, f.pos.1 + f.h as i32 - 1));
            self.dirty = true;
        }
    }

    fn normalize_sel(&mut self) {
        if let Some((x0, y0, x1, y1)) = self.sel {
            let maxx = self.doc.w as i32 - 1;
            let maxy = self.doc.h as i32 - 1;
            let a = (x0.min(x1).clamp(0, maxx), y0.min(y1).clamp(0, maxy));
            let b = (x0.max(x1).clamp(0, maxx), y0.max(y1).clamp(0, maxy));
            self.sel = Some((a.0, a.1, b.0, b.1));
        }
    }

    fn copy_sel(&mut self, cut: bool) {
        if let Some((x0, y0, x1, y1)) = self.sel {
            let w = (x1 - x0 + 1) as usize;
            let h = (y1 - y0 + 1) as usize;
            let mut px = Vec::with_capacity(w * h);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    px.push(self.doc.get(x, y));
                }
            }
            self.clipboard = Some((w, h, px));
            if cut {
                self.push_undo();
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        self.doc.set(x, y, Color32::WHITE);
                    }
                }
                self.dirty = true;
            }
        }
    }

    fn paste(&mut self) {
        if let Some((w, h, px)) = self.clipboard.clone() {
            self.commit_float();
            self.push_undo();
            let (ox, oy) = self.sel.map(|s| (s.0, s.1)).unwrap_or((0, 0));
            for y in 0..h {
                for x in 0..w {
                    self.doc.set(ox + x as i32, oy + y as i32, px[y * w + x]);
                }
            }
            self.sel = Some((ox, oy, ox + w as i32 - 1, oy + h as i32 - 1));
            self.dirty = true;
        }
    }

    fn delete_sel(&mut self) {
        self.commit_float();
        if let Some((x0, y0, x1, y1)) = self.sel {
            self.push_undo();
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.doc.set(x, y, Color32::WHITE);
                }
            }
            self.dirty = true;
        }
    }

    fn crop(&mut self) {
        self.commit_float();
        if let Some((x0, y0, x1, y1)) = self.sel {
            let w = (x1 - x0 + 1) as usize;
            let h = (y1 - y0 + 1) as usize;
            let mut px = Vec::with_capacity(w * h);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    px.push(self.doc.get(x, y));
                }
            }
            self.push_undo();
            self.doc = Doc { w, h, px };
            self.sel = None;
            self.float = None;
            self.tex = None;
            self.dirty = true;
        }
    }

    fn apply_resize(&mut self, nw: usize, nh: usize, blank: bool) {
        self.push_undo();
        let nw = nw.max(1);
        let nh = nh.max(1);
        let mut px = vec![Color32::WHITE; nw * nh];
        if !blank {
            for y in 0..self.doc.h.min(nh) {
                for x in 0..self.doc.w.min(nw) {
                    px[y * nw + x] = self.doc.px[y * self.doc.w + x];
                }
            }
        }
        self.doc = Doc { w: nw, h: nh, px };
        self.sel = None;
        self.float = None;
        self.tex = None;
        self.dirty = true;
    }

    fn apply_text(&mut self) {
        if let Some((x, y)) = self.text_pos {
            if !self.text_buf.is_empty() {
                self.push_undo();
                let buf = self.text_buf.clone();
                self.doc.text(x, y, &buf, self.text_size.max(1), self.primary);
                self.dirty = true;
            }
        }
    }

    fn invert(&mut self) {
        self.push_undo();
        for c in &mut self.doc.px {
            *c = Color32::from_rgb(255 - c.r(), 255 - c.g(), 255 - c.b());
        }
        self.dirty = true;
    }

    fn clear(&mut self) {
        self.push_undo();
        for c in &mut self.doc.px {
            *c = Color32::WHITE;
        }
        self.dirty = true;
    }

    fn save(&mut self) {
        match self.file_path.clone() {
            Some(p) => self.save_to(p),
            None => self.save_as(),
        }
    }

    fn save_as(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name("desenho.png")
            .save_file()
        {
            self.save_to(p);
        }
    }

    fn save_to(&mut self, path: PathBuf) {
        let mut bytes = Vec::with_capacity(self.doc.px.len() * 4);
        for c in &self.doc.px {
            bytes.extend_from_slice(&c.to_array());
        }
        match image::save_buffer(
            &path,
            &bytes,
            self.doc.w as u32,
            self.doc.h as u32,
            image::ColorType::Rgba8,
        ) {
            Ok(_) => {
                self.msg = format!("Salvo: {}", path.display());
                self.file_path = Some(path);
            }
            Err(e) => self.msg = format!("Erro ao salvar: {e}"),
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Imagens", &["png", "jpg", "jpeg", "bmp", "gif"])
            .pick_file()
        {
            match image::open(&path) {
                Ok(img) => {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let mut px = Vec::with_capacity((w * h) as usize);
                    for p in rgba.pixels() {
                        px.push(Color32::from_rgb(p[0], p[1], p[2]));
                    }
                    self.doc = Doc { w: w as usize, h: h as usize, px };
                    self.tex = None;
                    self.dirty = true;
                    self.sel = None;
                    self.float = None;
                    self.undo.clear();
                    self.redo.clear();
                    self.file_path = Some(path.clone());
                    self.msg = format!("Aberto: {}", path.display());
                }
                Err(e) => self.msg = format!("Erro ao abrir: {e}"),
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let (u, r, s, o, n, c, x, v, a, del, esc) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl;
            (
                ctrl && i.key_pressed(egui::Key::Z),
                ctrl && i.key_pressed(egui::Key::Y),
                ctrl && i.key_pressed(egui::Key::S),
                ctrl && i.key_pressed(egui::Key::O),
                ctrl && i.key_pressed(egui::Key::N),
                ctrl && i.key_pressed(egui::Key::C),
                ctrl && i.key_pressed(egui::Key::X),
                ctrl && i.key_pressed(egui::Key::V),
                ctrl && i.key_pressed(egui::Key::A),
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if u {
            self.do_undo();
        }
        if r {
            self.do_redo();
        }
        if s {
            self.save();
        }
        if o {
            self.open_dialog();
        }
        if n {
            self.rs_w = self.doc.w;
            self.rs_h = self.doc.h;
            self.rs_blank = true;
            self.show_resize = true;
        }
        if c {
            self.copy_sel(false);
        }
        if x {
            self.copy_sel(true);
        }
        if v {
            self.paste();
        }
        if a {
            self.sel = Some((0, 0, self.doc.w as i32 - 1, self.doc.h as i32 - 1));
        }
        if del {
            self.delete_sel();
        }
        if esc {
            self.commit_float();
            self.sel = None;
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let size = Vec2::new(self.doc.w as f32 * self.zoom, self.doc.h as f32 * self.zoom);
        let (resp, painter) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = resp.rect;
        let zoom = self.zoom;
        let dw = self.doc.w as i32;
        let dh = self.doc.h as i32;
        let to_px = move |pos: Pos2| -> (i32, i32) {
            let x = ((pos.x - rect.min.x) / zoom).floor() as i32;
            let y = ((pos.y - rect.min.y) / zoom).floor() as i32;
            (x.clamp(0, dw - 1), y.clamp(0, dh - 1))
        };

        let secondary = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Secondary));
        if let Some(pos) = resp.interact_pointer_pos() {
            let p = to_px(pos);
            if resp.clicked() || resp.secondary_clicked() {
                self.begin(p, secondary);
                self.end();
            } else if resp.drag_started() {
                self.begin(p, secondary);
            } else if resp.dragged() {
                self.cont(p);
            }
        }
        if resp.drag_stopped() {
            self.end();
        }
        if let Some(pos) = resp.hover_pos() {
            self.hover = Some(to_px(pos));
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        } else {
            self.hover = None;
        }

        if self.tex.is_none() || self.dirty {
            self.rebuild_texture(ctx);
        }

        if let Some(t) = &self.tex {
            painter.image(
                t.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        let p2s = |p: (i32, i32)| -> Pos2 {
            Pos2::new(rect.min.x + p.0 as f32 * zoom, rect.min.y + p.1 as f32 * zoom)
        };

        if let Some(s) = &self.stroke {
            if self.tool.is_shape() {
                let a = p2s(s.start);
                let b = p2s(s.last);
                let stroke = Stroke::new((self.thickness * zoom).max(1.0), s.color);
                let mut pts: Vec<Pos2> = Vec::new();
                match self.tool {
                    Tool::Line => {
                        painter.line_segment([a, b], stroke);
                    }
                    Tool::Rect => {
                        pts = vec![
                            egui::pos2(a.x, a.y),
                            egui::pos2(b.x, a.y),
                            egui::pos2(b.x, b.y),
                            egui::pos2(a.x, b.y),
                        ];
                    }
                    Tool::Ellipse => {
                        let cx = (a.x + b.x) / 2.0;
                        let cy = (a.y + b.y) / 2.0;
                        let rx = (b.x - a.x).abs() / 2.0;
                        let ry = (b.y - a.y).abs() / 2.0;
                        for i in 0..=64 {
                            let t = i as f32 / 64.0 * std::f32::consts::TAU;
                            pts.push(egui::pos2(cx + rx * t.cos(), cy + ry * t.sin()));
                        }
                    }
                    Tool::Triangle => {
                        pts = vec![
                            egui::pos2(a.x, b.y),
                            egui::pos2((a.x + b.x) / 2.0, a.y),
                            egui::pos2(b.x, b.y),
                        ];
                    }
                    _ => {}
                }
                if !pts.is_empty() {
                    if self.filled {
                        painter.add(egui::Shape::convex_polygon(
                            pts.clone(),
                            s.color.gamma_multiply(0.5),
                            Stroke::NONE,
                        ));
                    }
                    painter.add(egui::Shape::closed_line(pts, stroke));
                }
            }
        }

        if let Some((x0, y0, x1, y1)) = self.sel {
            let a = p2s((x0, y0));
            let b = p2s((x1 + 1, y1 + 1));
            let pts = vec![
                egui::pos2(a.x, a.y),
                egui::pos2(b.x, a.y),
                egui::pos2(b.x, b.y),
                egui::pos2(a.x, b.y),
            ];
            painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0_f32, Color32::from_rgb(0, 90, 200))));
        }

        let border = Stroke::new(1.0_f32, Color32::from_gray(120));
        painter.line_segment([rect.left_top(), rect.right_top()], border);
        painter.line_segment([rect.right_top(), rect.right_bottom()], border);
        painter.line_segment([rect.right_bottom(), rect.left_bottom()], border);
        painter.line_segment([rect.left_bottom(), rect.left_top()], border);
    }
}

impl eframe::App for PaintApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shortcuts(ctx);

        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("Arquivo", |ui| {
                    if ui.button("Novo...      Ctrl+N").clicked() {
                        self.rs_w = self.doc.w;
                        self.rs_h = self.doc.h;
                        self.rs_blank = true;
                        self.show_resize = true;
                        ui.close_menu();
                    }
                    if ui.button("Abrir...     Ctrl+O").clicked() {
                        self.open_dialog();
                        ui.close_menu();
                    }
                    if ui.button("Salvar       Ctrl+S").clicked() {
                        self.save();
                        ui.close_menu();
                    }
                    if ui.button("Salvar como...").clicked() {
                        self.save_as();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Sair").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("Editar", |ui| {
                    if ui.button("Desfazer    Ctrl+Z").clicked() {
                        self.do_undo();
                        ui.close_menu();
                    }
                    if ui.button("Refazer     Ctrl+Y").clicked() {
                        self.do_redo();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Recortar    Ctrl+X").clicked() {
                        self.copy_sel(true);
                        ui.close_menu();
                    }
                    if ui.button("Copiar      Ctrl+C").clicked() {
                        self.copy_sel(false);
                        ui.close_menu();
                    }
                    if ui.button("Colar       Ctrl+V").clicked() {
                        self.paste();
                        ui.close_menu();
                    }
                    if ui.button("Excluir     Del").clicked() {
                        self.delete_sel();
                        ui.close_menu();
                    }
                    if ui.button("Selecionar tudo  Ctrl+A").clicked() {
                        self.sel = Some((0, 0, self.doc.w as i32 - 1, self.doc.h as i32 - 1));
                        ui.close_menu();
                    }
                });
                ui.menu_button("Imagem", |ui| {
                    if ui.button("Redimensionar...").clicked() {
                        self.rs_w = self.doc.w;
                        self.rs_h = self.doc.h;
                        self.rs_blank = false;
                        self.show_resize = true;
                        ui.close_menu();
                    }
                    if ui.button("Recortar selecao").clicked() {
                        self.crop();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Inverter cores").clicked() {
                        self.invert();
                        ui.close_menu();
                    }
                    if ui.button("Limpar imagem").clicked() {
                        self.clear();
                        ui.close_menu();
                    }
                });
                ui.menu_button("Exibir", |ui| {
                    if ui.button("Aumentar zoom").clicked() {
                        self.zoom = (self.zoom + 0.25).min(16.0);
                        ui.close_menu();
                    }
                    if ui.button("Diminuir zoom").clicked() {
                        self.zoom = (self.zoom - 0.25).max(0.25);
                        ui.close_menu();
                    }
                    if ui.button("Zoom 100%").clicked() {
                        self.zoom = 1.0;
                        ui.close_menu();
                    }
                });
                ui.menu_button("Ajuda", |ui| {
                    if ui.button("Sobre").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let name = self
                        .file_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| String::from("Sem titulo"));
                    ui.label(name);
                });
            });
            ui.separator();

            ui.horizontal_wrapped(|ui| {
                let old = self.tool;
                for t in [
                    Tool::Pencil,
                    Tool::Brush,
                    Tool::Eraser,
                    Tool::Fill,
                    Tool::Picker,
                    Tool::Line,
                    Tool::Rect,
                    Tool::Ellipse,
                    Tool::Triangle,
                    Tool::Select,
                    Tool::Text,
                ] {
                    ui.selectable_value(&mut self.tool, t, t.label());
                }
                if self.tool != old {
                    self.commit_float();
                }
                ui.separator();
                ui.checkbox(&mut self.filled, "Preencher");
                ui.separator();
                ui.add(egui::Slider::new(&mut self.thickness, 1.0..=64.0).text("Tamanho"));
                ui.separator();
                if ui.button("-").clicked() {
                    self.zoom = (self.zoom - 0.25).max(0.25);
                }
                ui.label(format!("{:.0}%", self.zoom * 100.0));
                if ui.button("+").clicked() {
                    self.zoom = (self.zoom + 0.25).min(16.0);
                }
            });

            ui.horizontal(|ui| {
                ui.label("Cor 1");
                ui.color_edit_button_srgba(&mut self.primary);
                ui.label("Cor 2");
                ui.color_edit_button_srgba(&mut self.secondary);
                ui.separator();
                for row in 0..2 {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                        ui.horizontal(|ui| {
                            for i in 0..14 {
                                let c = PALETTE[row * 14 + i];
                                let r = ui.add(
                                    egui::Button::new("")
                                        .fill(c)
                                        .min_size(Vec2::splat(18.0))
                                        .stroke(Stroke::new(1.0_f32, Color32::from_gray(140))),
                                );
                                if r.clicked() {
                                    self.primary = c;
                                }
                                if r.secondary_clicked() {
                                    self.secondary = c;
                                }
                            }
                        });
                    });
                }
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{} x {} px", self.doc.w, self.doc.h));
                ui.separator();
                if let Some((x, y)) = self.hover {
                    ui.label(format!("{x}, {y}"));
                } else {
                    ui.label("-");
                }
                ui.separator();
                ui.label(format!("Zoom {:.0}%", self.zoom * 100.0));
                ui.separator();
                ui.label(self.msg.as_str());
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                self.canvas(ui, ctx);
            });
        });

        if self.show_text {
            let mut open = true;
            egui::Window::new("Inserir texto")
                .open(&mut open)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut self.text_buf).desired_rows(3).desired_width(260.0));
                    ui.horizontal(|ui| {
                        ui.label("Escala:");
                        ui.add(egui::DragValue::new(&mut self.text_size).range(1..=20));
                        if ui.button("Aplicar").clicked() {
                            self.apply_text();
                            self.show_text = false;
                        }
                    });
                });
            if !open {
                self.show_text = false;
            }
        }

        if self.show_resize {
            let mut open = true;
            let title = if self.rs_blank { "Nova imagem" } else { "Redimensionar imagem" };
            egui::Window::new(title)
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Largura:");
                        ui.add(egui::DragValue::new(&mut self.rs_w).range(1..=8000));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Altura:");
                        ui.add(egui::DragValue::new(&mut self.rs_h).range(1..=8000));
                    });
                    if ui.button("Aplicar").clicked() {
                        self.apply_resize(self.rs_w, self.rs_h, self.rs_blank);
                        self.show_resize = false;
                    }
                });
            if !open {
                self.show_resize = false;
            }
        }

        if self.show_about {
            let mut open = true;
            egui::Window::new("Sobre").open(&mut open).show(ctx, |ui| {
                ui.label("Paint RS - clone do MS Paint feito em Rust (egui).");
                ui.label("Ferramentas: lapis, pincel, borracha, balde, conta-gotas,");
                ui.label("linha, retangulo, elipse, triangulo, selecao e texto.");
                ui.label("Atalhos: Ctrl+Z/Y, Ctrl+C/X/V, Ctrl+A, Del, Ctrl+S/O/N.");
            });
            if !open {
                self.show_about = false;
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Paint RS"),
        ..Default::default()
    };
    eframe::run_native("Paint RS", options, Box::new(|cc| Ok(Box::new(PaintApp::new(cc)))))
}
