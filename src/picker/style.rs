use crossterm::style::{Color, Colored};

use crate::config::PickerSettings;

/// The colors used to draw the list.
#[derive(Debug, PartialEq)]
pub struct Style {
    /// Color of the parts matching the query. `None` leaves them as they are.
    pub match_color: Option<Color>,
    pub selected: Selected,
}

/// How the selected line is highlighted.
#[derive(Debug, PartialEq)]
pub enum Selected {
    /// Swaps the foreground and background colors of the terminal
    Reverse,
    Colors {
        fg: Color,
        bg: Color,
    },
}

impl Style {
    /// Respects the `NO_COLOR` environment variable.
    pub fn new(settings: &PickerSettings) -> Self {
        if Colored::ansi_color_disabled() {
            Self::without_color()
        } else {
            Self::with_color(settings)
        }
    }

    /// The selected line must be distinguishable even without colors.
    pub fn without_color() -> Self {
        Self {
            match_color: None,
            selected: Selected::Reverse,
        }
    }

    pub fn with_color(settings: &PickerSettings) -> Self {
        let selected = match (settings.selected_fg, settings.selected_bg) {
            (None, None) => Selected::Reverse,
            // The color that is not given remains the one of the terminal
            (fg, bg) => Selected::Colors {
                fg: fg.map_or(Color::Reset, |c| c.0),
                bg: bg.map_or(Color::Reset, |c| c.0),
            },
        };
        Self {
            match_color: Some(settings.match_color.map_or(Color::Cyan, |c| c.0)),
            selected,
        }
    }
}
