use super::*;
use egui::{pos2, vec2, Align2, Mesh, Painter, Pos2, Vec2};
use std::f32::consts::TAU;

pub(super) struct Chart {
    pub(super) center: Pos2,
    pub(super) radius: f32,
    hub: f32,
    pitch: f32,
    legend: Vec<(usize, Rect)>,
    total: u64,
}

fn direction(a: f32) -> Vec2 {
    vec2(a.sin(), -a.cos())
}

pub(super) fn label(tree: &Tree, t: &Tile) -> String {
    match t.space {
        Some(SpaceKind::Free) => tr().free.into(),
        Some(SpaceKind::Scanned) => tr().scanned.into(),
        Some(SpaceKind::Unread) => tr().estimated.into(),
        None => t.id.map_or_else(
            || tr().other.into(),
            |id| tree.nodes[id].name.to_string_lossy().into_owned(),
        ),
    }
}

pub(super) fn fill(tree: &Tree, t: &Tile) -> Color32 {
    match t.space {
        Some(SpaceKind::Free) => Color32::from_gray(167),
        Some(SpaceKind::Unread) => Color32::from_gray(82),
        Some(SpaceKind::Scanned) => Color32::from_gray(109),
        None => match t.id {
            None => Color32::from_rgb(101, 117, 132),
            Some(id) if tree.nodes[id].dir => {
                let palette = [
                    (242, 190, 126),
                    (237, 159, 102),
                    (229, 151, 119),
                    (226, 177, 123),
                    (237, 170, 103),
                ];
                let (r, g, b) = palette[id % palette.len()];
                Color32::from_rgb(r, g, b).gamma_multiply(1.0 - t.depth.min(7) as f32 * 0.075)
            }
            Some(id) => Color32::from_rgb(80, 145 + (id % 4) as u8 * 9, 210),
        },
    }
}

pub(super) fn text(p: &Painter, at: Pos2, width: f32, size: f32, s: String, color: Color32) {
    if width < 12.0 {
        return;
    }
    let mut job = egui::text::LayoutJob::simple(s, FontId::proportional(size), color, width);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = p.layout_job(job);
    p.galley(at - galley.size() * 0.5, galley, color);
}

impl Chart {
    pub(super) fn new(area: Rect, tiles: &[Tile]) -> Self {
        let side = if area.width() - area.height() > 260.0 {
            (area.width() * 0.27).clamp(245.0, 360.0)
        } else {
            0.0
        };
        let radius = ((area.width() - side).min(area.height()) * 0.48).max(1.0);
        let center = area.center() - vec2(side * 0.5, 0.0);
        let hub = (radius * 0.26).max(58.0).min(radius * 0.43);
        let levels = tiles.iter().map(|t| t.depth).max().unwrap_or(0) + 1;
        let pitch = (radius - hub) / levels as f32;
        let mut legend = Vec::new();
        let mut total = 0u64;
        for (i, t) in tiles.iter().enumerate().filter(|(_, t)| t.depth == 0) {
            total = total.saturating_add(t.bytes);
            if side > 0.0
                && legend.len() < 12
                && (legend.len() + 1) as f32 * 36.0 < area.height() - 52.0
            {
                let top = area.top() + 48.0 + legend.len() as f32 * 36.0;
                legend.push((
                    i,
                    Rect::from_min_size(pos2(area.right() - side, top), vec2(side - 16.0, 35.0)),
                ));
            }
        }
        Self {
            center,
            radius,
            hub,
            pitch,
            legend,
            total,
        }
    }

    pub(super) fn in_hub(&self, p: Pos2) -> bool {
        p.distance(self.center) < self.hub
    }

    pub(super) fn hit(&self, tiles: &[Tile], p: Pos2) -> Option<usize> {
        if let Some((i, _)) = self.legend.iter().find(|(_, r)| r.contains(p)) {
            return Some(*i);
        }
        let d = p - self.center;
        let offset = d.length() - self.hub;
        if offset < 0.0 {
            return None;
        }
        let depth = (offset / self.pitch).floor() as usize;
        let angle = d.x.atan2(-d.y).rem_euclid(TAU);
        tiles.iter().position(|t| {
            t.depth == depth && t.angles.is_some_and(|(a, b)| a <= angle && angle < b)
        })
    }

    pub(super) fn percentage(&self, n: u64) -> String {
        let value = 100.0 * n as f64 / self.total.max(1) as f64;
        if value < 0.1 {
            "<0.1%".into()
        } else {
            format!("{value:.1}%")
        }
    }

    pub(super) fn draw(
        &self,
        p: &Painter,
        tree: &Tree,
        current: usize,
        tiles: &[Tile],
        hover: Option<usize>,
        selected: Option<usize>,
    ) {
        let mut mesh = Mesh::default();
        let active =
            hover.or_else(|| selected.and_then(|id| tiles.iter().position(|t| t.id == Some(id))));
        let mut captions = Vec::new();
        for (i, t) in tiles.iter().enumerate() {
            let (a, b) = t.angles.unwrap();
            let inner = self.hub + self.pitch * t.depth as f32;
            let outer = inner + self.pitch;
            let mid = (inner + outer) * 0.5;
            let gap = if b - a >= TAU {
                0.0
            } else {
                (0.65 / mid).min((b - a) * 0.13)
            };
            let steps = ((b - a) * outer / 7.0).ceil().max(1.0) as usize;
            let color = fill(tree, t);
            let color = if active == Some(i) {
                color.lerp_to_gamma(Color32::WHITE, 0.32)
            } else {
                color
            };
            let pad = (self.pitch * 0.1).min(0.8);
            for j in 0..=steps {
                let d = direction(a + gap + (b - a - 2.0 * gap) * j as f32 / steps as f32);
                let k = mesh.vertices.len() as u32;
                mesh.colored_vertex(self.center + d * (inner + pad), color);
                mesh.colored_vertex(self.center + d * (outer - pad), color);
                if j > 0 {
                    mesh.add_triangle(k - 2, k - 1, k);
                    mesh.add_triangle(k, k - 1, k + 1);
                }
            }
            // Inscribe the label in a disk that fits between both radii and both edges.
            let width = (self
                .pitch
                .min(2.0 * mid * ((b - a).min(TAU * 0.5) * 0.5).sin())
                - 9.0)
                .max(0.0);
            if width >= 40.0 {
                let at = self.center + direction((a + b) * 0.5) * mid;
                let ink = if color.r() as u16 + color.g() as u16 * 2 > 350 {
                    BASE
                } else {
                    TEXT
                };
                captions.push((at, width, label(tree, t), ink));
            }
        }
        p.add(egui::Shape::mesh(mesh));
        for (at, width, name, ink) in captions {
            text(p, at, width, 12.0, name, ink);
        }
        p.circle_filled(self.center, (self.hub - 2.0).max(0.0), PANEL);
        let (name, size, detail) = if let Some(i) = active {
            let t = &tiles[i];
            (label(tree, t), t.bytes, self.percentage(t.bytes))
        } else {
            (
                tree.nodes[current].name.to_string_lossy().into_owned(),
                self.total,
                if current == 0 {
                    "100%".into()
                } else {
                    format!("↑ {}", tr().up)
                },
            )
        };
        let w = self.hub * 1.65;
        text(p, self.center - vec2(0.0, 22.0), w, 12.0, name, MUTED);
        text(
            p,
            self.center,
            w,
            (self.hub * 0.24).clamp(13.0, 23.0),
            bytes(size),
            TEXT,
        );
        text(p, self.center + vec2(0.0, 22.0), w, 12.0, detail, MUTED);
        self.draw_legend(p, tree, tiles, active);
    }
    pub(super) fn legend_hit(&self, pos: Pos2) -> Option<usize> {
        self.legend
            .iter()
            .find(|(_, r)| r.contains(pos))
            .map(|(i, _)| *i)
    }
    pub(super) fn draw_legend(
        &self,
        p: &Painter,
        tree: &Tree,
        tiles: &[Tile],
        active: Option<usize>,
    ) {
        if let Some((_, r)) = self.legend.first() {
            p.text(
                r.left_top() - vec2(0.0, 24.0),
                Align2::LEFT_CENTER,
                bytes(self.total),
                FontId::proportional(18.0),
                TEXT,
            );
        }
        for &(i, r) in &self.legend {
            let t = &tiles[i];
            if Some(i) == active {
                p.rect_filled(r, 4.0, Color32::from_gray(52));
            }
            p.circle_filled(r.left_center() + vec2(9.0, 0.0), 4.5, fill(tree, t));
            let mut job = egui::text::LayoutJob::simple(
                label(tree, t),
                FontId::proportional(13.0),
                TEXT,
                r.width() - 151.0,
            );
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            let g = p.layout_job(job);
            p.galley(r.left_center() + vec2(21.0, -g.size().y * 0.5), g, TEXT);
            p.text(
                r.right_center() - vec2(61.0, 0.0),
                Align2::RIGHT_CENTER,
                bytes(t.bytes),
                FontId::proportional(12.0),
                MUTED,
            );
            p.text(
                r.right_center() - vec2(5.0, 0.0),
                Align2::RIGHT_CENTER,
                self.percentage(t.bytes),
                FontId::proportional(12.0),
                TEXT,
            );
        }
    }
}
