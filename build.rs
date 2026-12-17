//! Build script: embeds the procedurally drawn app icon into the executable,
//! so Explorer and the taskbar show it even before the window opens.

#[path = "src/icon_raster.rs"]
mod icon_raster;

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=src/icon_raster.rs");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }

    let ico = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("sparkpc.ico");
    std::fs::write(&ico, ico_bytes(&[16, 24, 32, 48, 64, 128, 256])).unwrap();

    // rc.exe ships with the Windows SDK but is often not on PATH.
    if find_on_path("rc.exe").is_none() {
        if let Some(dir) = sdk_rc_dir() {
            let path = std::env::var("PATH").unwrap_or_default();
            std::env::set_var("PATH", format!("{};{path}", dir.display()));
        }
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico.to_str().unwrap());
    res.set("FileDescription", "SparkPC - Antivirus");
    res.set("ProductName", "SparkPC - Antivirus");
    res.set("OriginalFilename", "sparkpc-antivirus.exe");
    res.compile().unwrap();
}

/// A multi-size Windows icon (.ico) built from the procedural emblem:
/// uncompressed 32-bit BMP entries, the format every Windows version reads.
fn ico_bytes(sizes: &[usize]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());

    let mut entries = Vec::new();
    let mut data = Vec::new();
    let mut offset = 6 + 16 * sizes.len() as u32;
    for &size in sizes {
        let rgba = icon_raster::icon_rgba(size);
        let s = size as u32;
        let and_row = s.div_ceil(32) * 4;
        let and_len = and_row * s;

        let mut img = Vec::new();
        img.extend_from_slice(&40u32.to_le_bytes()); // header size
        img.extend_from_slice(&(s as i32).to_le_bytes()); // width
        img.extend_from_slice(&((s * 2) as i32).to_le_bytes()); // height: xor + and
        img.extend_from_slice(&1u16.to_le_bytes()); // planes
        img.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        img.extend_from_slice(&0u32.to_le_bytes()); // no compression
        img.extend_from_slice(&(s * s * 4 + and_len).to_le_bytes()); // image size
        img.extend_from_slice(&[0u8; 16]); // ppm, colours, important colours
        // Pixels, BGRA and bottom-up.
        for y in (0..size).rev() {
            for x in 0..size {
                let i = (y * size + x) * 4;
                img.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
            }
        }
        // AND mask: all opaque, the alpha channel does the shaping.
        img.extend(std::iter::repeat_n(0u8, and_len as usize));

        let dim = if size >= 256 { 0 } else { size as u8 };
        entries.extend_from_slice(&[dim, dim, 0, 0]);
        entries.extend_from_slice(&1u16.to_le_bytes()); // planes
        entries.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        entries.extend_from_slice(&(img.len() as u32).to_le_bytes());
        entries.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
        data.extend_from_slice(&img);
    }
    out.extend_from_slice(&entries);
    out.extend_from_slice(&data);
    out
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|dir| dir.join(name))
            .find(|p| p.is_file())
    })
}

/// Newest Windows SDK with a 64-bit rc.exe.
fn sdk_rc_dir() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(kits)
        .ok()?
        .flatten()
        .map(|e| e.path().join("x64"))
        .filter(|p| p.join("rc.exe").is_file())
        .collect();
    dirs.sort();
    dirs.pop()
}
