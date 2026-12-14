use super::*;
use egui::{pos2, vec2, ColorImage, Painter, Pos2, TextureHandle, TextureOptions};
use std::f32::consts::{FRAC_PI_2, TAU};
use sunburst::{fill, label, text, Chart};

const LONGITUDES: usize = 8192;
const EMPTY: usize = usize::MAX;

struct Atlas {
    cells: Vec<usize>,
    levels: usize,
}

impl Atlas {
    fn new(tiles: &[Tile]) -> Self {
        let levels = tiles.iter().map(|t| t.depth).max().unwrap_or(0) + 1;
        let mut cells = vec![EMPTY; LONGITUDES * levels];
        // Longitude encodes the same byte share as an arc in the sunburst.
        // A terminal item fills all remaining latitudes in its branch.
        for (i, t) in tiles.iter().enumerate() {
            let (a, b) = t.angles.unwrap();
            let column =
                |angle: f32| ((angle / TAU * LONGITUDES as f32).round() as usize).min(LONGITUDES);
            let last = if t.expanded { t.depth + 1 } else { levels };
            for row in t.depth..last {
                let base = row * LONGITUDES;
                cells[base + column(a)..base + column(b)].fill(i);
            }
        }
        Self { cells, levels }
    }

    fn sample(&self, longitude: f32, y: f32) -> usize {
        let col = ((longitude.rem_euclid(TAU) / TAU * LONGITUDES as f32) as usize) % LONGITUDES;
        // Equal steps in height give bands of equal surface area.
        let row = (((1. - y) * 0.5 * self.levels as f32) as usize).min(self.levels - 1);
        self.cells[row * LONGITUDES + col]
    }
}

struct Surface {
    texture: TextureHandle,
    owners: Vec<usize>,
    size: usize,
    captions: Vec<(usize, Pos2, f32)>,
}

impl Surface {
    fn hit(&self, rect: Rect, p: Pos2) -> Option<usize> {
        if !rect.contains(p) {
            return None;
        }
        let d = (p - rect.min) * (self.size as f32 / rect.width());
        let x = (d.x as usize).min(self.size - 1);
        let y = (d.y as usize).min(self.size - 1);
        let i = self.owners[y * self.size + x];
        (i != EMPTY).then_some(i)
    }
}

pub(super) struct Globe {
    yaw: f32,
    pitch: f32,
    surface: Option<Surface>,
}

impl Default for Globe {
    fn default() -> Self {
        Self {
            yaw: -2.86,
            pitch: 0.22,
            surface: None,
        }
    }
}

impl Globe {
    pub(super) fn invalidate(&mut self) {
        self.surface = None;
    }

    fn rotate(&mut self, delta: egui::Vec2, radius: f32) {
        self.yaw = (self.yaw + delta.x / radius).rem_euclid(TAU);
        self.pitch = (self.pitch + delta.y / radius).clamp(-FRAC_PI_2, FRAC_PI_2);
        self.invalidate();
    }

    // Cast orthographic rays at the visible hemisphere. The same owner buffer
    // drives outlines, label placement and pointer picking.
    fn render(&self, p: &Painter, tree: &Tree, tiles: &[Tile], rect: Rect, size: usize) -> Surface {
        let atlas = Atlas::new(tiles);
        let mut image = ColorImage::new([size, size], Color32::TRANSPARENT);
        let mut owners = vec![EMPTY; size * size];
        let colors: Vec<_> = tiles.iter().map(|t| fill(tree, t).to_array()).collect();
        let mut stats = vec![(0usize, 0usize, 0usize); tiles.len()];
        let (sin, cos) = self.pitch.sin_cos();
        let scale = 2. / size as f32;
        for row in 0..size {
            let y = 1. - (row as f32 + 0.5) * scale;
            for col in 0..size {
                let x = (col as f32 + 0.5) * scale - 1.;
                let zz = 1. - x * x - y * y;
                if zz <= 0. {
                    continue;
                }
                let z = zz.sqrt();
                let i = atlas.sample(x.atan2(z * cos - y * sin) - self.yaw, y * cos + z * sin);
                if i == EMPTY {
                    continue;
                }
                let k = row * size + col;
                owners[k] = i;
                let s = &mut stats[i];
                s.0 += col;
                s.1 += row;
                s.2 += 1;
                let [r, g, b, _] = colors[i];
                let light = (-0.42 * x + 0.55 * y + 0.72 * z).max(0.);
                let diffuse = 0.35 + 0.63 * light + 0.09 * z;
                let shine = 48. * (-0.23 * x + 0.3 * y + 0.925 * z).max(0.).powi(36)
                    + 23. * (1. - z).powi(3);
                let channel = |c: u8| (c as f32 * diffuse + shine) as u8;
                image.pixels[k] = Color32::from_rgb(channel(r), channel(g), channel(b));
                if (col > 0 && owners[k - 1] != i) || (row > 0 && owners[k - size] != i) {
                    image.pixels[k] = image.pixels[k].lerp_to_gamma(BASE, 0.76);
                }
            }
        }
        let unit = rect.width() / size as f32;
        let mut captions = Vec::new();
        for (i, (sx, sy, count)) in stats.into_iter().enumerate() {
            if count == 0 || (count as f32) * unit * unit < 1500. {
                continue;
            }
            let (x, y) = (sx / count, sy / count);
            let h = (10. / unit).ceil() as usize;
            if y < h || y + h >= size {
                continue;
            }
            let mut half = 0;
            while half < x.min(size - 1 - x) && (half as f32) * unit < 83. {
                if [y - h, y, y + h]
                    .iter()
                    .any(|&r| owners[r * size + x - half] != i || owners[r * size + x + half] != i)
                {
                    break;
                }
                half += 1;
            }
            if half as f32 * unit >= 23. {
                let pt = rect.min + vec2(x as f32, y as f32) * unit;
                captions.push((i, pt, 2. * half as f32 * unit - 6.));
            }
        }
        let texture = p
            .ctx()
            .load_texture("disk-globe", image, TextureOptions::LINEAR);
        Surface {
            texture,
            owners,
            size,
            captions,
        }
    }

    pub(super) fn draw(
        &mut self,
        p: &Painter,
        chart: &Chart,
        tree: &Tree,
        tiles: &[Tile],
        hit: &egui::Response,
        selected: Option<usize>,
    ) -> Option<usize> {
        let radius = chart.radius * 0.92;
        let rect = Rect::from_center_size(chart.center, egui::Vec2::splat(2. * radius));
        let dragging = hit.dragged_by(egui::PointerButton::Primary);
        if dragging {
            self.rotate(hit.drag_delta(), radius);
            p.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        let size = ((rect.width() * p.ctx().pixels_per_point()).round() as usize)
            .clamp(64, if dragging { 480 } else { 1100 });
        if self.surface.as_ref().is_none_or(|s| s.size != size) {
            self.surface = Some(self.render(p, tree, tiles, rect, size));
        }
        let surface = self.surface.as_ref().unwrap();
        let hover = hit
            .hover_pos()
            .filter(|_| !dragging)
            .and_then(|pos| chart.legend_hit(pos).or_else(|| surface.hit(rect, pos)));
        let active =
            hover.or_else(|| selected.and_then(|id| tiles.iter().position(|t| t.id == Some(id))));
        p.circle_filled(
            chart.center + vec2(0., radius * 0.024),
            radius + 2.,
            Color32::from_black_alpha(110),
        );
        p.image(
            surface.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        if !dragging {
            for &(i, at, w) in &surface.captions {
                let name = label(tree, &tiles[i]);
                let width = (p
                    .layout_no_wrap(name.clone(), FontId::proportional(12.), TEXT)
                    .size()
                    .x
                    + 10.)
                    .min(w);
                let bg = Rect::from_center_size(at, vec2(width, 19.));
                let on = active == Some(i);
                p.rect_filled(
                    bg,
                    4.,
                    if on {
                        TEXT
                    } else {
                        Color32::from_black_alpha(135)
                    },
                );
                text(p, at, width - 6., 12., name, if on { BASE } else { TEXT });
            }
        }
        chart.draw_legend(p, tree, tiles, active);
        let detail = if let Some(i) = active {
            let t = &tiles[i];
            format!(
                "{}  ·  {}  ·  {}",
                label(tree, t),
                bytes(t.bytes),
                chart.percentage(t.bytes)
            )
        } else {
            format!("{}  ·  {}", tr().sphere, tr().rotate)
        };
        text(
            p,
            chart.center + vec2(0., radius + 15.),
            radius * 2.,
            13.,
            detail,
            MUTED,
        );
        hover
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latitude_and_longitude_pick_the_visible_branch() {
        let tile = |a, b, depth, expanded| Tile {
            rect: Rect::NOTHING,
            angles: Some((a, b)),
            depth,
            expanded,
            bytes: 1,
            space: None,
            id: None,
        };
        let atlas = Atlas::new(&[
            tile(0., TAU / 2., 0, true),
            tile(0., TAU / 2., 1, false),
            tile(TAU / 2., TAU, 0, false),
        ]);
        assert_eq!(atlas.sample(0., 1.), 0);
        assert_eq!(atlas.sample(0., -1.), 1);
        assert_eq!(atlas.sample(-0.1, 1.), 2);
        assert_eq!(atlas.sample(-0.1, -1.), 2);
        assert_eq!(atlas.sample(TAU, 0.5), 0);
        assert!(!atlas.cells.contains(&EMPTY));
    }
}
