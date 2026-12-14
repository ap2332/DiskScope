//! Embed a PNG icon without an external resource compiler or runtime dependency.
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=assets/icons");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let (machine, relocation): (u16, u16) =
        match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
            "x86_64" => (0x8664, 3),
            "aarch64" => (0xaa64, 2),
            "x86" => (0x14c, 7),
            _ => return,
        };

    // PE tree: RT_ICON and RT_GROUP_ICON -> ordinal -> neutral language.
    let sizes = [16u16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let n = sizes.len();
    let group_dir = 48 + 8 * n;
    let langs = group_dir + 24;
    let entries = langs + 24 * (n + 1);
    let mut data = vec![0; entries + 16 * (n + 1)];
    let branch = 1u32 << 31;
    fn pair(data: &mut [u8], at: usize, a: u32, b: u32) {
        data[at..at + 4].copy_from_slice(&a.to_le_bytes());
        data[at + 4..at + 8].copy_from_slice(&b.to_le_bytes());
    }
    data[14] = 2;
    data[32 + 14] = n as u8;
    data[group_dir + 14] = 1;
    pair(&mut data, 16, 3, branch | 32);
    pair(&mut data, 24, 14, branch | group_dir as u32);
    let mut group = vec![0, 0, 1, 0, n as u8, 0];
    for (i, size) in sizes.into_iter().chain([0]).enumerate() {
        let lang = langs + 24 * i;
        let entry = entries + 16 * i;
        let group_icon = i == n;
        let (at, id) = if group_icon {
            (group_dir + 16, 1)
        } else {
            (48 + 8 * i, i as u16 + 1)
        };
        pair(&mut data, at, id as u32, branch | lang as u32);
        data[lang + 14] = 1;
        pair(&mut data, lang + 16, 0, entry as u32);
        let content = if group_icon {
            std::mem::take(&mut group)
        } else {
            let png = fs::read(format!("assets/icons/{size}.png")).unwrap();
            group.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
            group.extend((png.len() as u32).to_le_bytes());
            group.extend(id.to_le_bytes());
            png
        };
        let pos = data.len() as u32;
        pair(&mut data, entry, pos, content.len() as u32);
        data.extend(content);
        data.resize(data.len().next_multiple_of(4), 0);
    }
    let len = data.len() as u32;
    // One COFF section with image-relative references to its base.
    let mut obj = vec![0u8; 60];
    obj[..2].copy_from_slice(&machine.to_le_bytes());
    obj[2] = 1;
    obj[20..25].copy_from_slice(b".rsrc");
    for (at, v) in [
        (8, 60 + len + 10 * (n as u32 + 1)),
        (12, 1),
        (36, len),
        (40, 60),
        (44, 60 + len),
        (52, n as u32 + 1),
        (56, 0x40300040),
    ] {
        obj[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    obj.extend(data);
    for i in 0..=n {
        let offset = (entries + 16 * i) as u32;
        obj.extend(offset.to_le_bytes());
        obj.extend([0; 4]);
        obj.extend(relocation.to_le_bytes());
    }
    obj.extend(b".rsrc\0\0\0");
    obj.extend([0, 0, 0, 0, 1, 0, 0, 0, 3, 0, 4, 0, 0, 0]);
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icon.obj");
    fs::write(&path, obj).unwrap();
    println!(
        "cargo:rustc-link-arg-bin=rustsizesniffer={}",
        path.display()
    );
}
