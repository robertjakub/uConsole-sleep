//! Virtual keyboard through `/dev/uinput`, using the kernel ioctl ABI directly.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::mem::size_of;
use std::os::unix::io::AsRawFd;
use std::slice;

pub const UINPUT_PATH: &str = "/dev/uinput";

pub const KEY_POWER: u16 = 116;
pub const KEY_SLEEP: u16 = 142;
pub const KEY_WAKEUP: u16 = 143;

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const SYN_REPORT: u16 = 0x00;
const BUS_USB: u16 = 0x03;

// _IOW('U', n, ...) request numbers from <linux/uinput.h>.
const UI_DEV_CREATE: libc::c_ulong = 0x5501;
const UI_DEV_DESTROY: libc::c_ulong = 0x5502;
const UI_DEV_SETUP: libc::c_ulong = 0x405c_5503;
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;

#[repr(C)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
struct UinputSetup {
    id: InputId,
    name: [u8; 80],
    ff_effects_max: u32,
}

/// Layout of `struct input_event` as seen by the kernel on this platform.
#[repr(C)]
struct RawEvent {
    time: libc::timeval,
    type_: u16,
    code: u16,
    value: i32,
}

fn check(ret: libc::c_int) -> io::Result<()> {
    if ret < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub struct UinputDevice {
    file: File,
}

impl UinputDevice {
    /// Create a virtual device that can emit the given `KEY_*` codes.
    pub fn create(name: &str, keys: &[u16]) -> io::Result<Self> {
        let file = OpenOptions::new().write(true).open(UINPUT_PATH)?;
        let fd = file.as_raw_fd();

        unsafe {
            check(libc::ioctl(
                fd,
                UI_SET_EVBIT as _,
                libc::c_int::from(EV_KEY),
            ))?;
            for &key in keys {
                check(libc::ioctl(fd, UI_SET_KEYBIT as _, libc::c_int::from(key)))?;
            }

            let mut setup = UinputSetup {
                id: InputId {
                    bustype: BUS_USB,
                    vendor: 0x1234,
                    product: 0x5678,
                    version: 1,
                },
                name: [0; 80],
                ff_effects_max: 0,
            };
            let bytes = name.as_bytes();
            let n = bytes.len().min(setup.name.len() - 1);
            setup.name[..n].copy_from_slice(&bytes[..n]);

            check(libc::ioctl(
                fd,
                UI_DEV_SETUP as _,
                &setup as *const UinputSetup,
            ))?;
            check(libc::ioctl(fd, UI_DEV_CREATE as _, 0 as libc::c_int))?;
        }

        Ok(Self { file })
    }

    fn write_event(&mut self, type_: u16, code: u16, value: i32) -> io::Result<()> {
        let ev = RawEvent {
            time: libc::timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            type_,
            code,
            value,
        };
        // SAFETY: RawEvent is repr(C) with no padding-sensitive invariants; we
        // only view its bytes to hand them to the kernel.
        let bytes = unsafe {
            slice::from_raw_parts(&ev as *const RawEvent as *const u8, size_of::<RawEvent>())
        };
        self.file.write_all(bytes)
    }

    /// Emit a key state change (1 = press, 0 = release) followed by SYN_REPORT.
    pub fn emit(&mut self, code: u16, value: i32) -> io::Result<()> {
        self.write_event(EV_KEY, code, value)?;
        self.write_event(EV_SYN, SYN_REPORT, 0)
    }

    /// Press and release `code`.
    pub fn click(&mut self, code: u16) -> io::Result<()> {
        self.emit(code, 1)?;
        self.emit(code, 0)
    }
}

impl Drop for UinputDevice {
    fn drop(&mut self) {
        unsafe {
            libc::ioctl(self.file.as_raw_fd(), UI_DEV_DESTROY as _, 0 as libc::c_int);
        }
    }
}
