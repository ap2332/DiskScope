#[cfg(windows)]
mod mft;
use crate::i18n::tr;
use std::{
    collections::{HashMap, VecDeque},
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        Condvar, Mutex,
    },
    time::{Duration, Instant},
};

pub struct Progress {
    pub mft: AtomicBool,
    pub cancel: AtomicBool,
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub skipped: AtomicU64,
    pub errors: AtomicU64,
    pub logical_bytes: AtomicU64,
    pub pending_dirs: AtomicU64,
    preview: Option<Mutex<Option<Tree>>>,
}
impl Default for Progress {
    fn default() -> Self {
        Self::new()
    }
}

impl Progress {
    pub fn new() -> Self {
        Self {
            mft: false.into(),
            cancel: false.into(),
            files: 0.into(),
            dirs: 0.into(),
            skipped: 0.into(),
            errors: 0.into(),
            logical_bytes: 0.into(),
            pending_dirs: 1.into(),
            preview: None,
        }
    }

    pub fn with_preview() -> Self {
        Self {
            preview: Some(Mutex::new(None)),
            ..Self::new()
        }
    }

    pub fn take_preview(&self) -> Option<Tree> {
        self.preview.as_ref()?.try_lock().ok()?.take()
    }
}

pub struct Node {
    pub name: OsString,
    pub parent: Option<usize>,
    pub dir: bool,
    pub bytes: u64,
    pub children: Vec<usize>,
    pub read_errors: u64,
    pub pending: bool,
}
pub struct Tree {
    pub root: PathBuf,
    pub nodes: Vec<Node>,
    pub elapsed: Duration,
}
struct Work {
    queue: VecDeque<(usize, PathBuf)>,
    active: usize,
    last_preview: Option<Instant>,
    preview_bytes: HashMap<usize, u64>,
    nodes: Vec<Node>,
}

fn is_link(kind: fs::FileType, metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        kind.is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = metadata;
        kind.is_symlink()
    }
}

struct Listing {
    entries: Vec<(OsString, bool, u64)>,
    errors: u64,
    bytes: u64,
}

fn list(path: &Path, progress: &Progress) -> io::Result<Listing> {
    let metadata = fs::symlink_metadata(path)?;
    if is_link(metadata.file_type(), &metadata) {
        progress.skipped.fetch_add(1, Relaxed);
        return Ok(Listing {
            entries: Vec::new(),
            errors: 0,
            bytes: 0,
        });
    }
    let mut children = Vec::new();
    let (mut files, mut skipped, mut errors, mut bytes) = (0, 0, 0, 0u64);
    for entry in fs::read_dir(path)? {
        if progress.cancel.load(Relaxed) {
            break;
        }
        let Ok(entry) = entry else {
            errors += 1;
            continue;
        };
        let Ok(metadata) = entry.metadata() else {
            errors += 1;
            continue;
        };
        let kind = metadata.file_type();
        if is_link(kind, &metadata) || !(kind.is_dir() || kind.is_file()) {
            skipped += 1;
            continue;
        }
        let size = if kind.is_file() { metadata.len() } else { 0 };
        files += u64::from(kind.is_file());
        bytes = bytes.saturating_add(size);
        children.push((entry.file_name(), kind.is_dir(), size));
    }
    progress.files.fetch_add(files, Relaxed);
    progress.skipped.fetch_add(skipped, Relaxed);
    progress.errors.fetch_add(errors, Relaxed);
    progress.dirs.fetch_add(1, Relaxed);
    Ok(Listing {
        entries: children,
        errors,
        bytes,
    })
}

fn validate_root(root: &Path) -> io::Result<()> {
    use std::path::Component;
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, tr().invalid);
    if !root.is_absolute()
        || root
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::CurDir))
    {
        return Err(invalid());
    }
    #[cfg(windows)]
    {
        use std::path::Prefix;
        let allowed_drive = matches!(root.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)));
        let nonstandard = root.components().any(|part| match part {
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                name.ends_with(['.', ' ']) || name.contains([':', '*', '?', '\0'])
            }
            _ => false,
        });
        if !allowed_drive || nonstandard {
            return Err(invalid());
        }
    }
    let ancestors: Vec<_> = root.ancestors().collect();
    for ancestor in ancestors.into_iter().rev() {
        let metadata = fs::symlink_metadata(ancestor)?;
        if !metadata.is_dir() || is_link(metadata.file_type(), &metadata) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, tr().linked));
        }
    }
    Ok(())
}

pub struct Volume {
    pub total: u64,
    pub free: u64,
    pub available: u64,
    pub whole_drive: bool,
}

impl Volume {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }

    pub fn unaccounted(&self, logical_bytes: u64) -> Option<u64> {
        self.whole_drive.then_some(())?;
        self.used().checked_sub(logical_bytes)
    }
}

pub fn volume(root: &Path) -> io::Result<Volume> {
    validate_root(root)?;
    let stats = fs4::statvfs(root)?;
    let whole_drive =
        root.parent().is_none() && fs::canonicalize(root).is_ok_and(|path| path.parent().is_none());
    Ok(Volume {
        total: stats.total_space(),
        free: stats.free_space(),
        available: stats.available_space(),
        whole_drive,
    })
}

pub fn scan(root: PathBuf, threads: usize, progress: &Progress) -> io::Result<Tree> {
    let start = Instant::now();
    validate_root(&root)?;
    #[cfg(windows)]
    if root.parent().is_none() && !progress.cancel.load(Relaxed) {
        if let Some(nodes) = mft::scan(&root, progress) {
            progress.mft.store(true, Relaxed);
            return Ok(Tree {
                root,
                nodes,
                elapsed: start.elapsed(),
            });
        }
    }
    let first = list(&root, progress)?;
    let work = Mutex::new(Work {
        queue: VecDeque::new(),
        active: 0,
        last_preview: None,
        preview_bytes: HashMap::new(),
        nodes: vec![Node {
            name: root.as_os_str().to_owned(),
            parent: None,
            dir: true,
            bytes: 0,
            children: Vec::new(),
            read_errors: 0,
            pending: true,
        }],
    });
    let ready = Condvar::new();
    {
        let mut state = work.lock().unwrap();
        add(&mut state, 0, &root, first, progress);
        publish_preview(&mut state, &root, start, progress);
    }

    let worker_failed = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, 16) {
            scope.spawn(|| {
                let result = std::panic::catch_unwind(|| loop {
                    let Ok(mut state) = work.lock() else { break };
                    while state.queue.is_empty()
                        && state.active != 0
                        && !progress.cancel.load(Relaxed)
                        && !worker_failed.load(Relaxed)
                    {
                        let Ok(next) = ready.wait(state) else { return };
                        state = next;
                    }
                    if progress.cancel.load(Relaxed) || worker_failed.load(Relaxed) {
                        break;
                    }
                    let Some((id, path)) = state.queue.pop_front() else {
                        break;
                    };
                    state.active += 1;
                    drop(state);
                    let children = list(&path, progress);
                    let Ok(mut state) = work.lock() else { break };
                    state.active -= 1;
                    if let Ok(children) = children {
                        add(&mut state, id, &path, children, progress);
                    } else {
                        progress.errors.fetch_add(1, Relaxed);
                        progress.pending_dirs.fetch_sub(1, Relaxed);
                        state.nodes[id].read_errors = 1;
                        state.nodes[id].pending = false;
                    }
                    publish_preview(&mut state, &root, start, progress);
                    ready.notify_all();
                });
                if result.is_err() {
                    // Synchronize the failure flag with workers about to sleep.
                    let _state = work.lock().unwrap_or_else(|poison| poison.into_inner());
                    worker_failed.store(true, Relaxed);
                    ready.notify_all();
                }
            });
        }
    });
    if worker_failed.into_inner() {
        return Err(io::Error::other(tr().failed));
    }
    let mut nodes = work
        .into_inner()
        .map_err(|_| io::Error::other(tr().failed))?
        .nodes;

    for id in (1..nodes.len()).rev() {
        if progress.cancel.load(Relaxed) {
            break;
        }
        let parent = nodes[id].parent.unwrap();
        nodes[parent].bytes = nodes[parent].bytes.saturating_add(nodes[id].bytes);
        nodes[parent].read_errors = nodes[parent]
            .read_errors
            .saturating_add(nodes[id].read_errors);
    }
    Ok(Tree {
        root,
        nodes,
        elapsed: start.elapsed(),
    })
}

fn add(state: &mut Work, parent: usize, path: &Path, listing: Listing, progress: &Progress) {
    state.nodes[parent].pending = false;
    state.nodes[parent].read_errors = listing.errors;
    if progress.preview.is_some() && listing.bytes != 0 {
        let mut ancestor = Some(parent);
        while let Some(id) = ancestor {
            let bytes = state.preview_bytes.entry(id).or_default();
            *bytes = bytes.saturating_add(listing.bytes);
            ancestor = state.nodes[id].parent;
        }
    }
    let mut new_dirs = 0;
    let _ = progress
        .logical_bytes
        .fetch_update(Relaxed, Relaxed, |bytes| {
            Some(bytes.saturating_add(listing.bytes))
        });
    let start = state.nodes.len();
    for (name, dir, bytes) in listing.entries {
        let id = state.nodes.len();
        if dir {
            state.queue.push_back((id, path.join(&name)));
            new_dirs += 1;
        }
        state.nodes.push(Node {
            name,
            parent: Some(parent),
            dir,
            bytes,
            children: Vec::new(),
            read_errors: 0,
            pending: dir,
        });
    }
    progress.pending_dirs.fetch_add(new_dirs, Relaxed);
    progress.pending_dirs.fetch_sub(1, Relaxed);
    let end = state.nodes.len();
    state.nodes[parent].children.extend(start..end);
}

fn publish_preview(work: &mut Work, root: &Path, start: Instant, progress: &Progress) {
    let Some(preview) = &progress.preview else {
        return;
    };
    if work
        .last_preview
        .is_some_and(|last| last.elapsed() < Duration::from_millis(450))
    {
        return;
    }

    work.last_preview = Some(Instant::now());
    let Ok(mut slot) = preview.try_lock() else {
        return;
    };

    let mut nodes = Vec::new();
    let mut queue = VecDeque::from([(0usize, None)]);
    while let Some((source_id, parent)) = queue.pop_front() {
        let source = &work.nodes[source_id];
        let id = nodes.len();
        let bytes = if source.dir {
            work.preview_bytes.get(&source_id).copied().unwrap_or(0)
        } else {
            source.bytes
        };
        nodes.push(Node {
            name: source.name.clone(),
            parent,
            dir: source.dir,
            bytes,
            children: Vec::new(),
            pending: source.pending,
            read_errors: source.read_errors,
        });
        if let Some(parent) = parent {
            nodes[parent].children.push(id);
        }
        let limit = 16_384usize
            .saturating_sub(nodes.len() + queue.len())
            .min(if id == 0 { 2048 } else { 320 });
        if limit != 0 {
            let mut children: Vec<_> = source.children.to_vec();
            let key = |&child: &usize| {
                let row = &work.nodes[child];
                let bytes = if row.dir {
                    work.preview_bytes.get(&child).copied().unwrap_or(0)
                } else {
                    row.bytes
                };
                (std::cmp::Reverse(bytes), child)
            };
            if children.len() > limit {
                children.select_nth_unstable_by_key(limit, key);
                children.truncate(limit);
            }
            children.sort_unstable_by_key(key);
            queue.extend(children.into_iter().map(|child| (child, Some(id))));
        }
    }

    *slot = Some(Tree {
        root: root.to_owned(),
        nodes,
        elapsed: start.elapsed(),
    });
    work.last_preview = Some(Instant::now());
}
pub fn command(mut args: impl Iterator<Item = OsString>) -> i32 {
    let Some(root) = args.next() else {
        eprintln!("--scan PATH [THREADS]");
        return 2;
    };
    let count = args
        .next()
        .and_then(|value| value.to_str()?.parse().ok())
        .unwrap_or_else(workers);
    let progress = Progress::new();
    let tree = match scan(root.into(), count, &progress) {
        Ok(tree) => tree,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    println!(
        r#"{{"mft":{},"bytes":{},"files":{},"dirs":{},"skipped":{},"errors":{},"ms":{}}}"#,
        progress.mft.load(Relaxed),
        tree.nodes[0].bytes,
        progress.files.load(Relaxed),
        progress.dirs.load(Relaxed),
        progress.skipped.load(Relaxed),
        progress.errors.load(Relaxed),
        tree.elapsed.as_millis()
    );
    0
}

pub fn workers() -> usize {
    std::thread::available_parallelism()
        .map_or(2, |n| n.get())
        .clamp(1, 8)
}

#[cfg(test)]
mod space_tests {
    use super::*;

    #[test]
    fn whole_drive_gap_uses_total_free_and_never_wraps() {
        let volume = Volume {
            total: 1000,
            free: 400,
            available: 270,
            whole_drive: true,
        };
        assert_eq!(volume.used(), 600);
        assert_eq!(volume.unaccounted(450), Some(150));
        assert_eq!(volume.unaccounted(800), None);
        assert_eq!(
            Volume {
                whole_drive: false,
                ..volume
            }
            .unaccounted(19),
            None
        );
    }

    #[cfg(windows)]
    #[test]
    fn drive_and_folder_have_distinct_scope() {
        let folder = std::env::current_dir().unwrap();
        let root = folder.ancestors().last().unwrap();
        let drive = volume(root).unwrap();
        let subfolder = volume(&folder).unwrap();
        assert!(drive.whole_drive);
        assert!(!subfolder.whole_drive);
        assert_eq!(drive.total, subfolder.total);
        assert!(drive.available <= drive.free && drive.free <= drive.total);
    }

    #[test]
    fn parallel_scan_aggregates_directories_and_preserves_cancellation() {
        let root =
            std::env::temp_dir().join(format!("rustsizesniffer-scan-{}", std::process::id()));
        let deep = root.join("a").join("b");
        fs::create_dir_all(&deep).unwrap();
        fs::write(root.join("top"), b"root").unwrap();
        fs::write(deep.join("leaf"), b"child").unwrap();
        let progress = Progress::with_preview();
        let tree = scan(root.clone(), 4, &progress).unwrap();
        assert_eq!(tree.nodes[0].bytes, 9);
        assert_eq!(tree.nodes.iter().find(|n| n.name == "a").unwrap().bytes, 5);
        assert_eq!(progress.errors.load(Relaxed), 0);
        assert_eq!(progress.files.load(Relaxed), 2);
        assert_eq!(progress.pending_dirs.load(Relaxed), 0);

        let cancelled = Progress::new();
        cancelled.cancel.store(true, Relaxed);
        let partial = scan(root, 4, &cancelled).unwrap();
        assert_eq!(partial.nodes.len(), 1);
        assert_eq!(cancelled.files.load(Relaxed), 0);
    }

    #[cfg(windows)]
    #[test]
    fn scans_extended_local_paths_over_260_characters() {
        let temp = fs::canonicalize(std::env::temp_dir()).unwrap();
        let root = temp.join(format!("rustsizesniffer-long-{}", std::process::id()));
        let deep = (0..5).fold(root, |path, _| path.join("p".repeat(55)));
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("leaf.txt"), b"long").unwrap();
        assert!(deep.as_os_str().len() > 260);
        let result = scan(deep.clone(), 2, &Progress::new()).unwrap();
        assert_eq!(result.nodes[0].bytes, 4);
        let normal = deep.to_str().unwrap().strip_prefix(r"\\?\").unwrap();
        let result = scan(PathBuf::from(normal), 2, &Progress::new()).unwrap();
        assert_eq!(result.nodes[0].bytes, 4);
    }

    #[test]
    fn busy_preview_slot_throttles_retry() {
        let progress = Progress::with_preview();
        let preview = progress.preview.as_ref().unwrap();
        let guard = preview.lock().unwrap();
        let mut work = Work {
            queue: VecDeque::new(),
            active: 0,
            last_preview: None,
            preview_bytes: HashMap::new(),
            // With no tree, beginning a preview build would panic.
            nodes: Vec::new(),
        };
        let now = Instant::now();
        publish_preview(&mut work, Path::new("unused"), now, &progress);
        assert!(work.last_preview.is_some());
        drop(guard);
        publish_preview(&mut work, Path::new("unused"), now, &progress);
        assert!(progress.take_preview().is_none());
    }
}
