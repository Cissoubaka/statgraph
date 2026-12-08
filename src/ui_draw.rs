//! Painting of the study (Form1::majgraph) and of the little tool icons.

use crate::model::{scale_of, vector_geometry, Study, View, P};
use egui::{Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};

pub const BROWN: Color32 = Color32::from_rgb(165, 42, 42);
pub const BLUE: Color32 = Color32::from_rgb(0, 0, 255);
pub const RED: Color32 = Color32::from_rgb(255, 0, 0);
pub const GREEN: Color32 = Color32::from_rgb(0, 128, 0);

/// Maps study coordinates (form pixels) to the screen.
#[derive(Clone, Copy)]
pub struct Tf {
    pub origin: Pos2,
    pub center: Pos2,
    pub k: f32,
}

impl Tf {
    pub fn identity(origin: Pos2) -> Self {
        Tf { origin, center: Pos2::ZERO, k: 1.0 }
    }
    pub fn p(&self, x: f64, y: f64) -> Pos2 {
        Pos2::new(
            self.origin.x + (x as f32 - self.center.x) * self.k,
            self.origin.y + (y as f32 - self.center.y) * self.k,
        )
    }
    pub fn pp(&self, p: P) -> Pos2 {
        self.p(p.x as f64, p.y as f64)
    }
}

pub struct SceneExtras {
    pub accro: Option<P>,
    pub accro2: Option<P>,
}

fn seg(painter: &Painter, tf: &Tf, a: (f64, f64), b: (f64, f64), stroke: Stroke) {
    painter.line_segment([tf.p(a.0, a.1), tf.p(b.0, b.1)], stroke);
}

fn cross_double(painter: &Painter, tf: &Tf, c: P, h: i32, col: Color32) {
    let s = Stroke::new(1.0, col);
    let (x, y) = (c.x as f64, c.y as f64);
    let h = h as f64;
    seg(painter, tf, (x - h, y + 1.0), (x + h, y + 1.0), s);
    seg(painter, tf, (x + 1.0, y + h), (x + 1.0, y - h), s);
    seg(painter, tf, (x - h, y - 1.0), (x + h, y - 1.0), s);
    seg(painter, tf, (x - 1.0, y + h), (x - 1.0, y - h), s);
}

fn cross(painter: &Painter, tf: &Tf, c: P, h: i32, stroke: Stroke) {
    let (x, y) = (c.x as f64, c.y as f64);
    let h = h as f64;
    seg(painter, tf, (x - h, y), (x + h, y), stroke);
    seg(painter, tf, (x, y + h), (x, y - h), stroke);
}

/// Clip the infinite line through a (direction d) to rect r (screen space).
fn clip_line(a: Pos2, d: egui::Vec2, r: Rect) -> Option<(Pos2, Pos2)> {
    if d.length_sq() < 1e-12 || !d.x.is_finite() || !d.y.is_finite() {
        return None;
    }
    let mut t0 = f32::NEG_INFINITY;
    let mut t1 = f32::INFINITY;
    for (p, dp, lo, hi) in [(a.x, d.x, r.min.x, r.max.x), (a.y, d.y, r.min.y, r.max.y)] {
        if dp.abs() < 1e-9 {
            if p < lo || p > hi {
                return None;
            }
        } else {
            let (ta, tb) = ((lo - p) / dp, (hi - p) / dp);
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
    }
    if t0 > t1 {
        return None;
    }
    Some((a + d * t0, a + d * t1))
}

/// The direction of the original's ±10000 px line: angle atan(slope).
fn line_dir(c: P, p2: P) -> egui::Vec2 {
    let dx = (p2.x - c.x) as f64;
    let dy = (p2.y - c.y) as f64;
    let m = if dx.abs() < 1e-11 { dy / dy.abs() * 1e16 } else { dy / dx };
    let a = m.atan();
    egui::vec2(a.cos() as f32, a.sin() as f32)
}

fn text(painter: &Painter, tf: &Tf, at: P, s: &str, font: &FontId) {
    let s = s.replace("\r\n", "\n");
    let fid = FontId::new(font.size * tf.k.max(0.5), font.family.clone());
    painter.text(tf.pp(at), egui::Align2::LEFT_TOP, s, fid, BROWN);
}

/// Form1::majgraph — draws everything in study coordinates.
pub fn draw_scene(
    painter: &Painter,
    tf: &Tf,
    clip: Rect,
    st: &Study,
    view: &View,
    image: Option<(&egui::TextureHandle, [usize; 2])>,
    extra: &SceneExtras,
    font: &FontId,
) {
    let painter = painter.with_clip_rect(clip);
    let painter = &painter;
    painter.rect_filled(clip, 0.0, Color32::WHITE);

    if let Some((tex, size)) = image {
        let z = 1.0 + view.zoom as f64 / 20.0;
        let x0 = (view.hscroll - 500) as f64;
        let y0 = 30.0 + (view.vscroll - 500) as f64;
        let w = (size[0] as f64 * z).round();
        let h = (size[1] as f64 * z).round();
        let r = Rect::from_min_max(tf.p(x0, y0), tf.p(x0 + w, y0 + h));
        painter.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }

    let scale = scale_of(view.trackbar1);
    let pen3 = Stroke::new(3.0 * tf.k.max(1.0), BROWN);
    for i in 1..=st.n_pt {
        let t = &st.trace[i];
        if t.check_pt {
            cross_double(painter, tf, t.coords, 7, RED);
        }
        cross(painter, tf, t.coords, 10, Stroke::new(1.0, BLUE));
        if t.dir && !t.intensite_c {
            if let Some((a, b)) = clip_line(tf.pp(t.coords), line_dir(t.coords, t.pt2), clip) {
                painter.line_segment([a, b], Stroke::new(1.0, BLUE));
            }
        }
        let mut label = format!("Action.{} : {}", i, t.commentaire);
        if t.intensite_c && t.dir && t.intensite != 0.0 {
            label.push_str(&format!("\r\n{} N", crate::model::fmt_num(t.intensite as f64)));
        }
        text(painter, tf, t.coords, &label, font);
        if t.intensite_c && t.dir && t.intensite != 0.0 {
            let s = if t.sens { -1.0 } else { 1.0 };
            if let Some((end, h1, h2)) = vector_geometry(t.coords, t.pt2, t.intensite as f64, s, scale) {
                painter.line_segment([tf.pp(end), tf.pp(t.coords)], pen3);
                painter.line_segment([tf.pp(end), tf.pp(h1)], pen3);
                painter.line_segment([tf.pp(end), tf.pp(h2)], pen3);
            }
        }
    }

    for i in 1..=st.n_tc {
        let c = &st.compl[i];
        let pen = Stroke::new(1.0, c.coul);
        match c.typ {
            1 => {
                if c.check_pt {
                    cross_double(painter, tf, c.coords, 7, RED);
                }
                cross(painter, tf, c.coords, 10, pen);
            }
            2 => {
                if let Some((a, b)) = clip_line(tf.pp(c.coords), line_dir(c.coords, c.pt2), clip) {
                    painter.add(Shape::dashed_line(&[a, b], pen, 3.0, 1.0));
                }
                cross(painter, tf, c.coords, 5, pen);
                if c.check_pt {
                    cross_double(painter, tf, c.coords, 2, RED);
                }
            }
            4 => {
                if c.intensite == 0.0 {
                    continue;
                }
                cross(painter, tf, c.coords, 5, pen);
                if c.check_pt {
                    cross_double(painter, tf, c.coords, 2, RED);
                }
                if let Some((end, h1, h2)) = vector_geometry(c.coords, c.pt2, c.intensite as f64, 1.0, scale) {
                    painter.line_segment([tf.pp(end), tf.pp(c.coords)], pen);
                    painter.line_segment([tf.pp(end), tf.pp(h1)], pen);
                    painter.line_segment([tf.pp(end), tf.pp(h2)], pen);
                }
                let mut owner = None;
                for k in 0..=10 {
                    if !st.result[k].connu && st.result[k].index == i as i32 {
                        owner = Some(k);
                        break;
                    }
                }
                let lab = match owner {
                    Some(k) => format!("Action.{}\r\n{} N", k, crate::model::fmt_num(c.intensite as f64)),
                    None => format!("\r\n{} N", crate::model::fmt_num(c.intensite as f64)),
                };
                text(painter, tf, c.coords, &lab, font);
            }
            _ => {}
        }
    }

    if let Some(a) = extra.accro {
        cross_double(painter, tf, a, 2, GREEN);
    }
    if let Some(a) = extra.accro2 {
        cross_double(painter, tf, a, 2, GREEN);
    }
}

/// Small pictures for the "Outils standards" buttons (own drawings).
pub fn draw_icon(painter: &Painter, r: Rect, which: usize) {
    let c = r.center();
    let k = Stroke::new(1.0, Color32::BLACK);
    match which {
        0 => {
            // new page
            let pr = Rect::from_center_size(c, egui::vec2(16.0, 20.0));
            painter.rect_filled(pr, 0.0, Color32::WHITE);
            let pts = vec![
                pr.left_top(),
                Pos2::new(pr.right() - 5.0, pr.top()),
                Pos2::new(pr.right(), pr.top() + 5.0),
                pr.right_bottom(),
                pr.left_bottom(),
                pr.left_top(),
            ];
            painter.add(Shape::line(pts, k));
            painter.line_segment([Pos2::new(pr.right() - 5.0, pr.top()), Pos2::new(pr.right() - 5.0, pr.top() + 5.0)], k);
            painter.line_segment([Pos2::new(pr.right() - 5.0, pr.top() + 5.0), Pos2::new(pr.right(), pr.top() + 5.0)], k);
        }
        1 => {
            // open folder (olive and yellow, with a curved arrow)
            let back = Rect::from_min_size(c + egui::vec2(-11.0, -5.0), egui::vec2(16.0, 12.0));
            painter.rect_filled(back, 0.0, Color32::from_rgb(128, 128, 0));
            painter.rect_stroke(back, 0.0, k, egui::StrokeKind::Inside);
            let front = vec![
                c + egui::vec2(-11.0, 8.0),
                c + egui::vec2(-6.0, 0.0),
                c + egui::vec2(11.0, 0.0),
                c + egui::vec2(6.0, 8.0),
            ];
            painter.add(Shape::convex_polygon(front, Color32::from_rgb(240, 240, 120), k));
            let arc: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let t = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
                    c + egui::vec2(5.0 + 5.0 * t.cos(), -5.0 + 4.0 * t.sin())
                })
                .collect();
            painter.add(Shape::line(arc, Stroke::new(1.2, Color32::BLACK)));
            painter.line_segment([c + egui::vec2(10.0, -5.0), c + egui::vec2(8.0, -7.0)], Stroke::new(1.2, Color32::BLACK));
            painter.line_segment([c + egui::vec2(10.0, -5.0), c + egui::vec2(12.0, -7.0)], Stroke::new(1.2, Color32::BLACK));
        }
        2 => {
            // floppy disk (olive face, black frame)
            let d = Rect::from_center_size(c, egui::vec2(20.0, 20.0));
            painter.rect_filled(d, 0.0, Color32::from_rgb(20, 20, 20));
            painter.rect_filled(Rect::from_min_size(d.min + egui::vec2(3.0, 2.0), egui::vec2(14.0, 9.0)), 0.0, Color32::from_rgb(128, 128, 0));
            painter.rect_filled(Rect::from_min_size(d.min + egui::vec2(5.0, 13.0), egui::vec2(10.0, 7.0)), 0.0, Color32::from_rgb(128, 128, 0));
            painter.rect_filled(Rect::from_min_size(d.min + egui::vec2(11.0, 14.0), egui::vec2(2.0, 5.0)), 0.0, Color32::from_rgb(20, 20, 20));
        }
        3 => {
            // printer
            let paper = Rect::from_min_size(c + egui::vec2(-5.0, -11.0), egui::vec2(10.0, 9.0));
            painter.rect_filled(paper, 0.0, Color32::WHITE);
            painter.rect_stroke(paper, 0.0, k, egui::StrokeKind::Inside);
            let body = vec![
                c + egui::vec2(-11.0, -2.0),
                c + egui::vec2(9.0, -2.0),
                c + egui::vec2(11.0, 6.0),
                c + egui::vec2(-9.0, 6.0),
            ];
            painter.add(Shape::convex_polygon(body, Color32::from_rgb(150, 150, 170), k));
            painter.rect_filled(Rect::from_min_size(c + egui::vec2(-8.0, 6.0), egui::vec2(17.0, 4.0)), 0.0, Color32::from_rgb(90, 90, 110));
        }
        4 => {
            // two small overlapping squares (image layout)
            let a = Rect::from_min_size(c + egui::vec2(-6.0, -6.0), egui::vec2(8.0, 8.0));
            let b = Rect::from_min_size(c + egui::vec2(-2.0, -2.0), egui::vec2(8.0, 8.0));
            painter.rect_filled(a, 0.0, Color32::from_rgb(230, 230, 110));
            painter.rect_stroke(a, 0.0, k, egui::StrokeKind::Inside);
            painter.rect_filled(b, 0.0, Color32::from_rgb(200, 200, 60));
            painter.rect_stroke(b, 0.0, k, egui::StrokeKind::Inside);
        }
        _ => {
            // magnifier
            painter.circle(c + egui::vec2(-2.0, -2.0), 5.5, Color32::from_rgb(200, 230, 250), Stroke::new(1.5, Color32::from_rgb(60, 90, 130)));
            painter.line_segment([c + egui::vec2(2.0, 2.0), c + egui::vec2(7.0, 7.0)], Stroke::new(2.5, Color32::from_rgb(40, 40, 60)));
        }
    }
}
