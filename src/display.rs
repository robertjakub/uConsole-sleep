//! Panel power control: DRM status, framebuffer blank, backlight `bl_power`,
//! and a KEY_WAKEUP click to wake the system. Port of `sleep_display_control.py`.

use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::finder;
use crate::sysfs;
use crate::uinput::{UinputDevice, KEY_SLEEP, KEY_WAKEUP, UINPUT_PATH};
use crate::{BL_POWER_OFF, BL_POWER_ON};

pub struct Display {
    drm_panel: PathBuf,
    framebuffer: PathBuf,
    backlight: PathBuf,
    disable_power_off_drm: bool,
    wake: UinputDevice,
}

impl Display {
    /// Discover the panel devices and create the virtual wake key.
    pub fn new(cfg: &Config) -> Result<Self, Box<dyn Error>> {
        let drm_panel = finder::find_drm_panel().ok_or("there's no matched drm panel")?;
        let framebuffer = finder::find_framebuffer().ok_or("there's no matched framebuffer")?;
        let backlight = finder::find_backlight().ok_or("there's no matched backlight")?;

        if !Path::new(UINPUT_PATH).exists() {
            return Err(format!("{UINPUT_PATH} file does not exist.").into());
        }

        let wake = UinputDevice::create("uconsole-sleep-display", &[KEY_SLEEP, KEY_WAKEUP])?;

        Ok(Self {
            drm_panel,
            framebuffer,
            backlight,
            disable_power_off_drm: cfg.disable_power_off_drm,
            wake,
        })
    }

    /// Toggle the panel. Errors are reported on stdout, as in the Python version.
    pub fn toggle(&mut self) {
        match self.toggle_inner() {
            Ok((from, to)) => println!("panel status: {from} to {to}"),
            Err(e) => println!("error occured: {e}"),
        }
    }

    fn toggle_inner(&mut self) -> io::Result<(String, &'static str)> {
        let bl_power = self.backlight.join("bl_power");
        let state = sysfs::read_trim(&bl_power)?;

        if state == BL_POWER_OFF {
            // Currently off -> turn on.
            sysfs::write(self.framebuffer.join("blank"), "0")?;
            sysfs::write(&bl_power, BL_POWER_ON)?;
            if !self.disable_power_off_drm {
                sysfs::write(self.drm_panel.join("status"), "detect")?;
            }
            self.wake.click(KEY_WAKEUP)?;
            Ok((state, BL_POWER_ON))
        } else {
            // Currently on -> turn off.
            if !self.disable_power_off_drm {
                sysfs::write(self.drm_panel.join("status"), "off")?;
            }
            sysfs::write(self.framebuffer.join("blank"), "1")?;
            sysfs::write(&bl_power, BL_POWER_OFF)?;
            Ok((state, BL_POWER_OFF))
        }
    }
}
