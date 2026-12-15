//! Remaps the AXP221 power button: a short press toggles the panel (through
//! `Display`), a long press (>= HOLD_TRIGGER_SEC) is forwarded as KEY_POWER.
//! Port of `sleep_remap_powerkey.py`.

use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::mem::size_of;
use std::os::unix::io::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use uconsole_sleep::config::Config;
use uconsole_sleep::display::Display;
use uconsole_sleep::finder;
use uconsole_sleep::uinput::{UinputDevice, KEY_POWER};

const EVIOCGRAB: libc::c_ulong = 0x4004_4590;
const EV_KEY: u16 = 0x01;

/// Layout of `struct input_event` read from the evdev node.
#[repr(C)]
struct RawEvent {
    time: libc::timeval,
    type_: u16,
    code: u16,
    value: i32,
}

fn read_event(file: &mut File) -> std::io::Result<RawEvent> {
    let mut buf = [0u8; size_of::<RawEvent>()];
    file.read_exact(&mut buf)?;
    // SAFETY: buf is exactly size_of::<RawEvent>() bytes and the kernel laid
    // out the struct with the same ABI; read_unaligned avoids alignment issues.
    Ok(unsafe { std::ptr::read_unaligned(buf.as_ptr().cast::<RawEvent>()) })
}

fn main() -> Result<(), Box<dyn Error>> {
    let cfg = Config::from_env()?;
    let hold = cfg.hold_trigger;

    let event_path = finder::find_power_key().ok_or("there's no matched power key")?;

    let mut display = Display::new(&cfg)?;
    let power_out = Arc::new(Mutex::new(UinputDevice::create(
        "uconsole-sleep-power",
        &[KEY_POWER],
    )?));

    let mut file = File::open(&event_path)?;
    // Grab the device so the stock power handling does not also see the key.
    let ret = unsafe { libc::ioctl(file.as_raw_fd(), EVIOCGRAB as _, 1 as libc::c_int) };
    if ret < 0 {
        return Err(std::io::Error::last_os_error().into());
    }

    let mut last_down = Instant::now();
    // Cancel flag for the pending long-press timer, if any.
    let mut pending: Option<Arc<AtomicBool>> = None;

    loop {
        let ev = read_event(&mut file)?;
        if ev.type_ != EV_KEY || ev.code != KEY_POWER {
            continue;
        }

        if ev.value == 1 {
            println!("SRP: power key down input detected.");
            last_down = Instant::now();
            let cancelled = Arc::new(AtomicBool::new(false));
            spawn_long_press_timer(hold, cancelled.clone(), power_out.clone());
            pending = Some(cancelled);
        } else {
            println!("SRP: power key up input detected.");
            if let Some(cancelled) = pending.as_ref() {
                if last_down.elapsed() < hold {
                    cancelled.store(true, Ordering::SeqCst);
                    display.toggle();
                }
            }
        }
    }
}

fn spawn_long_press_timer(
    hold: Duration,
    cancelled: Arc<AtomicBool>,
    out: Arc<Mutex<UinputDevice>>,
) {
    thread::spawn(move || {
        thread::sleep(hold);
        if cancelled.load(Ordering::SeqCst) {
            return;
        }
        if let Ok(mut dev) = out.lock() {
            if let Err(e) = dev.click(KEY_POWER) {
                println!("SRP: failed to emit KEY_POWER: {e}");
            }
        }
    });
}
