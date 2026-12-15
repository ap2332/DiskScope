use eframe::egui::{pos2, Rect};
use rustsizesniffer::scan::Tree;
use std::{cmp::Reverse, collections::HashMap};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SpaceKind {
    Scanned,
    Free,
    Unread,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct SpaceTile {
    pub kind: SpaceKind,
    pub bytes: u64,
}

#[derive(Clone, Copy)]
pub struct Tile {
    pub angles: Option<(f32, f32)>,
    pub rect: Rect,
    pub id: Option<usize>,
    pub space: Option<SpaceKind>,
    pub bytes: u64,
    pub depth: usize,
    pub expanded: bool,
}

#[derive(Copy, Clone)]
struct Weight {
    id: Option<usize>,
    space: Option<SpaceKind>,
    bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Linear,
    SquareRoot,
}

impl Scale {
    // Transform only the display weight. Never feed it back into byte counts.
    fn weight(self, item: &Weight) -> f64 {
        let bytes = item.bytes as f64;
        match self {
            Self::Linear => bytes,
            Self::SquareRoot => bytes.sqrt(),
        }
    }
}

pub fn visible(
    tree: &Tree,
    area: Rect,
    matches: &[usize],
    layers: usize,
    overrides: &HashMap<usize, usize>,
    space: &[SpaceTile],
    scale: Scale,
) -> Vec<Tile> {
    let mut tiles = Vec::new();
    let items = roots(tree, matches, space);
    let mut map = Map {
        scale,
        tree,
        tiles: &mut tiles,
        overrides,
    };
    // Reserve full-height columns at the right without changing the weight
    // of ordinary items relative to disk space.
    let (columns, files): (Vec<_>, Vec<_>) = items
        .into_iter()
        .partition(|w| matches!(w.space, Some(SpaceKind::Free | SpaceKind::Unread)));
    let mut bounds = area;
    if !columns.is_empty() {
        let total: f64 = files.iter().chain(&columns).map(|w| scale.weight(w)).sum();
        for column in columns.iter().rev() {
            let width = area.width() * (scale.weight(column) / total) as f32;
            let x = (bounds.right() - width).max(area.left());
            let strip = Rect::from_min_max(pos2(x, area.top()), bounds.max);
            map.partition(std::slice::from_ref(column), strip, 0, 0);
            bounds.max.x = x;
        }
    }
    map.partition(&files, bounds, 0, layers.saturating_sub(1));
    tiles
}

fn weights(tree: &Tree, children: &[usize], limit: usize) -> Vec<Weight> {
    let mut items: Vec<_> = children
        .iter()
        .copied()
        .filter(|&id| tree.nodes[id].bytes != 0)
        .collect();
    let order = |&id: &usize| (Reverse(tree.nodes[id].bytes), id);
    let mut rest = 0u64;
    if items.len() > limit {
        items.select_nth_unstable_by_key(limit, order);
        rest = items
            .drain(limit..)
            .fold(0, |sum: u64, id| sum.saturating_add(tree.nodes[id].bytes));
    }
    items.sort_unstable_by_key(order);
    let mut result: Vec<_> = items
        .into_iter()
        .map(|id| Weight {
            id: Some(id),
            space: None,
            bytes: tree.nodes[id].bytes,
        })
        .collect();
    if rest != 0 {
        result.push(Weight {
            id: None,
            space: None,
            bytes: rest,
        });
        result.sort_by_key(|item| Reverse(item.bytes));
    }
    result
}

struct Map<'a> {
    scale: Scale,
    tree: &'a Tree,
    tiles: &'a mut Vec<Tile>,
    overrides: &'a HashMap<usize, usize>,
}

impl Map<'_> {
    fn partition(&mut self, items: &[Weight], area: Rect, depth: usize, limit: usize) {
        if items.is_empty() || !area.is_positive() {
            return;
        }
        if items.len() == 1 {
            let Weight { id, bytes, space } = items[0];
            let inset = area.shrink((area.width().min(area.height()) * 0.14).min(0.55));
            let tile_index = self.tiles.len();
            self.tiles.push(Tile {
                rect: inset,
                angles: None,
                id,
                space,
                depth,
                expanded: false,
                bytes,
            });
            if let Some(id) = id {
                let node = &self.tree.nodes[id];
                let limit = self.overrides.get(&id).copied().unwrap_or(limit);
                if depth < limit
                    && area.width() > 24.0
                    && area.height() > 20.0
                    && !node.children.is_empty()
                {
                    let children = descendants(self.tree, id);
                    let bounds = Rect::from_min_max(
                        inset.min + eframe::egui::vec2(1.0, 12.0),
                        inset.max - eframe::egui::vec2(1.0, 1.0),
                    );
                    self.partition(&children, bounds, depth + 1, limit);
                    self.tiles[tile_index].expanded = self.tiles.len() > tile_index + 1;
                }
            }
            return;
        }
        let total: f64 = items.iter().map(|item| self.scale.weight(item)).sum();
        let mut split = 1;
        let mut first = self.scale.weight(&items[0]);
        while split < items.len() - 1
            && first + (self.scale.weight(&items[split])) * 0.5 < total * 0.5
        {
            first += self.scale.weight(&items[split]);
            split += 1;
        }
        let fraction = (first / total) as f32;
        let (a, b) = if area.width() >= area.height() {
            let x = area.left() + area.width() * fraction;
            (
                Rect::from_min_max(area.min, pos2(x, area.bottom())),
                Rect::from_min_max(pos2(x, area.top()), area.max),
            )
        } else {
            let y = area.top() + area.height() * fraction;
            (
                Rect::from_min_max(area.min, pos2(area.right(), y)),
                Rect::from_min_max(pos2(area.left(), y), area.max),
            )
        };
        self.partition(&items[..split], a, depth, limit);
        self.partition(&items[split..], b, depth, limit);
    }
}

fn roots(tree: &Tree, matches: &[usize], space: &[SpaceTile]) -> Vec<Weight> {
    let mut items = weights(tree, matches, 1400);
    items.extend(
        space
            .iter()
            .filter(|tile| tile.bytes > 0)
            .map(|tile| Weight {
                id: None,
                space: Some(tile.kind),
                bytes: tile.bytes,
            }),
    );
    if !space.is_empty() {
        items.sort_by_key(|tile| Reverse(tile.bytes));
    }

    items
}
fn descendants(tree: &Tree, id: usize) -> Vec<Weight> {
    let node = &tree.nodes[id];
    let bytes = node.bytes;
    let mut children = weights(tree, &node.children, 480);
    let represented = children
        .iter()
        .map(|child| child.bytes)
        .fold(0u64, u64::saturating_add);
    let remainder = bytes.saturating_sub(represented);
    if remainder != 0 {
        children.push(Weight {
            id: None,
            space: None,
            bytes: remainder,
        });
        children.sort_by_key(|child| Reverse(child.bytes));
    }

    children
}
// Angles are clockwise from twelve o'clock. A child's interval is always
// inside its parent's interval, even when a preview omits some children.
pub fn radial(
    tree: &Tree,
    area: Rect,
    matches: &[usize],
    layers: usize,
    overrides: &HashMap<usize, usize>,
    space: &[SpaceTile],
    scale: Scale,
) -> Vec<Tile> {
    let mut tiles = Vec::new();
    let mut map = Map {
        scale,
        tree,
        tiles: &mut tiles,
        overrides,
    };
    map.ring(
        roots(tree, matches, space),
        area,
        (0.0, std::f32::consts::TAU),
        0,
        layers.saturating_sub(1),
    );
    tiles
}

impl Map<'_> {
    fn ring(
        &mut self,
        mut items: Vec<Weight>,
        area: Rect,
        span: (f32, f32),
        depth: usize,
        limit: usize,
    ) {
        let mut total: f64 = items.iter().map(|w| self.scale.weight(w)).sum();
        if total == 0.0 {
            return;
        }
        let pixels = (span.1 - span.0) * area.height().min(area.width()) * 0.5;
        // Combine subpixel slices instead of drawing thousands of invisible wedges.
        let mut other = 0u64;
        items.retain(|w| {
            if w.space.is_none() && (w.id.is_none() || pixels as f64 * self.scale.weight(w) < total)
            {
                other = other.saturating_add(w.bytes);
                false
            } else {
                true
            }
        });
        if other > 0 {
            items.push(Weight {
                id: None,
                space: None,
                bytes: other,
            });
            items.sort_by_key(|w| Reverse(w.bytes));
            // Merging tiny slices changes their combined nonlinear weight.
            total = items.iter().map(|w| self.scale.weight(w)).sum();
        }
        let mut start = span.0;
        let mut sum = 0.0;
        let count = items.len();
        for (i, w) in items.into_iter().enumerate() {
            sum += self.scale.weight(&w);
            let end = if i + 1 == count {
                span.1
            } else {
                span.0 + (span.1 - span.0) * (sum / total) as f32
            };
            let index = self.tiles.len();
            self.tiles.push(Tile {
                rect: area,
                angles: Some((start, end)),
                id: w.id,
                bytes: w.bytes,
                space: w.space,
                depth,
                expanded: false,
            });
            if let Some(id) = w.id {
                let levels = self.overrides.get(&id).copied().unwrap_or(limit);
                if depth < levels && !self.tree.nodes[id].children.is_empty() {
                    self.ring(
                        descendants(self.tree, id),
                        area,
                        (start, end),
                        depth + 1,
                        levels,
                    );
                    self.tiles[index].expanded = self.tiles.len() > index + 1;
                }
            }
            start = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustsizesniffer::scan::Node;
    use std::{ffi::OsString, path::PathBuf, time::Duration};

    fn node(parent: Option<usize>, bytes: u64, children: Vec<usize>) -> Node {
        Node {
            name: OsString::from("fixture"),
            parent,
            dir: !children.is_empty(),
            bytes,
            children,
            read_errors: 0,
            pending: false,
        }
    }

    #[test]
    fn sibling_areas_follow_weights_and_nested_tiles_stay_inside() {
        let tree = Tree {
            root: PathBuf::new(),
            nodes: vec![
                node(None, 100, vec![1, 2]),
                node(Some(0), 80, vec![3]),
                node(Some(0), 20, vec![]),
                node(Some(1), 80, vec![]),
            ],
            elapsed: Duration::ZERO,
        };
        let map = visible(
            &tree,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 500.0)),
            &[1, 2],
            4,
            &HashMap::new(),
            &[],
            Scale::Linear,
        );
        let a = map.iter().find(|t| t.id == Some(1)).unwrap();
        let b = map.iter().find(|t| t.id == Some(2)).unwrap();
        let child = map.iter().find(|t| t.id == Some(3)).unwrap();
        assert!((a.rect.area() / b.rect.area() - 4.0).abs() < 0.06);
        assert!(!a.rect.intersects(b.rect));
        assert!(a.rect.contains_rect(child.rect));
        assert_eq!(child.depth, 1);
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 500.0));
        let flat = visible(&tree, area, &[1, 2], 1, &HashMap::new(), &[], Scale::Linear);
        assert_eq!(flat.len(), 2);
        let deeper = visible(
            &tree,
            area,
            &[1, 2],
            1,
            &HashMap::from([(1, 1)]),
            &[],
            Scale::Linear,
        );
        assert_eq!(deeper.len(), 3);
        let shallower = visible(
            &tree,
            area,
            &[1, 2],
            4,
            &HashMap::from([(1, 0)]),
            &[],
            Scale::Linear,
        );
        assert_eq!(shallower.len(), 2);
        let mixed = visible(
            &tree,
            area,
            &[1, 2],
            1,
            &HashMap::new(),
            &[
                SpaceTile {
                    kind: SpaceKind::Free,
                    bytes: 80,
                },
                SpaceTile {
                    kind: SpaceKind::Unread,
                    bytes: 20,
                },
            ],
            Scale::Linear,
        );
        let file = mixed.iter().find(|t| t.id == Some(1)).unwrap();
        let free = mixed
            .iter()
            .find(|t| t.space == Some(SpaceKind::Free))
            .unwrap();
        let unread = mixed
            .iter()
            .find(|t| t.space == Some(SpaceKind::Unread))
            .unwrap();
        assert!(
            free.rect.height() > area.height() - 2. && unread.rect.height() > area.height() - 2.
        );
        assert!(!free.rect.intersects(unread.rect));
        assert!((file.rect.area() / free.rect.area() - 1.0).abs() < 0.04);
        assert!((file.rect.area() / unread.rect.area() - 4.0).abs() < 0.10);
    }

    #[test]
    fn expanding_one_branch_retains_all_unrelated_rectangles() {
        let tree = Tree {
            root: PathBuf::new(),
            nodes: vec![
                node(None, 100, vec![1, 2, 3]),
                node(Some(0), 45, vec![4, 5]),
                node(Some(0), 35, vec![6]),
                node(Some(0), 20, vec![]),
                node(Some(1), 25, vec![7]),
                node(Some(1), 20, vec![]),
                node(Some(2), 35, vec![]),
                node(Some(4), 25, vec![]),
            ],
            elapsed: Duration::ZERO,
        };
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 500.0));
        let roots = &[1, 2, 3];
        let flat = visible(&tree, area, roots, 1, &HashMap::new(), &[], Scale::Linear);
        let open = visible(
            &tree,
            area,
            roots,
            1,
            &HashMap::from([(1, 1)]),
            &[],
            Scale::Linear,
        );
        let deeper = visible(
            &tree,
            area,
            roots,
            1,
            &HashMap::from([(1, 1), (4, 2)]),
            &[],
            Scale::Linear,
        );
        let rect = |tiles: &[Tile], id| tiles.iter().find(|t| t.id == Some(id)).unwrap().rect;
        for id in roots {
            assert_eq!(rect(&flat, *id), rect(&open, *id));
            assert_eq!(rect(&flat, *id), rect(&deeper, *id));
        }
        assert!(rect(&open, 1).contains_rect(rect(&open, 4)));
        assert!(rect(&open, 1).contains_rect(rect(&open, 5)));
        assert_eq!(rect(&open, 5), rect(&deeper, 5));
        assert!(rect(&deeper, 4).contains_rect(rect(&deeper, 7)));
        assert!(!deeper.iter().any(|tile| tile.id == Some(6)));
    }

    #[test]
    fn radial_shares_respect_depth_space_and_incomplete_previews() {
        use std::f32::consts::TAU;
        let tree = Tree {
            root: PathBuf::new(),
            elapsed: Duration::ZERO,
            nodes: vec![
                node(None, 100, vec![1, 2]),
                node(Some(0), 75, vec![3]),
                node(Some(0), 25, vec![]),
                node(Some(1), 50, vec![]),
            ],
        };
        let area = Rect::from_min_max(pos2(0., 0.), pos2(800., 500.));
        let space = [
            SpaceTile {
                kind: SpaceKind::Free,
                bytes: 80,
            },
            SpaceTile {
                kind: SpaceKind::Unread,
                bytes: 20,
            },
        ];
        let tiles = radial(
            &tree,
            area,
            &[1, 2],
            1,
            &HashMap::from([(1, 1)]),
            &space,
            Scale::Linear,
        );
        let mut end = 0.;
        for t in tiles.iter().filter(|t| t.depth == 0) {
            let (a, b) = t.angles.unwrap();
            assert_eq!(a, end);
            assert!(((b - a) / TAU - t.bytes as f32 / 200.).abs() < 0.00001);
            end = b;
        }
        assert_eq!(end, TAU);
        let parent = tiles
            .iter()
            .find(|t| t.id == Some(1))
            .unwrap()
            .angles
            .unwrap();
        let children = tiles.iter().filter(|t| t.depth == 1).collect::<Vec<_>>();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].angles.unwrap().0, parent.0);
        assert_eq!(children[1].angles.unwrap().1, parent.1);
        assert_eq!(children[1].bytes, 25);
        assert_eq!(children[1].id, None);
        let filtered = radial(&tree, area, &[2], 3, &HashMap::new(), &[], Scale::Linear);
        assert_eq!(filtered[0].angles, Some((0., TAU)));
        assert!(radial(&tree, area, &[], 2, &HashMap::new(), &[], Scale::Linear).is_empty());
    }

    #[test]
    fn square_root_scale_increases_visibility_without_changing_bytes() {
        let tree = Tree {
            root: PathBuf::new(),
            elapsed: Duration::ZERO,
            nodes: vec![
                node(None, 1025 * 1024, vec![1, 2]),
                node(Some(0), 1024 * 1024, vec![]),
                node(Some(0), 1024, vec![]),
            ],
        };
        let area = Rect::from_min_max(pos2(0., 0.), pos2(900., 600.));
        for layout in [visible, radial] {
            let tiles = layout(
                &tree,
                area,
                &[1, 2],
                1,
                &HashMap::new(),
                &[],
                Scale::SquareRoot,
            );
            let small = tiles.iter().find(|t| t.id == Some(2)).unwrap();
            assert_eq!(small.bytes, 1024);
            assert_eq!(tiles.iter().map(|t| t.bytes).sum::<u64>(), 1025 * 1024);
            let fraction = small.angles.map_or_else(
                || small.rect.area() / area.area(),
                |(a, b)| (b - a) / std::f32::consts::TAU,
            );
            // sqrt(1024:1) = 32:1, allowing for the treemap border.
            assert!((fraction - 1.0 / 33.0).abs() < 0.002);
        }
    }
}
