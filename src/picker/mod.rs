//! An interactive list that narrows down the items by the typed query

mod state;
mod terminal;

use std::io::{self, IsTerminal, Write};

use crossterm::event::{self, Event};

use crate::Result;
use state::{Action, State};
use terminal::Terminal;

/// Lets the user choose one of the items and returns its index.
/// Returns `None` if the selection was canceled.
///
/// The list is drawn to stderr, since the shell reads the result from stdout.
pub fn select(items: &[String]) -> Result<Option<usize>> {
    if !io::stderr().is_terminal() {
        return Err("an interactive terminal is required to select a directory".into());
    }

    let mut state = State::new(items);
    let _terminal = Terminal::enter().map_err(|e| format!("failed to set up the terminal: {e}"))?;

    loop {
        let (width, height) = terminal::size();

        // Write the whole frame at once to avoid flickering
        let mut frame = Vec::new();
        state.render(&mut frame, width, height)?;
        io::stderr().write_all(&frame)?;

        if let Event::Key(key) = event::read()? {
            match state.handle_key(key, state::list_height(height)) {
                Action::Continue => {}
                Action::Cancel => return Ok(None),
                Action::Select(index) => return Ok(Some(index)),
            }
        }
    }
}
