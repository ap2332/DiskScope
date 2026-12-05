use super::*;

impl DiskScope {
    pub(super) fn chart(&mut self, ui: &mut egui::Ui) {
        let Some(tree) = &self.tree else {
            empty(
                ui,
                if self.job.is_some() || self.recycling.is_some() {
                    "正在讀取目錄…"
                } else {
                    "開始掃描以查看容量分布"
                },
            );
            return;
        };

        let (_, rect) = ui.allocate_space(ui.available_size());
        let canvas = rect.shrink(3.0);
        let painter = ui.painter_at(canvas);
        painter.rect_filled(canvas, 6.0, BASE);
        let extra = self.space_tiles();
        let area = canvas;
        if self
            .layout
            .as_ref()
            .is_none_or(|(last, old, _)| *last != area || old != &extra)
        {
            let tiles = map::visible(
                tree,
                area,
                &self.matches,
                self.layers,
                &self.depth_overrides,
                &extra,
            );
            self.layout = Some((area, extra, tiles));
        }
        let (_, extra, tiles) = self.layout.as_ref().unwrap();

        if tiles.is_empty() {
            painter.text(
                area.center(),
                egui::Align2::CENTER_CENTER,
                "這一層沒有可繪製的項目",
                FontId::proportional(15.0),
                MUTED,
            );
            return;
        }
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let hovered =
            pointer.and_then(|pos| tiles.iter().rposition(|tile| tile.rect.contains(pos)));
        let hit = ui.interact(area, ui.id().with("treemap"), Sense::click());
        for (i, tile) in tiles.iter().enumerate() {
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

            let outline = if hovered == Some(i) || (tile.id.is_some() && tile.id == self.selected) {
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
            if extra.iter().any(|tile| tile.kind == SpaceKind::Unread)
                && node.is_some_and(|n| n.pending || n.read_errors > 0)
            {
                let band = Rect::from_min_max(
                    tile.rect.min,
                    egui::pos2(
                        tile.rect.right(),
                        (tile.rect.top() + 3.0).min(tile.rect.bottom()),
                    ),
                );
                hatch(&painter, band);
            }

            if tile.space == Some(SpaceKind::Unread) {
                hatch(&painter, tile.rect);
            }

            if tile.rect.width() >= 23.0 && tile.rect.height() >= 11.0 {
                let name = match tile.space {
                    Some(SpaceKind::Free) => "磁碟可用空間".into(),
                    Some(SpaceKind::Scanned) => "已掃描（預覽未列出）".into(),
                    Some(SpaceKind::Unread) => "暫未讀取／無法讀取（估計）".into(),
                    None => node.map_or_else(|| "其餘項目".into(), |n| n.name.to_string_lossy()),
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
                    let size =
                        lines.then(|| clip.layout_no_wrap(bytes(tile.bytes), font, text_color));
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

            if let Some(kind) = tile.space {
                let (label, hint) = match kind {
                    SpaceKind::Scanned => (
                        "已掃描（預覽未列出）",
                        "已讀得的容量；掃描完成後可按資料夾瀏覽完整結果。",
                    ),
                    SpaceKind::Free => (
                        "磁碟可用空間",
                        "目前使用者可用的磁碟容量，由 Windows 回報。",
                    ),
                    SpaceKind::Unread => (
                        "暫未讀取／無法讀取（估計）",
                        "整碟已用容量減已讀檔案的邏輯大小。差額可能包含檔案系統開銷。",
                    ),
                };
                let id = ui.id().with(("space-patch", kind as u8));
                let name = format!("矩形圖 · {label} · {}", bytes(tile.bytes));
                let info = ui.interact(tile.rect, id, Sense::hover());
                info.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &name)
                });
                info.on_hover_text(hint);
            }
        }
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
                    if ui.button("在檔案總管中定位").clicked() {
                        reveal = true;
                        ui.close_menu();
                    }
                    if ui.button("複製完整路徑").clicked() {
                        copy = true;
                        ui.close_menu();
                    }
                    if ui.button("移至回收筒…").clicked() {
                        recycle = true;
                        ui.close_menu();
                    }
                    if !node.dir {
                        return;
                    }
                    ui.separator();
                    if ui
                        .add_enabled(limit > depth, egui::Button::new("此資料夾更淺一層"))
                        .clicked()
                    {
                        change = Some(Some(limit - 1));
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(
                            limit < 31 && !node.children.is_empty(),
                            egui::Button::new("此資料夾更深一層"),
                        )
                        .clicked()
                    {
                        change = Some(Some(limit + 1));
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(
                            self.depth_overrides.contains_key(&id),
                            egui::Button::new("跟隨全圖深度"),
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
                            self.notice = format!("無法開啟檔案總管：{error}");
                        }
                    } else if copy {
                        ui.ctx().copy_text(path.to_string_lossy().into_owned());
                    } else {
                        match Target::inspect(path, node.dir) {
                            Ok(target) => self.confirm_recycle = Some(target),
                            Err(error) => self.notice = format!("無法回收此項目：{error}"),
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
                if self.show_unknown && node.pending {
                    description.push_str("\n暫未讀取");
                }
                if self.show_unknown && node.read_errors != 0 {
                    description.push_str(&format!("\n無法讀取 {} 項", node.read_errors));
                }
                if node.dir && self.job.is_none() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if let Some(tile) = hovered.map(|index| &tiles[index]) {
                    ui.interact(
                        tile.rect,
                        ui.id().with(("treemap-tooltip", id)),
                        Sense::hover(),
                    )
                    .on_hover_text_at_pointer(description);
                }
            }
        }
        if self.job.is_none() && self.recycling.is_none() {
            if hit.double_clicked() {
                // The first click can change the tile under the pointer.
                if let Some(id) = self.selected.or(decision) {
                    self.enter(id);
                }
            } else if hit.clicked() {
                self.selected = decision;
                if let Some(tile) = hovered.map(|index| &tiles[index]) {
                    if let Some(id) = tile.id {
                        let folder = &tree.nodes[id];
                        if folder.dir {
                            // Keep the clicked folder and its ancestors so it stays visible.
                            let mut path = vec![id];
                            let mut ancestor = folder.parent;
                            while let Some(parent) = ancestor {
                                path.push(parent);
                                ancestor = tree.nodes[parent].parent;
                            }
                            let previous = self.depth_overrides.len();
                            self.depth_overrides.retain(|node, _| path.contains(node));
                            let collapsed = self.depth_overrides.len() != previous;
                            let can_expand = !folder.children.is_empty()
                                && !tile.expanded
                                && tile.depth < 31
                                && tile.rect.width() > 24.0
                                && tile.rect.height() > 20.0;
                            if can_expand {
                                self.depth_overrides.insert(id, tile.depth + 1);
                            }
                            if collapsed || can_expand {
                                self.layout = None;
                            }
                        }
                    }
                }
            }
        }
    }
}
