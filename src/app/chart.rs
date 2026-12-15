use super::*;

impl RustSizeSniffer {
    pub(super) fn chart(&mut self, ui: &mut egui::Ui) {
        if self.tree.is_none() {
            empty(
                ui,
                if self.job.is_some() || self.recycling.is_some() {
                    tr().scanning
                } else {
                    tr().welcome
                },
                self.show_admin_tip.then_some(tr().admin_tip),
            );
            return;
        };

        let (_, rect) = ui.allocate_space(ui.available_size());
        let canvas = rect.shrink(3.0);
        let painter = ui.painter_at(canvas);
        painter.rect_filled(canvas, 6.0, BASE);
        let extra = self.space_tiles();
        let area = canvas;
        self.resolve_click(ui, area, &extra);
        let Some(tree) = &self.tree else { return };
        if self
            .layout
            .as_ref()
            .is_none_or(|(last, old, _)| *last != area || old != &extra)
        {
            let layout = if self.view == View::Sunburst {
                map::radial
            } else {
                map::visible
            };
            let tiles = layout(
                tree,
                area,
                &self.matches,
                self.layers,
                &self.depth_overrides,
                &extra,
                self.scale,
            );
            self.layout = Some((area, extra, tiles));
        }
        let layout = self.layout.as_ref().unwrap();
        if let Some(zoom) = &self.transition {
            if !ui.input(|i| i.pointer.any_pressed())
                && zoom.paint(&painter, tree, self.current, self.view, self.layers, layout)
            {
                ui.ctx().request_repaint();
                return;
            }
            self.transition = None;
        }
        let (_, extra, tiles) = layout;

        if tiles.is_empty() {
            painter.text(
                area.center(),
                egui::Align2::CENTER_CENTER,
                tr().empty,
                FontId::proportional(15.0),
                MUTED,
            );
            return;
        }
        let pointer = ui.input(|input| input.pointer.hover_pos());

        let hit = ui.interact(area, ui.id().with("treemap"), Sense::click());

        let hovered = if self.view == View::Sunburst {
            let chart = sunburst::Chart::new(area, tiles, self.layers);
            let hovered = pointer.and_then(|pos| chart.hit(tiles, pos));
            let center = pointer.is_some_and(|pos| chart.in_hub(pos));
            chart.draw(&painter, tree, self.current, tiles, hovered, self.selected);
            if center && self.current != 0 && hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                hit.clone().on_hover_text(tr().up);
                if hit.clicked() {
                    if let Some(parent) = tree.nodes[self.current].parent {
                        self.enter(parent);
                    }
                    return;
                }
            }
            if let Some(i) = hovered {
                let tile = &tiles[i];
                if tile.id.is_none() {
                    let hint = match tile.space {
                        Some(SpaceKind::Free) => tr().free_tip,
                        Some(SpaceKind::Unread) => tr().gap_tip,
                        Some(SpaceKind::Scanned) => tr().scan_tip,
                        None => tr().other,
                    };
                    hit.clone().on_hover_text_at_pointer(format!(
                        "{}\n{}",
                        hint,
                        bytes(tile.bytes)
                    ));
                }
            }
            hovered
        } else {
            let hovered =
                pointer.and_then(|pos| tiles.iter().rposition(|tile| tile.rect.contains(pos)));
            let show_unread = extra.iter().any(|tile| tile.kind == SpaceKind::Unread);
            for (i, tile) in tiles.iter().enumerate() {
                draw_tile(
                    &painter,
                    tree,
                    tile,
                    show_unread,
                    hovered == Some(i),
                    self.selected,
                );
                if let Some(kind) = tile.space {
                    let (label, hint) = match kind {
                        SpaceKind::Scanned => (tr().scanned, tr().scan_tip),
                        SpaceKind::Free => (tr().free, tr().free_tip),
                        SpaceKind::Unread => (tr().estimated, tr().gap_tip),
                    };
                    let id = ui.id().with(("space-patch", kind as u8));
                    let name = format!("{label} · {}", bytes(tile.bytes));
                    let info = ui.interact(tile.rect, id, Sense::hover());
                    info.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &name)
                    });
                    info.on_hover_text(hint);
                }
            }
            hovered
        };
        if hit.secondary_clicked() && self.job.is_none() && self.recycling.is_none() {
            self.context_tile = hovered.and_then(|i| tiles[i].id.map(|id| (id, tiles[i].depth)));
        }
        if let Some((id, depth)) = self.context_tile {
            let node = &tree.nodes[id];
            {
                let mut inherited = self.layers - 1;
                let mut parent = node.parent.filter(|_| id != self.current);
                while let Some(ancestor) = parent {
                    if ancestor == self.current {
                        break;
                    }
                    if let Some(value) = self.depth_overrides.get(&ancestor) {
                        inherited = *value;
                        break;
                    }
                    parent = tree.nodes[ancestor].parent;
                }
                let limit = self
                    .depth_overrides
                    .get(&id)
                    .copied()
                    .unwrap_or(inherited)
                    .max(depth);
                let mut change = None;
                let mut reveal = false;
                let mut copy = false;
                let mut recycle = false;
                hit.context_menu(|ui| {
                    ui.label(node.name.to_string_lossy());
                    if ui.button(tr().reveal).clicked() {
                        reveal = true;
                        ui.close_menu();
                    }
                    if ui.button(tr().copy).clicked() {
                        copy = true;
                        ui.close_menu();
                    }
                    if ui.button(tr().recycle).clicked() {
                        recycle = true;
                        ui.close_menu();
                    }
                    if !node.dir {
                        return;
                    }
                    ui.separator();
                    if ui
                        .add_enabled(limit > depth, egui::Button::new(tr().local_less))
                        .clicked()
                    {
                        change = Some(Some(limit - 1));
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(
                            limit < 31 && !node.children.is_empty(),
                            egui::Button::new(tr().local_more),
                        )
                        .clicked()
                    {
                        change = Some(Some(limit + 1));
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(
                            self.depth_overrides.contains_key(&id),
                            egui::Button::new(tr().global),
                        )
                        .clicked()
                    {
                        change = Some(None);
                        ui.close_menu();
                    }
                });
                if reveal || copy || recycle {
                    let path = Self::path_for(tree, id);
                    if reveal {
                        if let Err(error) = shell::reveal(&path) {
                            self.notice = Notice::Error(|l| l.shell_error, error.to_string());
                        }
                    } else if copy {
                        ui.ctx().copy_text(path.to_string_lossy().into_owned());
                    } else {
                        match Target::inspect(path, node.dir) {
                            Ok(target) => self.confirm_recycle = Some(target),
                            Err(error) => {
                                self.notice = Notice::Error(|l| l.recycle_error, error.to_string())
                            }
                        }
                    }
                }
                if let Some(change) = change {
                    if let Some(limit) = change {
                        self.depth_overrides.insert(id, limit);
                    } else {
                        self.depth_overrides.remove(&id);
                    }
                    self.layout = None;
                    return;
                }
            }
        }

        let decision = hovered.and_then(|i| tiles[i].id);
        if let Some(id) = decision {
            let node = &tree.nodes[id];
            if hit.hovered() {
                let mut description =
                    format!("{}\n{}", node.name.to_string_lossy(), bytes(node.bytes));
                if self.show_space && node.pending {
                    description.push_str(&format!("\n{}", tr().unread));
                }
                if self.show_space && node.read_errors != 0 {
                    description.push_str(&format!("\n{} {}", tr().errors, node.read_errors));
                }
                if node.dir && self.job.is_none() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if self.view == View::Sunburst {
                    hit.clone().on_hover_text_at_pointer(description);
                } else if let Some(tile) = hovered.map(|index| &tiles[index]) {
                    ui.interact(
                        tile.rect,
                        ui.id().with(("treemap-tooltip", id)),
                        Sense::hover(),
                    )
                    .on_hover_text_at_pointer(description);
                }
            }
        }
        if hit.clicked() && self.job.is_none() && self.recycling.is_none() {
            // All tiles share a response, so egui's double-click count alone
            // cannot distinguish adjacent folders clicked in quick succession.
            let first = self.pending_click.take();
            self.selected = decision;
            if let Some(id) = decision.filter(|&id| tree.nodes[id].dir) {
                if first.is_some_and(|click| click.id == id) {
                    self.enter(id);
                } else {
                    let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
                    self.pending_click = Some(PendingClick {
                        id,
                        deadline: ui.input(|i| i.time) + delay,
                    });
                    ui.ctx()
                        .request_repaint_after(Duration::from_secs_f64(delay));
                }
            }
        }
    }

    // Keep the layout fixed through the second press, even if the button
    // is released just after the deadline. Discard clicks on obsolete layouts.
    fn resolve_click(&mut self, ui: &egui::Ui, area: Rect, extra: &[SpaceTile]) {
        let Some(click) = self.pending_click.take() else {
            return;
        };
        let Some((bounds, old, tiles)) = &self.layout else {
            return;
        };
        if *bounds != area || old != extra || self.job.is_some() || self.recycling.is_some() {
            return;
        }
        let (now, pressed, held, released, cancel) = ui.input(|i| {
            let p = &i.pointer;
            (
                i.time,
                p.primary_pressed(),
                p.primary_down(),
                p.primary_released(),
                !i.focused
                    || p.secondary_pressed()
                    || p.secondary_released()
                    || i.key_pressed(egui::Key::Escape),
            )
        });
        if cancel || (pressed && (now >= click.deadline || !ui.rect_contains_pointer(area))) {
            return;
        }
        if now < click.deadline || held || released {
            if now < click.deadline {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(click.deadline - now));
            }
            self.pending_click = Some(click);
            return;
        }
        let id = click.id;
        let Some(tile) = tiles.iter().find(|tile| tile.id == Some(id)) else {
            return;
        };
        let Some(tree) = &self.tree else { return };
        let path = Self::ancestors(tree, id);
        let previous = self.depth_overrides.len();
        self.depth_overrides.retain(|node, _| path.contains(node));
        let collapsed = self.depth_overrides.len() != previous;
        let can_expand = !tree.nodes[id].children.is_empty()
            && !tile.expanded
            && tile.depth < 31
            && (self.view == View::Sunburst
                || (tile.rect.width() > 24. && tile.rect.height() > 20.));
        if can_expand {
            self.depth_overrides.insert(id, tile.depth + 1);
        }
        if collapsed || can_expand {
            self.layout = None;
        }
    }
}

pub(super) fn draw_tile(
    painter: &egui::Painter,
    tree: &Tree,
    tile: &Tile,
    show_unread: bool,
    hovered: bool,
    selected: Option<usize>,
) {
    let node = tile.id.map(|id| &tree.nodes[id]);
    let dir = node.is_some_and(|node| node.dir);
    let color = if dir {
        const WARM: [(u8, u8, u8); 8] = [
            (234, 192, 148),
            (220, 171, 124),
            (204, 151, 106),
            (185, 132, 91),
            (165, 112, 77),
            (145, 95, 66),
            (125, 81, 58),
            (108, 69, 51),
        ];
        let (r, g, b) = WARM[tile.depth.min(WARM.len() - 1)];
        Color32::from_rgb(r, g, b)
    } else {
        Color32::from_rgb(60, 104, 147)
    };
    let (color, text_color) = match tile.space {
        Some(SpaceKind::Free) => (Color32::from_gray(184), BASE),
        Some(SpaceKind::Scanned) => (Color32::from_gray(76), TEXT),
        Some(SpaceKind::Unread) => (Color32::from_gray(54), TEXT),
        None if dir && tile.depth <= 4 => (color, BASE),
        None => (color, TEXT),
    };

    let outline = if hovered || (tile.id.is_some() && tile.id == selected) {
        ACCENT
    } else {
        BASE
    };
    painter.rect(
        tile.rect,
        1.0,
        color,
        Stroke::new(1.0, outline),
        StrokeKind::Inside,
    );
    if show_unread && node.is_some_and(|n| n.pending || n.read_errors > 0) {
        let band = Rect::from_min_max(
            tile.rect.min,
            egui::pos2(
                tile.rect.right(),
                (tile.rect.top() + 3.0).min(tile.rect.bottom()),
            ),
        );
        hatch(painter, band);
    }

    if tile.space == Some(SpaceKind::Unread) {
        hatch(painter, tile.rect);
    }

    if tile.rect.width() >= 23.0 && tile.rect.height() >= 11.0 {
        let name = match tile.space {
            Some(SpaceKind::Free) => tr().free.into(),
            Some(SpaceKind::Scanned) => tr().scanned.into(),
            Some(SpaceKind::Unread) => tr().estimated.into(),
            None => node.map_or_else(|| tr().other.into(), |n| n.name.to_string_lossy()),
        };
        let clip = painter.with_clip_rect(tile.rect.shrink(1.0));
        if tile.expanded {
            let height = 11.0;
            let at = tile.rect.left_top() + egui::vec2(2.0, 0.0);
            clip.text(
                at,
                egui::Align2::LEFT_TOP,
                format!("{name} · {}", bytes(tile.bytes)),
                FontId::proportional(height),
                text_color,
            );
        } else {
            let lines = tile.rect.height() >= 27.0;
            let font = FontId::proportional(
                if tile.rect.width() >= 105.0 && tile.rect.height() >= 45.0 {
                    13.0
                } else {
                    10.0
                },
            );
            let mut job = egui::text::LayoutJob::simple(
                name.into_owned(),
                font.clone(),
                text_color,
                tile.rect.width() - 4.0,
            );
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            let name = clip.layout_job(job);
            let size = lines.then(|| clip.layout_no_wrap(bytes(tile.bytes), font, text_color));
            let center = tile.rect.center();
            let size_height = size.as_ref().map_or(0.0, |v| v.size().y);
            let top = center.y - (name.size().y + size_height) / 2.0;
            clip.galley(
                egui::pos2(center.x - name.size().x / 2.0, top),
                name.clone(),
                text_color,
            );
            if let Some(size) = size {
                clip.galley(
                    egui::pos2(center.x - size.size().x / 2.0, top + name.size().y),
                    size,
                    text_color,
                );
            }
        }
    }
}
