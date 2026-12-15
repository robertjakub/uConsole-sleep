//! Device discovery. Mirrors the `find_*.py` helpers.

use std::fs;
use std::path::PathBuf;

use crate::sysfs;

pub const BACKLIGHT: &str = "/sys/class/backlight/backlight@0";
pub const FRAMEBUFFER: &str = "/sys/class/graphics/fb0";
pub const DRM_ROOT: &str = "/sys/class/drm";
pub const USB_DEVICES: &str = "/sys/bus/usb/devices";
pub const INPUT_BY_PATH: &str = "/dev/input/by-path";

/// USB `vid:pid` pairs of the uConsole internal keyboard.
pub const DEFAULT_KB_IDS: &[&str] = &["1eaf:0024", "feed:0000", "1eaf:0003"];

/// Return the path if it exists.
fn existing(path: &str) -> Option<PathBuf> {
    let p = PathBuf::from(path);
    p.exists().then_some(p)
}

/// Sorted directory entries so results are deterministic.
fn sorted_entries(dir: &str) -> std::io::Result<Vec<PathBuf>> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    Ok(entries)
}

pub fn find_backlight() -> Option<PathBuf> {
    existing(BACKLIGHT)
}

pub fn find_framebuffer() -> Option<PathBuf> {
    existing(FRAMEBUFFER)
}

/// First DRM connector whose name contains "DSI".
pub fn find_drm_panel() -> Option<PathBuf> {
    sorted_entries(DRM_ROOT).ok()?.into_iter().find(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().contains("DSI"))
    })
}

/// Path under `/dev/input/by-path` for the AXP221 power button.
pub fn find_power_key() -> Option<PathBuf> {
    sorted_entries(INPUT_BY_PATH).ok()?.into_iter().find(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().contains("axp221-pek"))
    })
}

/// USB device directory whose `idVendor:idProduct` is one of `ids`.
pub fn find_internal_kb(ids: &[&str]) -> Option<PathBuf> {
    for dev in sorted_entries(USB_DEVICES).ok()? {
        let vendor = dev.join("idVendor");
        let product = dev.join("idProduct");
        if !(vendor.is_file() && product.is_file()) {
            continue;
        }
        let (Ok(vid), Ok(pid)) = (sysfs::read_trim(&vendor), sysfs::read_trim(&product)) else {
            continue;
        };
        if ids.contains(&format!("{vid}:{pid}").as_str()) {
            return Some(dev);
        }
    }
    None
}
