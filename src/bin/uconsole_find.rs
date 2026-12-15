//! Print a discovered device path, replacing the `find_*.py` scripts.
//!
//! Usage: uconsole_find <backlight|framebuffer|drm_panel|power_key|internal_kb>

use std::process::ExitCode;

use uconsole_sleep::finder;

fn main() -> ExitCode {
    let which = std::env::args().nth(1).unwrap_or_default();
    let found = match which.as_str() {
        "backlight" => finder::find_backlight(),
        "framebuffer" => finder::find_framebuffer(),
        "drm_panel" => finder::find_drm_panel(),
        "power_key" => finder::find_power_key(),
        "internal_kb" => finder::find_internal_kb(finder::DEFAULT_KB_IDS),
        _ => {
            eprintln!(
                "usage: uconsole_find <backlight|framebuffer|drm_panel|power_key|internal_kb>"
            );
            return ExitCode::from(2);
        }
    };
    match found {
        Some(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        None => ExitCode::FAILURE,
    }
}
