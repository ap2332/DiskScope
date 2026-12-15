use super::*;
use egui::{pos2, vec2, Align2, Mesh, Painter, Pos2, Vec2};
use std::f32::consts::TAU;

pub(super) struct Chart {
    center: Pos2,
    hub: f32,
    label_radius: f32,
    radius: f32,
    pitch: f32,
    space_radius: f32,
    span: (f32, f32),
    detail: f32,
    hub_inner: f32,
    legend: Vec<(usize, Rect)>,
    total: u64,
}

fn direction(a: f32) -> Vec2 {
    vec2(a.sin(), -a.cos())
}

fn label(tree: &Tree, t: &Tile) -> String {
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

fn folder_color(id: usize, depth: usize) -> Color32 {
    let palette = [
        (242, 190, 126),
        (237, 159, 102),
        (229, 151, 119),
        (226, 177, 123),
        (237, 170, 103),
    ];
    let (r, g, b) = palette[id % palette.len()];
    Color32::from_rgb(r, g, b).lerp_to_gamma(BASE, depth.min(7) as f32 * 0.075)
}

fn fill(tree: &Tree, t: &Tile, depth: usize) -> Color32 {
    match t.space {
        Some(SpaceKind::Free) => Color32::from_gray(167),
        Some(SpaceKind::Unread) => Color32::from_gray(82),
        Some(SpaceKind::Scanned) => Color32::from_gray(109),
        None => match t.id {
            None => Color32::from_rgb(101, 117, 132),
            Some(id) if tree.nodes[id].dir => folder_color(id, depth + t.depth),
            Some(id) => Color32::from_rgb(80, 145 + (id % 4) as u8 * 9, 210),
        },
    }
}

fn text(p: &Painter, at: Pos2, width: f32, size: f32, s: String, color: Color32) {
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
    pub(super) fn new(area: Rect, tiles: &[Tile], layers: usize) -> Self {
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
            hub,
            label_radius: hub,
            radius,
            pitch,
            span: (0., TAU),
            detail: 1.,
            hub_inner: 0.,
            space_radius: hub + pitch * layers.min(levels) as f32,
            legend,
            total,
        }
    }

    // The folder becomes the hub. Its children unfold from its outer edge.
    pub(super) fn zoom_from(&mut self, parent: &Self, folder: &Tile, t: f32) {
        let (a, b) = folder.angles.expect("radial folder");
        self.span = (egui::lerp(a..=0., t), egui::lerp(b..=TAU, t));
        let (inner, outer) = parent.radii(folder);
        let height = self.radius - self.hub;
        self.hub_inner = inner * (1. - t);
        let new_inner = egui::lerp(outer..=self.hub, t);
        let new_outer = egui::lerp(outer..=self.radius, t);
        let factor = (new_outer - new_inner) / height;
        self.pitch *= factor;
        self.space_radius = new_inner + (self.space_radius - self.hub) * factor;
        self.hub = new_inner;
        self.radius = new_outer;
        self.detail = t;
    }

    pub(super) fn in_hub(&self, p: Pos2) -> bool {
        p.distance(self.center) < self.hub
    }

    fn radii(&self, t: &Tile) -> (f32, f32) {
        let inner = self.hub + self.pitch * t.depth as f32;
        let outer = if matches!(t.space, Some(SpaceKind::Free | SpaceKind::Unread)) {
            self.space_radius
        } else {
            inner + self.pitch
        };
        (inner, outer)
    }

    pub(super) fn hit(&self, tiles: &[Tile], p: Pos2) -> Option<usize> {
        if let Some((i, _)) = self.legend.iter().find(|(_, r)| r.contains(p)) {
            return Some(*i);
        }
        let d = p - self.center;
        let distance = d.length();
        if distance < self.hub || distance >= self.radius {
            return None;
        }
        let angle = d.x.atan2(-d.y).rem_euclid(TAU);
        tiles.iter().position(|t| {
            let (inner, outer) = self.radii(t);
            distance >= inner
                && distance < outer
                && t.angles.is_some_and(|(a, b)| a <= angle && angle < b)
        })
    }

    fn percentage(&self, n: u64) -> String {
        let value = 100.0 * n as f64 / self.total.max(1) as f64;
        if n < self.total && value >= 99.95 {
            ">99.9%".into()
        } else if value < 0.1 {
            "<0.1%".into()
        } else {
            format!("{value:.1}%")
        }
    }

    fn sector(
        &self,
        mesh: &mut Mesh,
        (a, b): (f32, f32),
        (inner, outer): (f32, f32),
        color: Color32,
    ) {
        let steps = ((b - a) * outer / 7.0).ceil().max(1.0) as usize;
        for j in 0..=steps {
            let d = direction(a + (b - a) * j as f32 / steps as f32);
            let k = mesh.vertices.len() as u32;
            mesh.colored_vertex(self.center + d * inner, color);
            mesh.colored_vertex(self.center + d * outer, color);
            if j > 0 {
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k, k - 1, k + 1);
            }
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
        // Match a folder's color across views, including jumps over multiple rings.
        let depth = std::iter::successors(tree.nodes[current].parent, |&id| tree.nodes[id].parent)
            .take(8)
            .count();
        let hub_color = if current == 0 {
            PANEL
        } else {
            folder_color(current, depth.saturating_sub(1))
        };
        let mut mesh = Mesh::default();
        if self.detail < 1.0 {
            // Keep parent sectors from showing through gaps in the opening branch.
            self.sector(&mut mesh, self.span, (self.hub, self.radius), BASE);
        }
        let active =
            hover.or_else(|| selected.and_then(|id| tiles.iter().position(|t| t.id == Some(id))));
        let mut captions = Vec::new();
        for (i, t) in tiles.iter().enumerate() {
            let (a, b) = t.angles.unwrap();
            let angle = |x: f32| egui::lerp(self.span.0..=self.span.1, x / TAU);
            let (a, b) = (angle(a), angle(b));
            let (inner, outer) = self.radii(t);
            let mid = (inner + outer) * 0.5;
            let gap = if b - a >= TAU {
                0.0
            } else {
                (0.65 / mid).min((b - a) * 0.13)
            };
            let color = fill(tree, t, depth);
            let color = if active == Some(i) {
                color.lerp_to_gamma(Color32::WHITE, 0.32)
            } else {
                color
            };
            let pad = (self.pitch * 0.1).min(0.8);
            self.sector(
                &mut mesh,
                (a + gap, b - gap),
                (inner + pad, outer - pad),
                color,
            );
            // Inscribe the label in a disk that fits between both radii and both edges.
            let width = ((outer - inner).min(2.0 * mid * ((b - a).min(TAU * 0.5) * 0.5).sin())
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
        if self.detail < 1. {
            self.sector(
                &mut mesh,
                self.span,
                (
                    self.hub_inner,
                    (self.hub - 2. * self.detail).max(self.hub_inner),
                ),
                hub_color,
            );
        } else {
            p.circle_filled(self.center, (self.hub - 2.).max(0.), hub_color);
        }
        p.add(egui::Shape::mesh(mesh));
        for (at, width, name, ink) in captions {
            text(p, at, width, 12.0, name, ink);
        }
        if self.detail < 0.85 {
            return;
        }
        let mut details = p.clone();
        details.multiply_opacity(((self.detail - 0.85) / 0.15).min(1.));
        let p = &details;
        let (ink, secondary) = if current == 0 {
            (TEXT, MUTED)
        } else if hub_color.r() as u16 + hub_color.g() as u16 * 2 > 350 {
            (BASE, BASE)
        } else {
            (Color32::WHITE, Color32::WHITE)
        };
        let (name, size, detail) = if let Some(i) = active {
            let t = &tiles[i];
            (label(tree, t), t.bytes, self.percentage(t.bytes))
        } else {
            (
                RustSizeSniffer::folder_label(tree, current),
                self.total,
                if current == 0 {
                    "100%".into()
                } else {
                    format!("↑ {}", tr().up)
                },
            )
        };
        let w = self.label_radius * 1.65;
        text(p, self.center - vec2(0.0, 22.0), w, 12.0, name, secondary);
        text(
            p,
            self.center,
            w,
            (self.label_radius * 0.24).clamp(13.0, 23.0),
            bytes(size),
            ink,
        );
        text(p, self.center + vec2(0.0, 22.0), w, 12.0, detail, secondary);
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
            p.circle_filled(r.left_center() + vec2(9.0, 0.0), 4.5, fill(tree, t, depth));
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_moves_nested_sector_into_hub_and_unfolds_children_outside() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(600., 600.));
        let tile = Tile {
            angles: Some((1., 2.)),
            rect: area,
            id: Some(2),
            depth: 1,
            space: None,
            bytes: 123,
            expanded: true,
        };
        let parent = Chart::new(area, &[tile], 2);
        let (a, b) = parent.radii(&tile);
        for t in [0., 0.5, 1.] {
            let mut chart = Chart::new(area, &[], 1);
            let (hub, radius) = (chart.hub, chart.radius);
            chart.zoom_from(&parent, &tile, t);
            assert_eq!(chart.span, (1. - t, 2. * (1. - t) + TAU * t));
            assert!((chart.hub_inner - a * (1. - t)).abs() < 0.001);
            assert!(chart.hub_inner < chart.hub);
            assert!((chart.hub - (b * (1. - t) + hub * t)).abs() < 0.001);
            assert!((chart.radius - (b * (1. - t) + radius * t)).abs() < 0.001);
        }
    }

    #[test]
    fn rounding_does_not_hide_nonzero_shares() {
        let mut chart = Chart::new(Rect::from_min_size(Pos2::ZERO, vec2(500., 500.)), &[], 3);
        chart.total = 10000;
        assert_eq!(chart.percentage(9999), ">99.9%");
        assert_eq!(chart.percentage(1), "<0.1%");
        assert_eq!(chart.percentage(10000), "100.0%");
    }
    #[test]
    fn disk_space_covers_every_ring_and_can_be_picked_at_outer_edge() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(600., 600.));
        let tile = |space, depth, start, end| Tile {
            rect: area,
            id: None,
            space,
            depth,
            bytes: 100,
            expanded: false,
            angles: Some((start, end)),
        };
        let tiles = [
            tile(Some(SpaceKind::Free), 0, 0., 1.),
            tile(Some(SpaceKind::Unread), 0, 1., 2.),
            tile(None, 2, 2., TAU),
        ];
        let chart = Chart::new(area, &tiles, 3);
        let local = Chart::new(area, &tiles, 2);
        for angle in [0.5, 1.5] {
            assert_eq!(
                local.hit(
                    &tiles,
                    local.center + direction(angle) * (local.hub + 2.5 * local.pitch)
                ),
                None
            );
        }
        for (i, angle) in [0.5, 1.5].into_iter().enumerate() {
            for level in 0..3 {
                let point = chart.center
                    + direction(angle) * (chart.hub + (level as f32 + 0.5) * chart.pitch);
                assert_eq!(chart.hit(&tiles, point), Some(i));
            }
        }
        assert_eq!(
            chart.hit(&tiles, chart.center + direction(1.5) * (chart.radius + 1.)),
            None
        );
    }
}
