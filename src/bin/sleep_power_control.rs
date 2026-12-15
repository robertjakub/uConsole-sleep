//! Keeps the keyboard, CPU frequency and USB state in sync with the panel's
//! `bl_power` state. Port of `sleep_power_control.py`.

use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use uconsole_sleep::config::Config;
use uconsole_sleep::finder::{self, DEFAULT_KB_IDS};
use uconsole_sleep::inotify::Watcher;
use uconsole_sleep::sysfs;
use uconsole_sleep::BL_POWER_OFF;

const USB_DRIVER: &str = "/sys/bus/usb/drivers/usb";
const CPU_POLICY: &str = "/sys/devices/system/cpu/cpufreq/policy0";

struct Ctx {
    cfg: Config,
    kb_dir: PathBuf,
    kb_id: String,
    saving_min: String,
    saving_max: String,
    default_min: String,
    default_max: String,
}

impl Ctx {
    fn cpu(name: &str) -> PathBuf {
        Path::new(CPU_POLICY).join(name)
    }

    fn control_by_state(&self, on: bool) -> io::Result<()> {
        if on {
            if !self.cfg.disable_cpu_min_freq {
                sysfs::write(Self::cpu("scaling_max_freq"), &self.default_max)?;
                println!("cpu freq max: {}", self.default_max);
                sysfs::write(Self::cpu("scaling_min_freq"), &self.default_min)?;
                println!("cpu freq min: {}", self.default_min);
            }
            if !self.cfg.disable_power_off_kb {
                sysfs::write(Path::new(USB_DRIVER).join("bind"), &self.kb_id)?;
                println!("kb power state: bind");
            }
            sysfs::write(self.kb_dir.join("power/control"), "on")?;
        } else {
            sysfs::write(self.kb_dir.join("power/control"), "auto")?;
            if !self.cfg.disable_power_off_kb {
                sysfs::write(Path::new(USB_DRIVER).join("unbind"), &self.kb_id)?;
                println!("kb power state: unbind");
            }
            if !self.cfg.disable_cpu_min_freq {
                sysfs::write(Self::cpu("scaling_min_freq"), &self.saving_min)?;
                println!("cpu freq min: {}", self.saving_min);
                sysfs::write(Self::cpu("scaling_max_freq"), &self.saving_max)?;
                println!("cpu freq max: {}", self.saving_max);
            }
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let cfg = Config::from_env()?;

    let backlight = finder::find_backlight().ok_or("there's no matched backlight")?;
    let kb_dir = finder::find_internal_kb(DEFAULT_KB_IDS).ok_or("there's no matched kb")?;
    let kb_id = kb_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or("keyboard path has no name")?;

    // Keyboard must not auto-suspend, or its state changes would be lost.
    let autosuspend = kb_dir.join("power/autosuspend_delay_ms");
    sysfs::write(&autosuspend, "0")?;
    println!("{}/power/autosuspend_delay_ms = 0", kb_dir.display());

    let (saving_min, saving_max) = match cfg.saving_cpu_freq_mhz {
        None => {
            let min = sysfs::read_trim(Ctx::cpu("cpuinfo_min_freq"))?;
            (min.clone(), min)
        }
        Some((min, max)) => (format!("{min}000"), format!("{max}000")),
    };
    println!("saving_cpu_freq_min: {saving_min}");
    println!("saving_cpu_freq_max: {saving_max}");

    let default_min = sysfs::read_trim(Ctx::cpu("scaling_min_freq"))?;
    println!("default_cpu_freq_min: {default_min}");
    let default_max = sysfs::read_trim(Ctx::cpu("scaling_max_freq"))?;
    println!("default_cpu_freq_max: {default_max}");

    let ctx = Ctx {
        cfg,
        kb_dir,
        kb_id,
        saving_min,
        saving_max,
        default_min,
        default_max,
    };

    let bl_power = backlight.join("bl_power");
    let mut state = sysfs::read_trim(&bl_power)?;

    if let Err(e) = ctx.control_by_state(state != BL_POWER_OFF) {
        println!("Error occurred: {e}, on init. ignored");
    }

    let watcher = Watcher::modify(&bl_power)?;
    println!("Monitoring {} for changes...", bl_power.display());

    // Same loop as the Python version: wait up to 1s for a MODIFY event, then
    // re-read the state and only act when it differs from the last one seen.
    let mut last_state = String::new();
    loop {
        let result = watcher.wait(1000).and_then(|_| {
            state = sysfs::read_trim(&bl_power)?;
            if state == last_state {
                return Ok(());
            }
            last_state = state.clone();
            ctx.control_by_state(state != BL_POWER_OFF)
        });
        if let Err(e) = result {
            println!("Error occurred: {e}");
        }
    }
}
