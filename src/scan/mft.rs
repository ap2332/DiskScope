//! Read-only NTFS 3.x fast path. Any unsupported layout or inconsistent
//! record discards the tentative index before the directory walker starts.
use super::*;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::ffi::OsStringExt;
use std::path::{Component, Prefix};

const MASK: u64 = (1 << 48) - 1;
pub(super) fn scan(root: &Path, p: &Progress) -> Option<Vec<Node>> {
    let Component::Prefix(prefix) = root.components().next()? else {
        return None;
    };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = prefix.kind() else {
        return None;
    };
    if !letter.is_ascii_alphabetic() || fs::canonicalize(root).ok()?.parent().is_some() {
        return None;
    }
    let mut volume = fs::File::open(format!(r"\\.\{}:", char::from(letter))).ok()?;
    read_index(&mut volume, root, p)
}

fn word(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}
fn dword(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}
fn quad(b: &[u8], i: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?))
}

// The update sequence array protects 512-byte strides against torn writes.
fn fixup(b: &mut [u8]) -> Option<()> {
    if b.get(..4)? != b"FILE" {
        return None;
    }
    let usa = word(b, 4)? as usize;
    let count = word(b, 6)? as usize;
    if count != b.len() / 512 + 1 || usa < 42 || usa + count * 2 > 510 {
        return None;
    }
    let stamp = word(b, usa)?;
    for i in 1..count {
        let end = i * 512;
        if word(b, end - 2)? != stamp {
            return None;
        }
        b.copy_within(usa + i * 2..usa + i * 2 + 2, end - 2);
    }
    Some(())
}

fn attributes(b: &[u8], mut visit: impl FnMut(u32, &[u8]) -> Option<()>) -> Option<()> {
    let mut rest = b.get(word(b, 20)? as usize..dword(b, 24)? as usize)?;
    loop {
        let kind = dword(rest, 0)?;
        if kind == u32::MAX {
            return Some(());
        }
        let size = dword(rest, 4)? as usize;
        if size < 24 || size % 8 != 0 {
            return None;
        }
        visit(kind, rest.get(..size)?)?;
        rest = &rest[size..];
    }
}

// Mapping pairs use unsigned lengths and signed relative cluster offsets.
fn runs(attr: &[u8], cluster: u64, limit: u64) -> Option<VecDeque<(u64, u64)>> {
    if attr[8] != 1 || word(attr, 12)? != 0 || word(attr, 32)? < 64 {
        return None;
    }
    let mut bytes = attr.get(word(attr, 32)? as usize..)?;
    let mut lcn = 0i64;
    let mut result = VecDeque::new();
    let mut vcn = quad(attr, 16)?;
    while *bytes.first()? != 0 {
        let n = (bytes[0] & 15) as usize;
        let m = (bytes[0] >> 4) as usize;
        if !(1..=8).contains(&n) || !(1..=8).contains(&m) {
            return None;
        }
        bytes = &bytes[1..];
        let mut len = [0; 8];
        len[..n].copy_from_slice(bytes.get(..n)?);
        let count = u64::from_le_bytes(len);
        let mut delta = if *bytes.get(n + m - 1)? & 128 != 0 {
            [255; 8]
        } else {
            [0; 8]
        };
        delta[..m].copy_from_slice(&bytes[n..n + m]);
        bytes = &bytes[n + m..];
        lcn = lcn.checked_add(i64::from_le_bytes(delta))?;
        if count == 0 || lcn <= 0 {
            return None;
        }
        let pos = (lcn as u64).checked_mul(cluster)?;
        let len = count.checked_mul(cluster)?;
        if pos.checked_add(len)? > limit {
            return None;
        }
        vcn = vcn.checked_add(count)?;
        result.push_back((pos, len));
    }
    (vcn == quad(attr, 24)?.checked_add(1)?).then_some(result)
}

fn read_index(
    disk: &mut (impl Read + Seek + Send),
    root: &Path,
    p: &Progress,
) -> Option<Vec<Node>> {
    let mut boot = [0; 4096];
    disk.read_exact(&mut boot).ok()?;
    if &boot[3..11] != b"NTFS    " {
        return None;
    }
    let sector = word(&boot, 11)? as u64;
    let cluster = sector * boot[13] as u64;
    if !matches!(sector, 512 | 1024 | 2048 | 4096) || !cluster.is_power_of_two() || cluster > 65536
    {
        return None;
    }
    let limit = quad(&boot, 40)?.checked_mul(sector)?;
    let start = quad(&boot, 48)?.checked_mul(cluster)?;
    let code = boot[64] as i8;
    let size = if code < 0 {
        1u64.checked_shl(code.unsigned_abs() as u32)?
    } else {
        cluster * code as u64
    };
    if !size.is_power_of_two()
        || !(sector..=65536).contains(&size)
        || start.checked_add(size)? > limit
    {
        return None;
    }
    let mut first = vec![0; size as usize];
    disk.seek(SeekFrom::Start(start)).ok()?;
    disk.read_exact(&mut first).ok()?;
    fixup(&mut first)?;
    let reference = (word(&first, 16)? as u64) << 48;
    let mut total = 0;
    let mut extents = std::collections::BTreeMap::new();
    attributes(&first, |kind, a| {
        if kind == 0x80 && a[9] == 0 && quad(a, 16)? == 0 {
            total = quad(a, 48)?;
            extents.insert(0, runs(a, cluster, limit)?);
        }
        Some(())
    })?;
    if total < size * 16
        || total > limit
        || total % size != 0
        || extents.get(&0)?.front()?.0 != start
    {
        return None;
    }
    let mut index = Index::default();
    // Cap reservations even if the volume reports an implausible record count.
    let capacity = (total / size).min(1 << 20) as usize;
    index.nodes.try_reserve(capacity).ok()?;
    index.parents.try_reserve(capacity).ok()?;
    index.nodes.push(node(root.as_os_str().to_owned(), true, 0));
    // The reader owns the volume cursor. At most one read can be in flight.
    std::thread::scope(|scope| {
        let (request, jobs) = std::sync::mpsc::channel::<(Option<u64>, Vec<u8>, usize, usize)>();
        let (reply, ready) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .spawn_scoped(scope, move || {
                for (pos, mut buf, begin, end) in jobs {
                    if let Some(at) = pos {
                        if disk.seek(SeekFrom::Start(at)).is_err() {
                            break;
                        }
                    }
                    if disk.read_exact(&mut buf[begin..end]).is_err() || reply.send(buf).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        const BLOCK: usize = 2 * 1024 * 1024;
        let mut spare = vec![0; BLOCK];
        let mut buffer = vec![0; BLOCK];
        let mut offset = 0;
        let mut carry = 0usize;
        while offset < total {
            let list = extents.remove(&offset)?;
            for (pos, len) in list {
                if offset == total {
                    break;
                }
                let mut left = len.min(total - offset);
                let end = carry + left.min((BLOCK - carry) as u64) as usize;
                request.send((Some(pos), buffer, carry, end)).ok()?;
                buffer = std::mem::take(&mut spare);
                while left != 0 {
                    if p.cancel.load(Relaxed) {
                        return None;
                    }
                    // A record can straddle non-contiguous runs on small clusters.
                    let chunk = left.min((buffer.len() - carry) as u64);
                    let end = carry + chunk as usize;
                    let filled = ready.recv().ok()?;
                    spare = std::mem::replace(&mut buffer, filled);
                    if left > chunk {
                        // A full block ends on a record boundary, even with a carried prefix.
                        request
                            .send((
                                None,
                                std::mem::take(&mut spare),
                                0,
                                (left - chunk).min(BLOCK as u64) as usize,
                            ))
                            .ok()?;
                    }
                    let first_id = offset / size;
                    offset += chunk;
                    for (i, record) in buffer[..end].chunks_exact_mut(size as usize).enumerate() {
                        let id = first_id + i as u64;
                        if record[..4] == [0; 4] && record.iter().all(|b| *b == 0) {
                            continue;
                        }
                        if &record[..4] != b"FILE" {
                            return None;
                        }
                        if word(record, 22)? & 1 == 0 {
                            continue;
                        }
                        fixup(record)?;
                        if id == 5 {
                            index.dirs.insert(((word(record, 16)? as u64) << 48) | 5, 0);
                        }
                        let base = quad(record, 32)?;
                        if base != 0 && base == reference {
                            attributes(record, |kind, a| {
                                if kind == 0x80 && a[9] == 0 {
                                    let at = quad(a, 16)?.checked_mul(cluster)?;
                                    if at >= offset
                                        && extents.insert(at, runs(a, cluster, limit)?).is_some()
                                    {
                                        return None;
                                    }
                                }
                                Some(())
                            })?;
                        } else if id >= 16 && (base == 0 || base & MASK >= 16) {
                            index.record(id, base, record)?;
                        }
                    }
                    carry = end % size as usize;
                    buffer.copy_within(end - carry..end, 0);
                    left -= chunk;
                }
            }
        }
        drop(request);
        index.finish(p)
    })
}

#[derive(Default)]
struct Entry {
    dir: bool,
    reparse: bool,
    bytes: Option<u64>,
    names: smallvec::SmallVec<[(u64, OsString); 1]>,
    has_base: bool,
    split: bool,
}
#[derive(Default)]
struct Index {
    nodes: Vec<Node>,
    parents: Vec<u64>,
    dirs: HashMap<u64, usize>,
    split: HashMap<u64, Entry>,
    skipped: u64,
}
fn node(name: OsString, dir: bool, bytes: u64) -> Node {
    Node {
        name,
        dir,
        bytes,
        parent: None,
        children: vec![],
        read_errors: 0,
        pending: false,
    }
}
fn value(a: &[u8]) -> Option<&[u8]> {
    if a[8] != 0 {
        return None;
    }
    a.get(word(a, 20)? as usize..)?
        .get(..dword(a, 16)? as usize)
}
impl Index {
    fn record(&mut self, id: u64, base: u64, record: &[u8]) -> Option<()> {
        let key = if base == 0 {
            id | ((word(record, 16)? as u64) << 48)
        } else {
            base
        };
        let mut e = Entry {
            dir: word(record, 22)? & 2 != 0,
            has_base: base == 0,
            ..Entry::default()
        };
        attributes(record, |kind, a| {
            match kind {
                0x10 => e.reparse |= dword(value(a)?, 32)? & 0x400 != 0,
                0x20 => e.split = true,
                0x30 => {
                    let name = value(a)?;
                    if *name.get(65)? == 2 {
                        return Some(());
                    } // DOS alias
                    let raw = name.get(66..66 + name[64] as usize * 2)?;
                    let mut units = [0u16; 255];
                    for (u, pair) in units.iter_mut().zip(raw.chunks_exact(2)) {
                        *u = u16::from_le_bytes([pair[0], pair[1]]);
                        if matches!(*u, 0 | 47 | 58 | 92) {
                            return None;
                        }
                    }
                    let text = &units[..raw.len() / 2];
                    if text.is_empty() || text == [46] || text == [46, 46] {
                        return None;
                    }
                    e.names.push((quad(name, 0)?, OsString::from_wide(text)));
                }
                0x80 if a[9] == 0 => {
                    if a[8] == 0 {
                        e.bytes = Some(value(a)?.len() as u64)
                    } else if a[8] == 1 && quad(a, 16)? == 0 {
                        e.bytes = Some(quad(a, 48)?)
                    }
                }
                0xc0 => e.reparse = true,
                _ => {}
            }
            Some(())
        })?;
        if base == 0 && !e.split {
            return self.add(key, e);
        }
        let existing = self.split.entry(key).or_default();
        if e.has_base {
            existing.has_base = true;
            existing.dir = e.dir;
        }
        existing.names.extend(e.names);
        existing.reparse |= e.reparse;
        existing.bytes = existing.bytes.or(e.bytes);
        Some(())
    }
    fn add(&mut self, key: u64, e: Entry) -> Option<()> {
        if e.reparse {
            self.skipped += 1;
            return Some(());
        }
        if key & MASK < 24 && e.names.is_empty() {
            return Some(());
        }
        if !e.has_base || e.names.is_empty() {
            return None;
        }
        for (parent, name) in e.names {
            if parent & MASK < 16 && parent & MASK != 5 {
                continue;
            }
            if e.dir && self.dirs.insert(key, self.nodes.len()).is_some() {
                return None;
            }
            self.nodes.push(node(
                name,
                e.dir,
                if e.dir { 0 } else { e.bytes.unwrap_or(0) },
            ));
            self.parents.push(parent);
        }
        Some(())
    }
    fn finish(mut self, p: &Progress) -> Option<Vec<Node>> {
        for (key, e) in std::mem::take(&mut self.split) {
            self.add(key, e)?;
        }
        if !self.dirs.values().any(|&v| v == 0) {
            return None;
        }

        let mut nodes = self.nodes;
        for (i, parent) in self.parents.into_iter().enumerate() {
            if let Some(&id) = self.dirs.get(&parent) {
                nodes[i + 1].parent = Some(id);
                nodes[id].children.push(i + 1);
            }
        }
        drop(self.dirs);
        // Sequence numbers prevent stale links to reused records. Only walk
        // from the root, excluding disconnected cycles and reparse subtrees.
        let mut order = vec![0];
        let mut files = 0usize;
        let mut i = 0;
        while i < order.len() {
            let n: &Node = &nodes[order[i]];
            if i % 8192 == 0 && p.cancel.load(Relaxed) {
                return None;
            }
            let mut bytes = 0u64;
            for &child in &n.children {
                if nodes[child].dir {
                    order.push(child);
                } else {
                    files += 1;
                    bytes = bytes.checked_add(nodes[child].bytes)?;
                }
            }
            nodes[order[i]].bytes = bytes;
            i += 1;
        }
        let dirs = order.len();
        if dirs + files == 1 && nodes.len() > 1 {
            return None;
        }
        for &id in order[1..].iter().rev() {
            let parent = nodes[id].parent?;
            nodes[parent].bytes = nodes[parent].bytes.checked_add(nodes[id].bytes)?;
        }
        p.dirs.store(dirs as u64, Relaxed);
        p.files.store(files as u64, Relaxed);
        p.skipped
            .store(self.skipped + (nodes.len() - dirs - files) as u64, Relaxed);
        p.logical_bytes.store(nodes[0].bytes, Relaxed);
        p.pending_dirs.store(0, Relaxed);
        Some(nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_runs_and_decodes_negative_deltas() {
        let mut a = [0u8; 80];
        a[8] = 1;
        a[32] = 64;
        a[24] = 2;
        a[64..71].copy_from_slice(&[0x11, 2, 6, 0x11, 1, 254, 0]);
        assert_eq!(runs(&a, 512, 4096).unwrap(), [(3072, 1024), (2048, 512)]);
        for tag in [1, 0x90, 0x19, 0xff, 0] {
            a[64] = tag;
            assert!(runs(&a, 512, 4096).is_none());
        }
    }
    #[test]
    fn torn_records_are_rejected() {
        let mut b = [0u8; 1024];
        b[..4].copy_from_slice(b"FILE");
        b[4] = 48;
        b[6] = 3;
        b[48] = 1;
        b[50] = 7;
        b[510] = 1;
        assert!(fixup(&mut b).is_none());
        b[510] = 1;
        b[1022] = 1;
        assert!(fixup(&mut b).is_some());
        assert_eq!(b[510], 7);
    }
    #[test]
    fn reverse_order_and_stale_parent() {
        let mut index = Index::default();
        index.nodes.push(node("root".into(), true, 0));
        index.dirs.insert(5, 0);
        for (key, parent, dir) in [(17, 18, false), (18, 5, true), (19, 18 + (1 << 48), false)] {
            index
                .add(
                    key,
                    Entry {
                        dir,
                        has_base: true,
                        bytes: Some(10),
                        names: smallvec::smallvec![(parent, "x".into())],
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        let p = Progress::new();
        let tree = index.finish(&p).unwrap();
        assert_eq!(tree[0].bytes, 10);
        assert_eq!(p.files.load(Relaxed), 1);
        assert_eq!(p.skipped.load(Relaxed), 1);
    }
    /// Optional mkntfs integration fixture from github.com/ColinFinck/ntfs/testdata/testfs1.
    #[test]
    #[ignore = "set NTFS_TEST_IMAGE to testdata/testfs1"]
    fn mkntfs_image() {
        let mut disk = fs::File::open(std::env::var_os("NTFS_TEST_IMAGE").unwrap()).unwrap();
        let p = Progress::new();
        let nodes = read_index(&mut disk, Path::new("C:\\"), &p).expect("valid NTFS volume");
        assert_eq!(p.files.load(Relaxed), 4);
        assert_eq!(p.dirs.load(Relaxed), 514);
        assert_eq!(nodes[0].bytes, 501010);
        assert!(nodes
            .iter()
            .any(|n| n.name == "sparse-file" && n.bytes == 500005));
    }
}
