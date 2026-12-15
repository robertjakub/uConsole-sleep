//! Small helpers for reading and writing sysfs attributes.

use std::fs;
use std::io;
use std::path::Path;

/// Read a sysfs attribute and strip surrounding whitespace (including the trailing newline).
pub fn read_trim(path: impl AsRef<Path>) -> io::Result<String> {
    Ok(fs::read_to_string(path)?.trim().to_string())
}

/// Write a value to a sysfs attribute (truncating, like `open(path, "w")`).
pub fn write(path: impl AsRef<Path>, value: &str) -> io::Result<()> {
    fs::write(path, value)
}
