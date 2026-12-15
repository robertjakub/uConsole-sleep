//! Shared building blocks for the uConsole sleep helpers.
//!
//! Everything here talks directly to sysfs / evdev / uinput; there are no
//! external runtime dependencies beyond the Linux kernel interfaces.

pub mod config;
pub mod display;
pub mod finder;
pub mod inotify;
pub mod sysfs;
pub mod uinput;

/// Value written to / read from `bl_power` when the panel is powered off.
pub const BL_POWER_OFF: &str = "4";
/// Value written to / read from `bl_power` when the panel is powered on.
pub const BL_POWER_ON: &str = "0";
