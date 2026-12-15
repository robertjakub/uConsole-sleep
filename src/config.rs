//! Environment-variable configuration (same names as the Python version).

use std::env;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Config {
    /// `HOLD_TRIGGER_SEC`: hold time that turns a power press into a power event.
    pub hold_trigger: Duration,
    /// `SAVING_CPU_FREQ=<min,max>` in MHz. `None` means "use cpuinfo_min_freq".
    pub saving_cpu_freq_mhz: Option<(u64, u64)>,
    /// `DISABLE_POWER_OFF_DRM=yes`
    pub disable_power_off_drm: bool,
    /// `DISABLE_POWER_OFF_KB=yes`
    pub disable_power_off_kb: bool,
    /// `DISABLE_CPU_MIN_FREQ=yes`
    pub disable_cpu_min_freq: bool,
}

fn non_empty(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

fn flag(name: &str) -> bool {
    env::var(name).map(|v| v == "yes").unwrap_or(false)
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let hold_secs = match non_empty("HOLD_TRIGGER_SEC") {
            None => 0.7,
            Some(v) => v
                .trim()
                .parse::<f64>()
                .map_err(|e| format!("invalid HOLD_TRIGGER_SEC '{v}': {e}"))?,
        };
        if !hold_secs.is_finite() || hold_secs < 0.0 {
            return Err(format!("HOLD_TRIGGER_SEC must be >= 0, got {hold_secs}"));
        }

        let saving_cpu_freq_mhz = match non_empty("SAVING_CPU_FREQ") {
            None => None,
            Some(v) => {
                let (min, max) = v
                    .split_once(',')
                    .ok_or_else(|| format!("SAVING_CPU_FREQ must be <min,max>, got '{v}'"))?;
                let parse = |s: &str| {
                    s.trim()
                        .parse::<u64>()
                        .map_err(|e| format!("invalid SAVING_CPU_FREQ '{v}': {e}"))
                };
                Some((parse(min)?, parse(max)?))
            }
        };

        Ok(Self {
            hold_trigger: Duration::from_secs_f64(hold_secs),
            saving_cpu_freq_mhz,
            disable_power_off_drm: flag("DISABLE_POWER_OFF_DRM"),
            disable_power_off_kb: flag("DISABLE_POWER_OFF_KB"),
            disable_cpu_min_freq: flag("DISABLE_CPU_MIN_FREQ"),
        })
    }
}
