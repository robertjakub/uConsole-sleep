//! Toggle the panel once (power off <-> on) and exit.

use std::error::Error;

use uconsole_sleep::config::Config;
use uconsole_sleep::display::Display;

fn main() -> Result<(), Box<dyn Error>> {
    let cfg = Config::from_env()?;
    let mut display = Display::new(&cfg)?;
    display.toggle();
    Ok(())
}
