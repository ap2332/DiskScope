use diskscope::i18n::tr;
mod chart;
mod sphere;
mod sunburst;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{atomic::Ordering::Relaxed, mpsc, Arc},
    time::Duration,
};

use crate::map::{self, SpaceKind, SpaceTile, Tile};
use crate::shell::{self, Target};
use diskscope::scan::{self, Progress, Tree, Volume};
use eframe::egui::{self, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind};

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
    Text(fn(&diskscope::i18n::Language) -> &'static str),
    Error(fn(&diskscope::i18n::Language) -> &'static str, String),
    Progress(
        fn(&diskscope::i18n::Language) -> &'static str,
        [u64; 4],
        Option<u128>,
    ),
}
impl Notice {
    fn render(&self, l: &diskscope::i18n::Language) -> String {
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
    Sphere,
}

pub struct DiskScope {
    root: PathBuf,
    job: Option<Job>,
    tree: Option<Tree>,
    current: usize,
    selected: Option<usize>,
    query: String,
    matches: Vec<usize>,
    notice: Notice,
    show_licenses: bool,
    view: View,
    globe: sphere::Globe,
    child_dirs: Vec<usize>,
    layers: usize,
    depth_overrides: HashMap<usize, usize>,
    context_tile: Option<(usize, usize)>,
    confirm_recycle: Option<Target>,
    recycling: Option<mpsc::Receiver<Result<(), String>>>,
    volume: Option<Volume>,
    show_free: bool,
    free_choice: Option<bool>,
    show_unknown: bool,
    layout: Option<(Rect, Vec<SpaceTile>, Vec<Tile>)>,
}

impl DiskScope {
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
            selected: None,
            query: String::new(),
            matches: Vec::new(),
            notice: Notice::Text(|l| l.welcome),
            show_licenses: false,
            view: View::Treemap,
            globe: Default::default(),
            child_dirs: Vec::new(),
            layers: 3,
            depth_overrides: HashMap::new(),
            context_tile: None,
            confirm_recycle: None,
            recycling: None,
            volume: None,
            show_free: false,
            free_choice: None,
            show_unknown: true,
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
        self.selected = None;
        self.query.clear();
        self.layout = None;
        self.matches.clear();
        self.job = Some(Job { progress, receiver });
        self.notice = started_notice;
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = self.job.as_ref() else { return };
        let p = &job.progress;
        let summary = [
            p.files.load(Relaxed),
            p.dirs.load(Relaxed),
            p.skipped.load(Relaxed),
            p.errors.load(Relaxed),
        ];
        let cancelled = p.cancel.load(Relaxed);
        let event = loop {
            match job.receiver.try_recv() {
                Ok(ScanEvent::Volume(volume)) => {
                    self.show_free = self
                        .free_choice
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
                    Notice::Progress(|l| l.complete, summary, Some(tree.elapsed.as_millis()));
                self.tree = Some(tree);
                self.job = None;
                self.refresh();
            }
            Ok(Ok(_)) => {
                self.notice = Notice::Progress(|l| l.cancelled, summary, None);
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
                    Notice::Progress(|l| l.cancelling, summary, None)
                } else {
                    Notice::Progress(|l| l.scanning, summary, None)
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
        self.layout = None;
        let Some(tree) = &self.tree else { return };
        self.child_dirs.clear();
        if self.job.is_none() {
            self.child_dirs.extend(
                tree.nodes[self.current]
                    .children
                    .iter()
                    .copied()
                    .filter(|&id| tree.nodes[id].dir),
            );
        }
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
            self.current = id;
            self.context_tile = None;
            self.depth_overrides.clear();
            self.selected = None;
            self.query.clear();
            self.refresh();
        }
    }

    fn scan_controls(&mut self, ui: &mut egui::Ui, owner: Option<isize>) {
        let enabled = self.job.is_none() && self.recycling.is_none();
        if ui
            .add_enabled(
                enabled,
                egui::Button::new(tr().choose).fill(Color32::from_gray(70)),
            )
            .clicked()
        {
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

    fn breadcrumbs(&mut self, ui: &mut egui::Ui) {
        let Some(tree) = &self.tree else { return };
        let mut path = Vec::new();
        let mut cursor = Some(self.current);
        while let Some(id) = cursor {
            path.push(id);
            cursor = tree.nodes[id].parent;
        }
        let mut destination = None;
        let current = Self::path_for(tree, self.current);
        let title = if self.current == 0 {
            tree.root
                .file_name()
                .unwrap_or(tree.root.as_os_str())
                .to_string_lossy()
        } else {
            tree.nodes[self.current].name.to_string_lossy()
        };
        ui.add_enabled_ui(self.job.is_none() && self.recycling.is_none(), |ui| {
            if ui
                .add_enabled(path.len() > 1, egui::Button::new(tr().up))
                .clicked()
            {
                destination = path.get(1).copied();
            }
            let chooser = egui::ComboBox::from_id_salt("folder-path")
                .selected_text(title)
                .width((ui.available_width() - 8.).max(60.))
                .truncate()
                .height(340.0)
                .show_ui(ui, |ui| {
                    ui.set_width(320.0);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        for &id in path.iter().rev() {
                            let full = Self::path_for(tree, id);
                            if ui
                                .selectable_label(id == self.current, full.to_string_lossy())
                                .clicked()
                            {
                                if id != self.current {
                                    destination = Some(id);
                                }
                                ui.close_menu();
                            }
                        }
                        if !self.child_dirs.is_empty() {
                            ui.separator();
                            let height = ui
                                .text_style_height(&egui::TextStyle::Button)
                                .max(ui.spacing().interact_size.y);
                            egui::ScrollArea::vertical().max_height(195.).show_rows(
                                ui,
                                height,
                                self.child_dirs.len(),
                                |ui, range| {
                                    for i in range {
                                        let id = self.child_dirs[i];
                                        let node = &tree.nodes[id];
                                        let name = format!(
                                            "›  {}  ·  {}",
                                            node.name.to_string_lossy(),
                                            bytes(node.bytes)
                                        );
                                        if ui
                                            .add(egui::Button::new(&name).frame(false).truncate())
                                            .on_hover_text(&name)
                                            .clicked()
                                        {
                                            destination = Some(id);
                                            ui.close_menu();
                                        }
                                    }
                                },
                            );
                        }
                    });
                })
                .response
                .on_hover_text(current.to_string_lossy());
            ui.ctx().accesskit_node_builder(chooser.id, |node| {
                node.set_label(current.to_string_lossy())
            });
        });
        if let Some(id) = destination {
            self.enter(id);
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.layers > 1, egui::Button::new(tr().less))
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
                .add_enabled(self.layers < 32, egui::Button::new(tr().more))
                .clicked()
            {
                self.set_layers(self.layers + 1);
            }
            ui.separator();
            if ui.checkbox(&mut self.show_free, tr().free).changed() {
                self.free_choice = Some(self.show_free);
            }
            ui.checkbox(&mut self.show_unknown, tr().unread);
            ui.separator();
            let filter = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(tr().filter)
                    .desired_width(110.0),
            );
            filter.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, tr().filter)
            });
            if filter.changed() {
                self.selected = None;
                self.refresh();
            }
            if !self.depth_overrides.is_empty() && ui.button(tr().reset).clicked() {
                self.depth_overrides.clear();
                self.layout = None;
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
        if self.current != 0 {
            return tiles;
        }
        if self.job.is_some() && self.query.is_empty() {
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
        if self.show_free && volume.available != 0 {
            tiles.push(SpaceTile {
                kind: SpaceKind::Free,
                bytes: volume.available,
            });
        }
        if self.show_unknown {
            if let Some(gap) = self.sizable_gap() {
                tiles.push(SpaceTile {
                    kind: SpaceKind::Unread,
                    bytes: gap,
                });
            }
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

impl eframe::App for DiskScope {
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
            egui::Window::new("Google Sans · Noto Sans · SIL OFL 1.1")
                .open(&mut self.show_licenses)
                .default_width(560.)
                .vscroll(true)
                .show(ctx, |ui| {
                    for (family, license) in [
                        ("Google Sans", include_str!("../fonts/GoogleSans-OFL.txt")),
                        (
                            "Noto Sans TC / SC / JP / KR",
                            include_str!("../fonts/notosanstc-OFL.txt"),
                        ),
                        (
                            "Noto Sans Arabic",
                            include_str!("../fonts/notosansarabic-OFL.txt"),
                        ),
                    ] {
                        ui.heading(family);
                        ui.label(license);
                    }
                });
        }

        egui::TopBottomPanel::bottom("disk-status").show(ctx, |ui| {
            ui.add_space(3.0);
            ui.label(RichText::new(self.notice.render(tr())).color(MUTED));
            ui.add_space(3.0);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let width = if self.tree.is_some() {
                    (ui.available_width() * 0.13).clamp(100.0, 195.0)
                        + ui.spacing().item_spacing.x * 3.
                        + ui.painter()
                            .layout_no_wrap(tr().up.into(), FontId::proportional(15.), TEXT)
                            .size()
                            .x
                        + 14.
                } else {
                    0.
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
                                            for lang in diskscope::i18n::LANGUAGES {
                                                if ui
                                                    .selectable_label(
                                                        lang.code == current.code,
                                                        lang.name,
                                                    )
                                                    .clicked()
                                                {
                                                    if let Err(error) =
                                                        diskscope::i18n::select(lang.code)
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
                                            ui.separator();
                                            if ui.button("Google Sans · OFL").clicked() {
                                                self.show_licenses = true;
                                                ui.close_menu();
                                            }
                                        });
                                    self.scan_controls(ui, owner);
                                    ui.separator();
                                    for (mode, label) in [
                                        (View::Treemap, tr().treemap),
                                        (View::Sunburst, tr().sunburst),
                                        (View::Sphere, tr().sphere),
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
                                                node.name.to_string_lossy(),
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
                self.breadcrumbs(ui);
            });
            self.chart(ui);
        });
    }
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

fn empty(ui: &mut egui::Ui, prompt: &str) {
    let (_, rect) = ui.allocate_space(ui.available_size());
    ui.painter().rect_filled(rect.shrink(3.0), 6.0, BASE);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        prompt,
        FontId::proportional(17.0),
        MUTED,
    );
}

fn bytes(value: u64) -> String {
    let mut size = value as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        if size < 1024.0 || unit == "EiB" {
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
    use diskscope::scan::Node;

    #[test]
    fn status_relabels_without_losing_counts() {
        let notice = Notice::Progress(|l| l.complete, [123, 45, 6, 7], Some(89));
        for lang in diskscope::i18n::LANGUAGES {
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
                assert!(fonts.has_glyphs(&id, "› · ↑ … <0.1% 0123456789 GiB"));
                for lang in diskscope::i18n::LANGUAGES {
                    for label in lang.labels() {
                        let missing: String = label
                            .chars()
                            .filter(|&c| !fonts.has_glyph(&id, c))
                            .collect();
                        assert!(missing.is_empty(), "{} {label} {missing}", lang.code);
                    }
                }
            });
        });
    }

    fn fixture() -> DiskScope {
        let mut app = DiskScope::with_root("fixture".into());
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
    fn path_choices_and_globe_drag_preserve_navigation() {
        let mut app = fixture();
        assert_eq!(app.child_dirs, vec![1, 2]);
        app.enter(1);
        assert_eq!(app.child_dirs, vec![3]);
        app.enter(0);
        app.view = View::Sphere;
        let ctx = egui::Context::default();
        let mut time = 0.0;
        let mut frame = |app: &mut DiskScope, events| {
            time += 0.06;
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
        frame(&mut app, vec![]);
        let center = app.layout.as_ref().unwrap().0.center();
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let end = center + egui::vec2(150., 40.);
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(center), button(center, true)],
        );
        frame(&mut app, vec![egui::Event::PointerMoved(end)]);
        frame(&mut app, vec![button(end, false)]);
        assert_eq!(app.selected, None);
        assert!(app.depth_overrides.is_empty());
        assert_eq!(app.current, 0);
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(center), button(center, true)],
        );
        frame(&mut app, vec![button(center, false)]);
        assert!(app.selected.is_some());
        assert_eq!(app.depth_overrides.len(), 1);
    }

    #[test]
    fn radial_clicks_expand_switch_branches_and_go_up() {
        let mut app = fixture();
        app.view = View::Sunburst;
        let ctx = egui::Context::default();
        let mut time = 0.0;
        let mut draw = |app: &mut DiskScope, events| {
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
        let mut click = |app: &mut DiskScope, pos| {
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
        let run = |app: &mut DiskScope, events| {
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
        let rect = |app: &DiskScope, id| {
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

        let click = |app: &mut DiskScope, pos| {
            let event = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            run(app, vec![egui::Event::PointerMoved(pos), event(true)]);
            run(app, vec![event(false)]);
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
