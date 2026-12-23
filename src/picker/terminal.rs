use std::io;
use std::panic;
use std::sync::Once;

use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};

/// Used if the size of the terminal is unknown
const DEFAULT_SIZE: (u16, u16) = (80, 24);

/// Keeps the terminal in the state needed to draw the list, and restores it when dropped.
pub struct Terminal;

impl Terminal {
    pub fn enter() -> io::Result<Self> {
        restore_on_panic();
        terminal::enable_raw_mode()?;

        // From here on, the terminal is restored even if an error occurs
        let terminal = Self;
        execute!(io::stderr(), EnterAlternateScreen)?;

        Ok(terminal)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        restore();
    }
}

/// Returns the number of columns and rows.
pub fn size() -> (usize, usize) {
    let (width, height) = match terminal::size() {
        Ok((width, height)) if width > 0 && height > 0 => (width, height),
        _ => DEFAULT_SIZE,
    };
    (width.into(), height.into())
}

fn restore() {
    // Nothing more can be done about a failure here
    let _ = terminal::disable_raw_mode();
    let _ = execute!(io::stderr(), LeaveAlternateScreen);
}

/// The release build aborts on panic without dropping values, so a hook is needed as well.
fn restore_on_panic() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let default_hook = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if terminal::is_raw_mode_enabled().unwrap_or(false) {
                restore();
            }
            default_hook(info);
        }));
    });
}
