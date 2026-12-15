use rustsizesniffer::i18n::tr;
mod chart;
mod zoom;
use zoom::Zoom;
type Layout = (Rect, Vec<SpaceTile>, Vec<Tile>);
mod sunburst;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{atomic::Ordering::Relaxed, mpsc, Arc},
    time::Duration,
};

use crate::map::{self, SpaceKind, SpaceTile, Tile};
use crate::shell::{self, Target};
use eframe::egui::{self, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind};
use rustsizesniffer::scan::{self, Progress, Tree, Volume};

const BASE: Color32 = Color32::from_gray(22);
const PANEL: Color32 = Color32::from_gray(35);
const TEXT: Color32 = Color32::from_gray(244);
const MUTED: Color32 = Color32::from_gray(178);
const ACCENT: Color32 = Color32::from_gray(222);

enum ScanEvent {
    Volume(Option<Volume>),
    Complete(Result<Tree, String>),
}

struct Job {
    progress: Arc<Progress>,
    receiver: mpsc::Receiver<ScanEvent>,
}

enum Notice {
    Text(fn(&rustsizesniffer::i18n::Language) -> &'static str),
    Error(fn(&rustsizesniffer::i18n::Language) -> &'static str, String),
    Progress(
        fn(&rustsizesniffer::i18n::Language) -> &'static str,
        [u64; 4],
        Option<u128>,
    ),
}
impl Notice {
    fn render(&self, l: &rustsizesniffer::i18n::Language) -> String {
        match self {
            Self::Text(label) => label(l).into(),
            Self::Error(label, detail) => format!("{} · {detail}", label(l)),
            Self::Progress(label, [files, dirs, skipped, errors], ms) => {
                let mut text = format!(
                    "{}  ·  {} {files}  ·  {} {dirs}  ·  {} {skipped}  ·  {} {errors}",
                    label(l),
                    l.files,
                    l.folders,
                    l.skipped,
                    l.errors
                );
                if let Some(ms) = ms {
                    text.push_str(&format!("  ·  {ms} ms"));
                }
                text
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Treemap,
    Sunburst,
}

struct PendingClick {
    id: usize,
    deadline: f64,
}

pub struct RustSizeSniffer {
    root: PathBuf,
    job: Option<Job>,
    tree: Option<Tree>,
    current: usize,
    used_mft: bool,
    show_admin_tip: bool,
    transition: Option<Zoom>,
    logo: Option<egui::TextureHandle>,
    selected: Option<usize>,
    pending_click: Option<PendingClick>,
    query: String,
    filter_open: bool,
    focus_filter: bool,
    matches: Vec<usize>,
    notice: Notice,
    show_licenses: bool,
    view: View,
    scale: map::Scale,
    layers: usize,
    depth_overrides: HashMap<usize, usize>,
    context_tile: Option<(usize, usize)>,
    confirm_recycle: Option<Target>,
    recycling: Option<mpsc::Receiver<Result<(), String>>>,
    volume: Option<Volume>,
    show_space: bool,
    space_choice: Option<bool>,
    layout: Option<Layout>,
}

impl RustSizeSniffer {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Option<PathBuf>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = PANEL;
        visuals.window_fill = PANEL;
        visuals.override_text_color = Some(TEXT);
        visuals.selection.bg_fill = Color32::from_gray(85);
        visuals.widgets.inactive.bg_fill = Color32::from_gray(53);
        ctx.set_visuals(visuals);
        load_fonts(ctx);

        let root = initial.clone().unwrap_or_default();
        let mut app = Self::with_root(root);
        #[cfg(windows)]
        {
            app.show_admin_tip = initial.is_none() && !shell::running_as_admin();
        }
        if initial.is_some() {
            app.start(ctx, Notice::Text(|l| l.scanning));
        }
        app
    }

    fn with_root(root: PathBuf) -> Self {
        Self {
            root,
            job: None,
            tree: None,
            current: 0,
            used_mft: false,
            show_admin_tip: false,
            transition: None,
            logo: None,
            selected: None,
            pending_click: None,
            query: String::new(),
            filter_open: false,
            focus_filter: false,
            matches: Vec::new(),
            notice: Notice::Text(|l| l.welcome),
            show_licenses: false,
            view: View::Treemap,
            scale: map::Scale::Linear,
            layers: 3,
            depth_overrides: HashMap::new(),
            context_tile: None,
            confirm_recycle: None,
            recycling: None,
            volume: None,
            show_space: false,
            space_choice: None,
            layout: None,
        }
    }

    fn start(&mut self, ctx: &egui::Context, started_notice: Notice) {
        if self.job.is_some() || self.recycling.is_some() {
            return;
        }
        let root = self.root.clone();
        let (sender, receiver) = mpsc::channel();
        let progress = Arc::new(Progress::with_preview());
        let worker = Arc::clone(&progress);
        let repaint = ctx.clone();
        let thread = std::thread::Builder::new()
            .name("disk-scan".into())
            .spawn(move || {
                let _ = sender.send(ScanEvent::Volume(scan::volume(&root).ok()));
                repaint.request_repaint();
                let result =
                    scan::scan(root.clone(), scan::workers(), &worker).map_err(|e| e.to_string());
                if root.parent().is_none() && !worker.cancel.load(Relaxed) {
                    if let Ok(volume) = scan::volume(&root) {
                        let _ = sender.send(ScanEvent::Volume(Some(volume)));
                    }
                }
                let _ = sender.send(ScanEvent::Complete(result));
                repaint.request_repaint();
            });
        if let Err(error) = thread {
            self.notice = Notice::Error(|l| l.failed, error.to_string());
            return;
        }
        self.tree = None;
        self.volume = None;
        self.context_tile = None;
        self.depth_overrides.clear();
        self.current = 0;
        self.used_mft = false;
        self.transition = None;
        self.pending_click = None;
        self.selected = None;
        self.query.clear();
        self.filter_open = false;
        self.focus_filter = false;
        self.layout = None;
        self.matches.clear();
        self.show_admin_tip = false;
        self.job = Some(Job { progress, receiver });
        self.notice = started_notice;
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = self.job.as_ref() else { return };
        let p = &job.progress;
        let summary = || {
            [
                p.files.load(Relaxed),
                p.dirs.load(Relaxed),
                p.skipped.load(Relaxed),
                p.errors.load(Relaxed),
            ]
        };
        let cancelled = p.cancel.load(Relaxed);
        let event = loop {
            match job.receiver.try_recv() {
                Ok(ScanEvent::Volume(volume)) => {
                    self.show_space = self
                        .space_choice
                        .unwrap_or_else(|| volume.as_ref().is_some_and(|v| v.whole_drive));
                    self.volume = volume;
                }
                Ok(ScanEvent::Complete(result)) => break Ok(result),
                Err(error) => break Err(error),
            }
        };
        match event {
            Ok(Ok(tree)) if !cancelled => {
                self.notice =
                    Notice::Progress(|l| l.complete, summary(), Some(tree.elapsed.as_millis()));
                self.used_mft = p.mft.load(Relaxed);
                self.tree = Some(tree);
                self.job = None;
                self.refresh();
            }
            Ok(Ok(_)) => {
                self.notice = Notice::Progress(|l| l.cancelled, summary(), None);
                self.job = None;
                self.tree = None;
            }
            Ok(Err(error)) => {
                self.notice = Notice::Error(|l| l.failed, error.to_string());
                self.job = None;
                self.tree = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.notice = Notice::Text(|l| l.failed);
                self.job = None;
                self.tree = None;
            }
            Err(mpsc::TryRecvError::Empty) => {
                self.notice = if cancelled {
                    Notice::Progress(|l| l.cancelling, summary(), None)
                } else {
                    Notice::Progress(|l| l.scanning, summary(), None)
                };
                if let Some(tree) = p.take_preview() {
                    self.tree = Some(tree);
                    self.refresh();
                }
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
    }

    fn refresh(&mut self) {
        self.pending_click = None;
        self.layout = None;
        let Some(tree) = &self.tree else { return };
        let query = self.query.to_lowercase();
        self.matches = tree.nodes[self.current]
            .children
            .iter()
            .copied()
            .filter(|&id| {
                query.is_empty()
                    || tree.nodes[id]
                        .name
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&query)
            })
            .collect();
    }

    fn enter(&mut self, id: usize) {
        if self.job.is_some() || self.recycling.is_some() {
            return;
        }
        let Some(node) = self.tree.as_ref().and_then(|tree| tree.nodes.get(id)) else {
            return;
        };
        self.selected = Some(id);
        if node.dir {
            if self.current != id {
                let up = Self::ancestors(self.tree.as_ref().unwrap(), self.current).contains(&id);
                self.transition = self
                    .layout
                    .take()
                    .map(|layout| Zoom::new(self.current, up, self.view, self.layers, layout));
            }
            self.current = id;
            self.context_tile = None;
            self.depth_overrides.clear();
            self.selected = None;
            self.query.clear();
            self.filter_open = false;
            self.focus_filter = false;
            self.refresh();
        }
    }

    fn scan_controls(&mut self, ui: &mut egui::Ui, owner: Option<isize>) {
        let enabled = self.job.is_none() && self.recycling.is_none();
        let choose = if enabled && self.tree.is_none() {
            iridescent_button(ui, tr().choose)
        } else {
            ui.add_enabled(
                enabled,
                egui::Button::new(tr().choose).fill(Color32::from_gray(70)),
            )
        };
        if choose.clicked() {
            match shell::choose_folder(owner) {
                Ok(Some(path)) => {
                    self.root = path;
                    self.start(ui.ctx(), Notice::Text(|l| l.scanning));
                }
                Ok(None) => {}
                Err(error) => self.notice = Notice::Error(|l| l.shell_error, error.to_string()),
            }
        }
        if let Some(job) = &self.job {
            ui.spinner();
            if ui
                .add_enabled(
                    !job.progress.cancel.load(Relaxed),
                    egui::Button::new(tr().cancel),
                )
                .clicked()
            {
                job.progress.cancel.store(true, Relaxed);
            }
        }
    }

    fn ancestors(tree: &Tree, current: usize) -> Vec<usize> {
        let mut path = Vec::new();
        let mut cursor = Some(current);
        while let Some(id) = cursor {
            path.push(id);
            cursor = tree.nodes[id].parent;
        }
        path.reverse();
        path
    }
    fn folder_label(tree: &Tree, id: usize) -> String {
        if id == 0 && tree.root.file_name().is_none() {
            return tree.root.to_string_lossy().into_owned();
        }
        let name = if id == 0 {
            tree.root.file_name().unwrap_or_default()
        } else {
            tree.nodes[id].name.as_os_str()
        };
        format!("\\{}", name.to_string_lossy())
    }
    fn path_width(toolbar: f32, content: f32, allowance: f32) -> f32 {
        // The cap is relative to the v0.11 path field, not to the whole toolbar.
        let previous = ((toolbar - 1120.) * 0.28 + 140.).clamp(105., 360.);
        content.min((previous + allowance).max(60.) * 0.60)
    }

    fn breadcrumbs(&mut self, ui: &mut egui::Ui, field_width: f32) {
        let Some(tree) = &self.tree else { return };
        let path = Self::ancestors(tree, self.current);
        let mut destination = None;
        let current = Self::path_for(tree, self.current);
        let title = Self::folder_label(tree, self.current);
        ui.add_enabled_ui(self.job.is_none() && self.recycling.is_none(), |ui| {
            if ui
                .add_enabled(path.len() > 1, egui::Button::new(tr().root))
                .clicked()
            {
                destination = Some(0);
            }
            if ui
                .add_enabled(path.len() > 1, egui::Button::new(tr().up))
                .clicked()
            {
                destination = tree.nodes[self.current].parent;
            }
            // ComboBox::width is a minimum. Bound the child UI as well so
            // long labels truncate without changing the popup width.
            let chooser = ui
                .allocate_ui_with_layout(
                    egui::vec2(field_width, ui.spacing().interact_size.y),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        egui::ComboBox::from_id_salt("folder-path")
                            .selected_text(title)
                            .width(field_width)
                            .truncate()
                            .height(340.0)
                            .show_ui(ui, |ui| {
                                ui.set_width(
                                    (ui.ctx().screen_rect().width() * 0.32).clamp(340., 620.),
                                );
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                                for &id in &path {
                                    let row = ui
                                        .push_id(id, |ui| {
                                            ui.selectable_label(
                                                id == self.current,
                                                Self::folder_label(tree, id),
                                            )
                                        })
                                        .inner;
                                    if row
                                        .on_hover_text_at_pointer(
                                            Self::path_for(tree, id).to_string_lossy(),
                                        )
                                        .clicked()
                                    {
                                        if id != self.current {
                                            destination = Some(id);
                                        }
                                        ui.memory_mut(|memory| memory.close_popup());
                                    }
                                }
                            })
                            .response
                            .on_hover_text(current.to_string_lossy())
                    },
                )
                .inner;
            ui.ctx().accesskit_node_builder(chooser.id, |node| {
                node.set_label(current.to_string_lossy())
            });
        });
        if let Some(id) = destination {
            ui.memory_mut(|memory| memory.close_popup());
            self.enter(id);
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.layers > 1, egui::Button::new("-"))
                .on_hover_text(tr().less)
                .clicked()
            {
                self.set_layers(self.layers - 1);
            }

            let mut layers = self.layers;
            let depth_label = format!("{} {:02}", tr().depth, self.layers);
            let chooser = egui::ComboBox::from_id_salt("treemap-depth")
                .width(82.)
                .selected_text(&depth_label)
                .show_ui(ui, |ui| {
                    for level in 1..=32 {
                        ui.selectable_value(&mut layers, level, level.to_string());
                    }
                });
            ui.ctx()
                .accesskit_node_builder(chooser.response.id, |node| node.set_label(depth_label));
            if layers != self.layers {
                self.set_layers(layers);
            }

            if ui
                .add_enabled(self.layers < 32, egui::Button::new("+"))
                .on_hover_text(tr().more)
                .clicked()
            {
                self.set_layers(self.layers + 1);
            }
            ui.separator();
            if ui
                .selectable_label(self.scale == map::Scale::SquareRoot, tr().square_root)
                .clicked()
            {
                self.scale = match self.scale {
                    map::Scale::Linear => map::Scale::SquareRoot,
                    map::Scale::SquareRoot => map::Scale::Linear,
                };
                self.layout = None;
                self.context_tile = None;
            }
            ui.add_enabled_ui(self.query.is_empty(), |ui| {
                if ui.selectable_label(self.show_space, tr().space).clicked() {
                    self.show_space = !self.show_space;
                    self.space_choice = Some(self.show_space);
                }
            });
            ui.separator();
            self.filter_button(ui);
            if !self.depth_overrides.is_empty() && ui.button(tr().reset).clicked() {
                self.depth_overrides.clear();
                self.layout = None;
            }
        });
    }

    fn filter_button(&mut self, ui: &mut egui::Ui) {
        let empty = self.query.is_empty();
        let caption = if empty {
            tr().filter_short
        } else {
            &self.query
        };
        let response = ui.add_sized(
            [88., ui.spacing().interact_size.y],
            egui::Button::new(RichText::new(caption).color(if empty { MUTED } else { TEXT }))
                .truncate()
                .fill(BASE),
        );
        if response.on_hover_text(tr().filter).clicked() {
            self.filter_open = true;
            self.focus_filter = true;
        }
    }

    fn filter_row(&mut self, ui: &mut egui::Ui) {
        if !self.filter_open {
            return;
        }
        ui.horizontal(|ui| {
            let input = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .id_salt("full-filter")
                    .hint_text(tr().filter)
                    .desired_width((ui.available_width() - 36.).max(50.)),
            );
            input.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, tr().filter)
            });
            let clear = ui.button("×").clicked();
            if clear {
                self.query.clear();
            }
            if input.changed() || clear {
                self.selected = None;
                self.context_tile = None;
                self.refresh();
            }
            if self.focus_filter || clear {
                input.request_focus();
                self.focus_filter = false;
            } else if input.lost_focus()
                || input.clicked_elsewhere()
                || ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                self.filter_open = false;
                input.surrender_focus();
                ui.ctx().request_repaint();
            }
        });
    }

    fn set_layers(&mut self, layers: usize) {
        if self.layers != layers {
            self.depth_overrides.clear();
            self.context_tile = None;
        }
        self.layers = layers;
        self.layout = None;
    }

    fn path_for(tree: &Tree, id: usize) -> PathBuf {
        let mut stack = Vec::new();
        let mut item = id;
        while let Some(parent) = tree.nodes[item].parent {
            stack.push(&tree.nodes[item].name);
            item = parent;
        }
        let mut path = tree.root.clone();
        path.extend(stack.into_iter().rev());
        path
    }

    fn confirmation(&mut self, ctx: &egui::Context, owner: Option<isize>) {
        if let Some(rx) = &self.recycling {
            match rx.try_recv() {
                Ok(Ok(())) => {
                    self.recycling = None;
                    if let Some(tree) = &self.tree {
                        self.root = tree.root.clone();
                    }
                    self.start(ctx, Notice::Text(|l| l.rescan));
                }
                Ok(Err(error)) => {
                    self.recycling = None;
                    self.notice = Notice::Error(|l| l.recycle_error, error.to_string());
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.recycling = None;
                    self.notice = Notice::Text(|l| l.unknown);
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(150))
                }
            }
        }

        let Some(target) = &self.confirm_recycle else {
            return;
        };
        let mut accept = false;
        let mut cancel = false;
        egui::Modal::new(egui::Id::new("confirm-recycle")).show(ctx, |ui| {
            ui.set_width(450.0);
            ui.heading(tr().confirm);
            ui.label(target.path.to_string_lossy());
            if target.directory {
                ui.label(tr().warning);
            }
            ui.horizontal(|ui| {
                if ui.button(tr().cancel).clicked() {
                    cancel = true;
                }
                if ui.button(tr().recycle).clicked() {
                    accept = true;
                }
            });
        });
        if cancel {
            self.confirm_recycle = None;
        }
        if accept {
            if let Some(target) = self.confirm_recycle.take() {
                let (tx, rx) = mpsc::channel();
                let repaint = ctx.clone();
                if let Err(error) = std::thread::Builder::new()
                    .name("shell-recycle".into())
                    .spawn(move || {
                        let _ = tx.send(target.recycle(owner));
                        repaint.request_repaint();
                    })
                {
                    self.notice = Notice::Error(|l| l.recycle_error, error.to_string());
                    return;
                }
                self.recycling = Some(rx);
                self.notice = Notice::Text(|l| l.recycling);
            }
        }
    }

    fn sizable_gap(&self) -> Option<u64> {
        let volume = self.volume.as_ref()?;
        let minimum = (volume.total / 1000).max(16 * 1024 * 1024);
        volume
            .unaccounted(self.observed_bytes())
            .filter(|&gap| gap >= minimum)
    }

    fn space_tiles(&self) -> Vec<SpaceTile> {
        let mut tiles = Vec::new();
        if self.current != 0 || !self.query.is_empty() {
            return tiles;
        }
        if self.job.is_some() {
            if let Some(tree) = &self.tree {
                let represented = tree.nodes[0]
                    .children
                    .iter()
                    .map(|&id| tree.nodes[id].bytes)
                    .fold(0u64, u64::saturating_add);
                let bytes = self.observed_bytes().saturating_sub(represented);
                if bytes != 0 {
                    tiles.push(SpaceTile {
                        kind: SpaceKind::Scanned,
                        bytes,
                    });
                }
            }
        }
        let Some(volume) = self.volume.as_ref() else {
            return tiles;
        };
        if !self.show_space {
            return tiles;
        }
        if volume.available != 0 {
            tiles.push(SpaceTile {
                kind: SpaceKind::Free,
                bytes: volume.available,
            });
        }
        if let Some(gap) = self.sizable_gap() {
            tiles.push(SpaceTile {
                kind: SpaceKind::Unread,
                bytes: gap,
            });
        }
        tiles
    }

    fn observed_bytes(&self) -> u64 {
        self.job.as_ref().map_or_else(
            || self.tree.as_ref().map_or(0, |tree| tree.nodes[0].bytes),
            |job| job.progress.logical_bytes.load(Relaxed),
        )
    }
}

impl eframe::App for RustSizeSniffer {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.poll(ctx);
        #[cfg(windows)]
        let owner = {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            frame
                .window_handle()
                .ok()
                .and_then(|handle| match handle.as_raw() {
                    RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
                    _ => None,
                })
        };
        #[cfg(not(windows))]
        let owner = {
            let _ = frame;
            None
        };
        self.confirmation(ctx, owner);
        if self.show_licenses {
            egui::Window::new(tr().about)
                .id(egui::Id::new("about-window"))
                .open(&mut self.show_licenses)
                .default_width(560.)
                .vscroll(true)
                .show(ctx, |ui| {
                    // Rasterize once at the physical display resolution, including fractional DPI.
                    let dpi = ctx.pixels_per_point();
                    let width = (ui.available_width().clamp(1., 480.) * dpi).round().max(1.) as u32;
                    if self
                        .logo
                        .as_ref()
                        .is_none_or(|image| image.size()[0] != width as usize)
                    {
                        let png = image::load_from_memory(include_bytes!("../assets/logo.png"))
                            .expect("embedded logo");
                        let height = (width as f32 * 640. / 2070.).round().max(1.) as u32;
                        let rgba = png
                            .resize_exact(width, height, image::imageops::FilterType::Lanczos3)
                            .into_rgba8();
                        self.logo = Some(ctx.load_texture(
                            "brand",
                            egui::ColorImage::from_rgba_unmultiplied(
                                [width as usize, height as usize],
                                &rgba,
                            ),
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                    if let Some(image) = &self.logo {
                        ui.image((image.id(), image.size_vec2() / dpi));
                    }
                    ui.heading(concat!("RustSizeSniffer ", env!("CARGO_PKG_VERSION")));
                    if tr().code == "ar" {
                        ui.vertical_centered(|ui| {
                            for line in tr().about_description.lines() {
                                ui.label(line);
                            }
                        });
                    } else {
                        ui.label(tr().about_description);
                    }
                    ui.label(env!("CARGO_PKG_LICENSE"));
                    ui.hyperlink("https://github.com/ap2332/RustSizeSniffer");
                    ui.separator();
                    for (family, license) in [
                        (
                            "RustSizeSniffer · MIT-0",
                            include_str!("../LICENSE-mit-0.md"),
                        ),
                        ("RustSizeSniffer · 0BSD", include_str!("../LICENSE-0bsd.md")),
                        (tr().third_party, include_str!("../THIRD-PARTY-NOTICES.txt")),
                    ] {
                        ui.collapsing(family, |ui| {
                            ui.add(egui::Label::new(license).wrap().selectable(true));
                        });
                    }
                });
        }

        egui::TopBottomPanel::bottom("disk-status").show(ctx, |ui| {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr().about).clicked() {
                        self.show_licenses = true;
                    }
                    let mut notice = self.notice.render(tr());
                    if self.used_mft {
                        notice.push_str(" · NTFS MFT");
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(&notice).color(MUTED)).truncate(),
                            )
                            .on_hover_text(&notice);
                        },
                    );
                });
            });
            ui.add_space(3.0);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (field_width, width) = if let Some(tree) = &self.tree {
                    let font = egui::TextStyle::Button.resolve(ui.style());
                    let measure =
                        |s: String| ui.painter().layout_no_wrap(s, font.clone(), TEXT).size().x;
                    let spacing = ui.spacing();
                    let padding = 2. * spacing.button_padding.x;
                    let content = measure(Self::folder_label(tree, self.current))
                        + padding
                        + spacing.icon_spacing
                        + spacing.icon_width
                        + 2.;

                    let buttons =
                        measure(tr().up.into()) + measure(tr().root.into()) + 2. * padding;
                    // v0.11 reserved two 15-point labels plus 24 points of padding and four gaps.
                    // Subtract the rendered buttons, three gaps and the old 8-point trailing inset.
                    let old_labels: f32 = [tr().up, tr().root]
                        .iter()
                        .map(|s| {
                            ui.painter()
                                .layout_no_wrap((*s).into(), FontId::proportional(15.), TEXT)
                                .size()
                                .x
                        })
                        .sum();
                    let allowance = old_labels + 16. + spacing.item_spacing.x - buttons;
                    let field = Self::path_width(ui.available_width(), content, allowance);
                    (field, field + buttons + 3. * spacing.item_spacing.x + 2.)
                } else {
                    (0., 0.)
                };
                ui.allocate_ui(
                    egui::vec2(
                        (ui.available_width() - width).max(120.),
                        ui.spacing().interact_size.y,
                    ),
                    |ui| {
                        egui::ScrollArea::horizontal()
                            .auto_shrink([false, true])
                            .id_salt("treemap-actions")
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.;
                                    let current = tr();
                                    egui::ComboBox::from_id_salt("language")
                                        .width(75.)
                                        .selected_text(current.name)
                                        .height(420.0)
                                        .show_ui(ui, |ui| {
                                            for lang in rustsizesniffer::i18n::LANGUAGES {
                                                if ui
                                                    .selectable_label(
                                                        lang.code == current.code,
                                                        lang.name,
                                                    )
                                                    .clicked()
                                                {
                                                    if let Err(error) =
                                                        rustsizesniffer::i18n::select(lang.code)
                                                    {
                                                        self.notice = Notice::Error(
                                                            |l| l.save_error,
                                                            error.to_string(),
                                                        );
                                                    }
                                                    ui.ctx().send_viewport_cmd(
                                                        egui::ViewportCommand::Title(
                                                            tr().window_title(),
                                                        ),
                                                    );
                                                    ui.close_menu();
                                                }
                                            }
                                        });
                                    self.scan_controls(ui, owner);
                                    ui.separator();
                                    for (mode, label) in [
                                        (View::Treemap, tr().treemap),
                                        (View::Sunburst, tr().sunburst),
                                    ] {
                                        if ui
                                            .selectable_value(&mut self.view, mode, label)
                                            .changed()
                                        {
                                            self.context_tile = None;
                                            self.layout = None;
                                        }
                                    }
                                    ui.separator();
                                    self.controls(ui);

                                    if let Some(tree) = &self.tree {
                                        let node =
                                            &tree.nodes[self.selected.unwrap_or(self.current)];
                                        ui.separator();
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {}",
                                                if self.selected.is_none() {
                                                    Self::folder_label(tree, self.current)
                                                } else {
                                                    node.name.to_string_lossy().into_owned()
                                                },
                                                bytes(node.bytes)
                                            ))
                                            .strong(),
                                        )
                                        .on_hover_text(tr().hint);
                                        if self.job.is_some() {
                                            ui.label(RichText::new(tr().preview).color(MUTED));
                                        }
                                    }
                                });
                            });
                    },
                );
                self.breadcrumbs(ui, field_width);
            });
            self.filter_row(ui);
            self.chart(ui);
        });
    }
}

fn iridescent_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    // Insert the gradient behind a native button to preserve focus and accessibility.
    let background = ui.painter().add(egui::Shape::Noop);
    let response = ui.add(
        egui::Button::new(RichText::new(label).strong().color(BASE))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    );
    let r = response.rect;
    let mut mesh = egui::Mesh::default();
    let stops = [
        [255, 151, 153],
        [255, 202, 139],
        [249, 239, 151],
        [146, 239, 197],
        [136, 216, 255],
        [192, 176, 255],
        [255, 166, 225],
    ];
    let mut stripe = |x: f32, edge: f32, [red, green, blue]: [u8; 3]| {
        let color = Color32::from_rgb(red, green, blue)
            .lerp_to_gamma(Color32::WHITE, if response.hovered() { 0.23 } else { 0. });
        let k = mesh.vertices.len() as u32;
        mesh.colored_vertex(egui::pos2(x, r.top() + edge), color);
        mesh.colored_vertex(egui::pos2(x, r.bottom() - edge), color);
        if k > 0 {
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k, k - 1, k + 1);
        }
    };
    stripe(r.left(), 2., stops[0]);
    for (i, color) in stops.into_iter().enumerate() {
        let x = egui::lerp(
            (r.left() + 2.0)..=(r.right() - 2.0),
            i as f32 / (stops.len() - 1) as f32,
        );
        stripe(x, 0., color);
    }
    stripe(r.right(), 2., stops[stops.len() - 1]);
    ui.painter().set(background, egui::Shape::mesh(mesh));
    if response.has_focus() {
        ui.painter()
            .rect_stroke(r.expand(1.), 2., Stroke::new(1., TEXT), StrokeKind::Outside);
    }
    response
}
fn hatch(painter: &egui::Painter, rect: Rect) {
    if rect.width() < 3.0 {
        return;
    }
    let painter = painter.with_clip_rect(rect);
    let mut x = rect.left() - rect.height();
    while x < rect.right() {
        painter.line_segment(
            [
                egui::pos2(x, rect.bottom()),
                egui::pos2(x + rect.height(), rect.top()),
            ],
            Stroke::new(1.0, Color32::from_gray(101)),
        );
        x += 7.0;
    }
}

fn empty(ui: &mut egui::Ui, prompt: &str, tip: Option<&str>) {
    let (_, rect) = ui.allocate_space(ui.available_size());
    ui.painter().rect_filled(rect.shrink(3.0), 6.0, BASE);
    let mut center = rect.center();
    if let Some(tip) = tip {
        let mut job = egui::text::LayoutJob::simple(
            tip.into(),
            FontId::proportional(14.),
            Color32::from_gray(155),
            (rect.width() - 40.).clamp(1., 880.),
        );
        job.halign = egui::Align::Center;
        let galley = ui.painter().layout_job(job);
        center.y -= (galley.size().y + 12.) * 0.5;
        ui.painter()
            .galley(center + egui::vec2(0., 23.), galley, MUTED);
    }
    ui.painter().text(
        center,
        egui::Align2::CENTER_CENTER,
        prompt,
        FontId::proportional(17.0),
        MUTED,
    );
}

fn bytes(value: u64) -> String {
    let mut size = value as f64;
    for unit in ["B", "KB", "MB", "GB", "TB", "PB", "EB"] {
        if size < 1024.0 || unit == "EB" {
            if unit == "B" {
                return format!("{value} B");
            }
            return format!("{size:.1} {unit}");
        }
        size /= 1024.0;
    }
    unreachable!()
}

fn load_fonts(ctx: &egui::Context) {
    let system = std::env::var_os("SystemRoot").map(|root| PathBuf::from(root).join("Fonts"));
    ctx.set_fonts(font_definitions(system.as_deref()));
}

fn font_definitions(system: Option<&std::path::Path>) -> egui::FontDefinitions {
    use egui::FontFamily::{Monospace, Proportional};
    let mut defs = egui::FontDefinitions::default();
    defs.font_data.insert(
        "Google Sans".into(),
        egui::FontData::from_static(include_bytes!("../fonts/GoogleSans.ttf")).into(),
    );
    defs.families
        .entry(Proportional)
        .or_default()
        .insert(0, "Google Sans".into());
    // Windows fonts cover user filenames beyond the bundled UI vocabulary.
    if let Some(fonts) = system {
        for choices in [
            &["arial.ttf"][..],
            &["msjh.ttc", "mingliu.ttc"][..],
            &["msyh.ttc"][..],
            &["YuGothM.ttc", "meiryo.ttc"][..],
            &["malgun.ttf"][..],
        ] {
            for &name in choices {
                let Ok(data) = std::fs::read(fonts.join(name)) else {
                    continue;
                };
                defs.font_data
                    .insert(name.into(), egui::FontData::from_owned(data).into());
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                    defs.families.entry(family).or_default().push(name.into());
                }
                break;
            }
        }
    }
    // Offline fallback for Windows installations without optional language packs.
    let subsets: [(&str, &'static [u8]); 5] = [
        ("Noto Sans TC", include_bytes!("../fonts/notosanstc.ttf")),
        ("Noto Sans SC", include_bytes!("../fonts/notosanssc.ttf")),
        ("Noto Sans JP", include_bytes!("../fonts/notosansjp.ttf")),
        ("Noto Sans KR", include_bytes!("../fonts/notosanskr.ttf")),
        (
            "Noto Sans Arabic",
            include_bytes!("../fonts/notosansarabic.ttf"),
        ),
    ];
    for (name, data) in subsets {
        defs.font_data
            .insert(name.into(), egui::FontData::from_static(data).into());
        for family in [Proportional, Monospace] {
            defs.families.entry(family).or_default().push(name.into());
        }
    }
    defs
}

#[cfg(test)]
mod click_tests {
    use super::*;
    use rustsizesniffer::scan::Node;

    #[test]
    fn status_relabels_without_losing_counts() {
        let notice = Notice::Progress(|l| l.complete, [123, 45, 6, 7], Some(89));
        for lang in rustsizesniffer::i18n::LANGUAGES {
            let status = notice.render(lang);
            assert!(status.starts_with(lang.complete));
            assert!(status.contains(&format!("{} 123", lang.files)));
            assert!(status.ends_with("89 ms"));
        }
    }

    #[test]
    fn bundled_fonts_cover_all_languages_without_os_fonts() {
        let defs = font_definitions(None);
        assert_eq!(
            defs.families[&egui::FontFamily::Proportional][0],
            "Google Sans"
        );
        check_coverage(defs);
    }

    #[test]
    fn installed_fonts_cover_localized_text() {
        let system = std::env::var_os("SystemRoot").map(|root| PathBuf::from(root).join("Fonts"));
        check_coverage(font_definitions(system.as_deref()));
    }

    fn check_coverage(defs: egui::FontDefinitions) {
        let ctx = egui::Context::default();
        ctx.set_fonts(defs);
        let _ = ctx.run(Default::default(), |ctx| {
            ctx.fonts(|fonts| {
                let id = FontId::proportional(13.0);
                assert!(fonts.has_glyphs(&id, "› · ↑ … <0.1% 0123456789 GB"));
                for lang in rustsizesniffer::i18n::LANGUAGES {
                    for label in lang.labels() {
                        let missing: String = label
                            .lines()
                            .flat_map(str::chars)
                            .filter(|&c| !fonts.has_glyph(&id, c))
                            .collect();
                        assert!(missing.is_empty(), "{} {label} {missing}", lang.code);
                    }
                }
            });
        });
    }

    #[test]
    fn base_1024_and_navigation_direction() {
        assert_eq!(bytes(1024), "1.0 KB");
        assert_eq!(bytes(1 << 20), "1.0 MB");
        assert_eq!(bytes(1 << 30), "1.0 GB");
        let mut app = fixture();
        let ctx = egui::Context::default();
        let draw = |app: &mut RustSizeSniffer| {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.chart(ui));
            });
        };
        draw(&mut app);
        app.enter(1);
        assert!(!app.transition.as_ref().unwrap().up);
        draw(&mut app);
        app.enter(0);
        assert!(app.transition.as_ref().unwrap().up);
        draw(&mut app);
    }
    fn fixture() -> RustSizeSniffer {
        let mut app = RustSizeSniffer::with_root("fixture".into());
        assert_eq!(app.layers, 3);
        app.layers = 1;
        app.tree = Some(Tree {
            root: PathBuf::from("fixture"),
            nodes: [
                ("root", None, 100, vec![1, 2]),
                ("left", Some(0), 60, vec![3]),
                ("right", Some(0), 40, vec![4]),
                ("left child", Some(1), 60, vec![5]),
                ("right file", Some(2), 40, vec![]),
                ("deep file", Some(3), 60, vec![]),
            ]
            .into_iter()
            .map(|(name, parent, bytes, children)| Node {
                name: name.into(),
                parent,
                bytes,
                dir: !children.is_empty(),
                children,
                pending: false,
                read_errors: 0,
            })
            .collect(),
            elapsed: Duration::ZERO,
        });
        app.refresh();

        app
    }

    #[test]
    fn double_click_keeps_original_layout_until_release() {
        for view in [View::Treemap, View::Sunburst] {
            let mut app = fixture();
            app.view = view;
            let ctx = egui::Context::default();
            let draw = |app: &mut RustSizeSniffer, time: f64, event: Option<(egui::Pos2, bool)>| {
                let mut events = vec![];
                if let Some((pos, pressed)) = event {
                    events.push(egui::Event::PointerMoved(pos));
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(600., 550.),
                        )),
                        time: Some(time),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| app.chart(ui));
                    },
                );
            };
            draw(&mut app, 0., None);
            let layout = app.layout.as_ref().unwrap();
            let pos = |id| {
                if view == View::Sunburst {
                    layout.0.center() + egui::vec2(if id == 1 { 100. } else { -100. }, 0.)
                } else {
                    layout
                        .2
                        .iter()
                        .find(|tile| tile.id == Some(id))
                        .unwrap()
                        .rect
                        .center()
                }
            };
            let (left, right) = (pos(1), pos(2));
            draw(&mut app, 0.01, Some((left, true)));
            draw(&mut app, 0.04, Some((left, false)));
            draw(&mut app, 0.15, Some((right, true)));
            draw(&mut app, 0.17, Some((right, false)));
            assert_eq!(app.current, 0);
            assert_eq!(app.selected, Some(2));
            draw(&mut app, 0.40, None);
            assert!(app.depth_overrides.is_empty());
            draw(&mut app, 0.42, Some((right, true)));
            draw(&mut app, 0.5, None);
            assert!(app.depth_overrides.is_empty());
            draw(&mut app, 0.53, Some((right, false)));
            assert_eq!(app.current, 2);
            assert!(app.pending_click.is_none());
            assert!(app.transition.is_some());
            draw(&mut app, 0.9, None);
            assert!(app.depth_overrides.is_empty());
        }
    }

    #[test]
    fn second_row_filter_focus_typing_and_collapse() {
        let ctx = egui::Context::default();
        let mut app = fixture();
        let frame = |app: &mut RustSizeSniffer, events| {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        app.filter_button(ui);
                        app.filter_row(ui);
                    });
                },
            );
        };
        app.filter_open = true;
        app.focus_filter = true;
        frame(&mut app, vec![]);
        frame(&mut app, vec![egui::Event::Text("left".into())]);
        assert!(app.filter_open);
        assert_eq!(app.matches, vec![1]);
        frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(!app.filter_open);
        assert_eq!(app.query, "left");
        assert_eq!(app.matches, vec![1]);
    }

    #[test]
    fn filtering_suppresses_space_without_changing_preferences() {
        let mut app = fixture();
        app.show_space = true;

        app.volume = Some(Volume {
            total: 100_000_000,
            free: 20_000_000,
            available: 20_000_000,
            whole_drive: true,
        });
        let original = app.space_tiles();
        assert_eq!(original.len(), 2);
        for view in [View::Treemap, View::Sunburst] {
            app.view = view;
            for query in ["left", "missing"] {
                app.query = query.into();
                app.refresh();
                assert!(app.space_tiles().is_empty());
                assert_eq!(app.matches.len(), usize::from(query == "left"));
            }
            app.query.clear();
            app.refresh();
            assert_eq!(app.space_tiles(), original);
        }
        app.show_space = false;
        app.enter(1);
        app.enter(0);
        assert!(app.space_tiles().is_empty());
    }
    #[test]
    fn path_width_fits_short_names_and_caps_at_sixty_percent_of_old_field() {
        for (toolbar, old) in [(700., 105.), (1120., 140.), (1520., 252.), (1920., 360.)] {
            assert_eq!(RustSizeSniffer::path_width(toolbar, 52., 22.), 52.);
            assert!(
                (RustSizeSniffer::path_width(toolbar, 2000., 22.) - (old + 22.) * 0.60).abs()
                    < 0.001
            );
        }
        assert_eq!(RustSizeSniffer::path_width(1920., 120., 22.), 120.);
    }

    #[test]
    fn path_menu_only_shows_short_names_on_current_branch() {
        let mut app = fixture();
        app.enter(3);
        let tree = app.tree.as_ref().unwrap();
        let path = RustSizeSniffer::ancestors(tree, app.current);
        assert_eq!(path, vec![0, 1, 3]);
        assert_eq!(
            path.iter()
                .map(|&id| RustSizeSniffer::folder_label(tree, id))
                .collect::<Vec<_>>(),
            [r"\fixture", r"\left", r"\left child"]
        );
        app.enter(0);
        assert_eq!(
            RustSizeSniffer::ancestors(app.tree.as_ref().unwrap(), app.current),
            vec![0]
        );
    }

    #[test]
    fn radial_clicks_expand_switch_branches_and_go_up() {
        let mut app = fixture();
        app.view = View::Sunburst;
        let ctx = egui::Context::default();
        let mut time = 0.0;
        let mut draw = |app: &mut RustSizeSniffer, events| {
            time += 0.2;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600., 550.),
                )),
                events,
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.chart(ui));
            });
        };
        draw(&mut app, vec![]);
        let center = app.layout.as_ref().unwrap().0.center();
        let mut click = |app: &mut RustSizeSniffer, pos| {
            for pressed in [true, false] {
                draw(
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            pressed,
                            button: egui::PointerButton::Primary,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            draw(app, vec![]);
            draw(app, vec![]);
        };
        click(&mut app, center + egui::vec2(100., 0.));
        assert_eq!(app.depth_overrides, HashMap::from([(1, 1)]));
        click(&mut app, center - egui::vec2(100., 0.));
        assert_eq!(app.depth_overrides, HashMap::from([(2, 1)]));
        app.enter(2);
        click(&mut app, center);
        assert_eq!(app.current, 0);
        assert!(app.depth_overrides.is_empty());
    }
    #[test]
    fn single_click_expands_only_clicked_folder_in_the_chart() {
        let ctx = egui::Context::default();
        let mut app = fixture();
        let time = std::cell::Cell::new(0.0);
        let run = |app: &mut RustSizeSniffer, events| {
            time.set(time.get() + 0.2);
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 450.0),
                )),
                events,
                time: Some(time.get()),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.chart(ui));
            });
        };
        run(&mut app, vec![]);
        let rect = |app: &RustSizeSniffer, id| {
            app.layout
                .as_ref()
                .unwrap()
                .2
                .iter()
                .find(|tile| tile.id == Some(id))
                .unwrap()
                .rect
        };
        let left = rect(&app, 1);
        let right = rect(&app, 2);
        let pos = left.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        run(&mut app, vec![egui::Event::PointerMoved(pos), button(true)]);
        run(&mut app, vec![button(false)]);
        run(&mut app, vec![]);
        assert_eq!(app.selected, Some(1));
        assert!(app.depth_overrides.is_empty());
        run(&mut app, vec![]);
        assert_eq!(app.current, 0);
        assert_eq!(app.layers, 1);
        assert_eq!(app.depth_overrides, HashMap::from([(1, 1)]));
        assert_eq!(rect(&app, 1), left);
        assert_eq!(rect(&app, 2), right);
        assert!(left.contains_rect(rect(&app, 3)));
        assert!(!app
            .layout
            .as_ref()
            .unwrap()
            .2
            .iter()
            .any(|tile| tile.id == Some(4)));

        let click = |app: &mut RustSizeSniffer, pos| {
            let event = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            run(app, vec![egui::Event::PointerMoved(pos), event(true)]);
            run(app, vec![event(false)]);
            run(app, vec![]);
            run(app, vec![]);
        };
        let child_pos = rect(&app, 3).center();
        click(&mut app, child_pos);
        assert_eq!(app.depth_overrides, HashMap::from([(1, 1), (3, 2)]));
        assert!(rect(&app, 3).contains_rect(rect(&app, 5)));
        assert_eq!(rect(&app, 2), right);

        click(&mut app, right.center());
        assert_eq!(app.depth_overrides, HashMap::from([(2, 1)]));
        assert_eq!(rect(&app, 1), left);
        assert_eq!(rect(&app, 2), right);
        assert!(right.contains_rect(rect(&app, 4)));
        assert!(!app
            .layout
            .as_ref()
            .unwrap()
            .2
            .iter()
            .any(|tile| matches!(tile.id, Some(3 | 5))));
        app.set_layers(2);
        assert!(app.depth_overrides.is_empty());
        assert!(app.layout.is_none());
        app.depth_overrides.insert(1, 3);
        app.enter(2);
        assert_eq!(app.current, 2);
        assert_eq!(app.layers, 2);
        assert!(app.depth_overrides.is_empty());
        app.enter(0);
        assert_eq!(app.current, 0);
        assert!(app.depth_overrides.is_empty());
    }
}
