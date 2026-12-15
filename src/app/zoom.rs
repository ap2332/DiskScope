use super::*;
use egui::emath::RectTransform;
use std::time::Instant;
const DURATION: f32 = 0.36;

/// Keep the old layout for one navigation only. The destination layout is
/// computed once in chart(), so the animation never walks the file tree.
pub(super) struct Zoom {
    started: Instant,
    previous: usize,
    pub(super) up: bool,
    view: View,
    layers: usize,
    source: Layout,
}

impl Zoom {
    pub(super) fn new(
        previous: usize,
        up: bool,
        view: View,
        layers: usize,
        source: Layout,
    ) -> Self {
        Self {
            started: Instant::now(),
            previous,
            up,
            view,
            layers,
            source,
        }
    }

    fn progress(&self, seconds: f32) -> f32 {
        let t = (seconds / DURATION).clamp(0., 1.);
        let smooth = t * t * (3. - 2. * t);
        if self.up {
            1. - smooth
        } else {
            smooth
        }
    }

    pub(super) fn paint(
        &self,
        painter: &egui::Painter,
        tree: &Tree,
        current: usize,
        view: View,
        layers: usize,
        destination: &Layout,
    ) -> bool {
        let elapsed = self.started.elapsed().as_secs_f32();
        if elapsed >= DURATION
            || self.view != view
            || self.layers != layers
            || self.source.0.size().x != destination.0.size().x
        {
            return false;
        }
        let (parent, child, outer_id, inner_id) = if self.up {
            (destination, &self.source, current, self.previous)
        } else {
            (&self.source, destination, self.previous, current)
        };
        // A breadcrumb jump can cross multiple levels. Prefer the deepest
        // visible ancestor when the target itself is hidden by the depth limit.
        let mut id = inner_id;
        let anchor = loop {
            if let Some(tile) = parent.2.iter().find(|x| x.id == Some(id)) {
                break tile;
            }
            let Some(next) = tree.nodes[id].parent else {
                return false;
            };
            if next == outer_id {
                return false;
            }
            id = next;
        };
        let t = self.progress(elapsed);
        let mut back = painter.clone();
        let mut front = painter.clone();
        back.multiply_opacity(1. - t);
        front.multiply_opacity((t * 4.).min(1.));
        match view {
            View::Treemap => {
                let area = child.0;
                let frame = Rect::from_min_max(
                    anchor.rect.min.lerp(area.min, t),
                    anchor.rect.max.lerp(area.max, t),
                );
                if !anchor.rect.is_positive() {
                    return false;
                }
                // Move the surrounding folders out of the viewport while
                // expanding the chosen folder's contents from the same bounds.
                draw_map(
                    &back,
                    tree,
                    parent,
                    RectTransform::from_to(anchor.rect, frame),
                );
                let front = front.with_clip_rect(frame);
                front.rect_filled(frame, 0., BASE);
                draw_map(&front, tree, child, RectTransform::from_to(area, frame));
            }
            View::Sunburst => {
                let outer = sunburst::Chart::new(parent.0, &parent.2, layers);
                let mut inner = sunburst::Chart::new(child.0, &child.2, layers);
                outer.draw(&back, tree, outer_id, &parent.2, None, None);
                inner.zoom_from(&outer, anchor, t);
                inner.draw(&front, tree, inner_id, &child.2, None, None);
            }
        }
        true
    }
}

fn draw_map(p: &egui::Painter, tree: &Tree, layout: &Layout, transform: RectTransform) {
    let unread = layout.1.iter().any(|s| s.kind == SpaceKind::Unread);
    for tile in &layout.2 {
        let rect = transform.transform_rect(tile.rect).intersect(p.clip_rect());
        if rect.width() < 0.5 || rect.height() < 0.5 {
            continue;
        }
        chart::draw_tile(p, tree, &Tile { rect, ..*tile }, unread, false, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returning_reverses_the_same_motion() {
        let make = |up| Zoom::new(0, up, View::Treemap, 3, (Rect::NOTHING, vec![], vec![]));
        for i in 0..=10 {
            let time = i as f32 * 0.036;
            assert!(
                (make(false).progress(time) - make(true).progress(0.36 - time)).abs() < 0.00001
            );
        }
    }
}
