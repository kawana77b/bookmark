use std::io::{self, Write};

use crossterm::cursor::MoveTo;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::queue;
use crossterm::style::{
    Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor,
};
use crossterm::terminal::{Clear, ClearType};
use unicode_width::UnicodeWidthChar;

use super::style::{Selected, Style};

const PROMPT: &str = "QUERY> ";

#[derive(Debug, PartialEq)]
pub enum Action {
    Continue,
    Cancel,
    /// Holds the index of the selected item
    Select(usize),
}

pub struct State {
    items: Vec<Vec<char>>,
    query: String,
    /// Indexes of the items matching the query, in the original order
    matches: Vec<usize>,
    /// Position of the highlighted line in `matches`
    cursor: usize,
    /// Position of the first visible line in `matches`
    offset: usize,
    style: Style,
}

/// Returns the number of lines left for the list below the prompt.
pub fn list_height(height: usize) -> usize {
    height.saturating_sub(1).max(1)
}

impl State {
    pub fn new(items: &[String], style: Style) -> Self {
        Self {
            // Control characters would break the screen
            items: items
                .iter()
                .map(|item| {
                    item.chars()
                        .map(|c| if c.is_control() { '\u{fffd}' } else { c })
                        .collect()
                })
                .collect(),
            query: String::new(),
            matches: (0..items.len()).collect(),
            cursor: 0,
            offset: 0,
            style,
        }
    }

    /// Updates the state according to the pressed key and returns what to do next.
    /// `page` is the number of lines moved by PageUp and PageDown.
    pub fn handle_key(&mut self, key: KeyEvent, page: usize) -> Action {
        // Windows also reports when a key is released
        if key.kind == KeyEventKind::Release {
            return Action::Continue;
        }

        let last = self.matches.len().saturating_sub(1);
        // AltGr is reported as Ctrl+Alt on Windows and is used to type ordinary characters
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);

        match key.code {
            KeyCode::Esc => return Action::Cancel,
            KeyCode::Enter => return self.select(),
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::PageUp => self.cursor = self.cursor.saturating_sub(page),
            KeyCode::PageDown => self.cursor = (self.cursor + page).min(last),
            KeyCode::Backspace => {
                self.query.pop();
                self.filter();
            }
            KeyCode::Char(c) if ctrl && !alt => match c.to_ascii_lowercase() {
                'c' => return Action::Cancel,
                // Enter pressed before the list was shown arrives as a line feed
                'j' => return self.select(),
                'p' => self.move_up(),
                'n' => self.move_down(),
                'h' => {
                    self.query.pop();
                    self.filter();
                }
                'u' => {
                    self.query.clear();
                    self.filter();
                }
                _ => {}
            },
            KeyCode::Char(c) if ctrl == alt => {
                self.query.push(c);
                self.filter();
            }
            _ => {}
        }
        Action::Continue
    }

    /// Selects the highlighted item. Does nothing if no item matches the query.
    fn select(&self) -> Action {
        match self.matches.get(self.cursor) {
            Some(&index) => Action::Select(index),
            None => Action::Continue,
        }
    }

    /// Moves the cursor up by one line. Wraps around to the bottom from the top.
    fn move_up(&mut self) {
        let last = self.matches.len().saturating_sub(1);
        self.cursor = self.cursor.checked_sub(1).unwrap_or(last);
    }

    /// Moves the cursor down by one line. Wraps around to the top from the bottom.
    fn move_down(&mut self) {
        self.cursor += 1;
        if self.cursor >= self.matches.len() {
            self.cursor = 0;
        }
    }

    /// Updates the matches to the current query and returns the cursor to the top.
    fn filter(&mut self) {
        let terms = terms(&self.query);
        self.matches = (0..self.items.len())
            .filter(|&i| highlight(&self.items[i], &terms).is_some())
            .collect();
        self.cursor = 0;
    }

    /// Draws the prompt on the first line and the list below it.
    pub fn render(&mut self, out: &mut impl Write, width: usize, height: usize) -> io::Result<()> {
        let rows = list_height(height);

        // Scroll only as far as needed to show the highlighted line,
        // and leave no blank lines at the bottom when the terminal has been enlarged
        self.offset = self
            .offset
            .min(self.cursor)
            .min(self.matches.len().saturating_sub(rows))
            .max((self.cursor + 1).saturating_sub(rows));

        let terms = terms(&self.query);
        for row in 0..rows {
            queue!(
                out,
                MoveTo(0, to_u16(row + 1)),
                Clear(ClearType::CurrentLine)
            )?;

            let position = self.offset + row;
            if let Some(&index) = self.matches.get(position) {
                self.render_item(out, index, &terms, position == self.cursor, width)?;
            }
        }
        self.render_prompt(out, width)
    }

    /// Draws an item at the current position, cut off at the right edge.
    /// The parts matching the terms are colored, and the whole line is highlighted if it is selected.
    fn render_item(
        &self,
        out: &mut impl Write,
        index: usize,
        terms: &[Vec<char>],
        selected: bool,
        width: usize,
    ) -> io::Result<()> {
        let item = &self.items[index];
        let marks = highlight(item, terms).unwrap_or_default();

        // The color of the characters that do not match
        let mut base = Color::Reset;
        if selected {
            match self.style.selected {
                Selected::Reverse => queue!(out, SetAttribute(Attribute::Reverse))?,
                Selected::Colors { fg, bg } => {
                    queue!(out, SetForegroundColor(fg), SetBackgroundColor(bg))?;
                    base = fg;
                }
            }
        }

        let mut rest = width;
        let mut marked = false;
        for (i, &c) in item.iter().enumerate() {
            let Some(r) = rest.checked_sub(c.width().unwrap_or(0)) else {
                break;
            };
            rest = r;

            let mark = marks.get(i).copied().unwrap_or(false);
            if mark != marked {
                self.set_match_color(out, mark, base)?;
                marked = mark;
            }

            queue!(out, Print(c))?;
        }

        if selected {
            // Extend the highlighted line to the right edge, without the color of a match at the end
            if marked {
                self.set_match_color(out, false, base)?;
            }
            queue!(out, Print(" ".repeat(rest)))?;
        }
        queue!(out, SetAttribute(Attribute::Reset))
    }

    /// Switches to the color of the matching parts, or back to the base color.
    fn set_match_color(&self, out: &mut impl Write, mark: bool, base: Color) -> io::Result<()> {
        // Without colors, even an empty color sequence would cancel the reversed line
        let Some(color) = self.style.match_color else {
            return Ok(());
        };
        queue!(out, SetForegroundColor(if mark { color } else { base }))
    }

    /// Draws the query, and the number of matches at the right edge.
    /// Leaves the cursor of the terminal behind the query.
    fn render_prompt(&self, out: &mut impl Write, width: usize) -> io::Result<()> {
        // Leave a column for the cursor and show the end of a query that is too long
        let mut rest = width.saturating_sub(PROMPT.len() + 1);
        let mut start = self.query.len();
        for (i, c) in self.query.char_indices().rev() {
            let Some(r) = rest.checked_sub(c.width().unwrap_or(0)) else {
                break;
            };
            (rest, start) = (r, i);
        }

        queue!(out, MoveTo(0, 0), Clear(ClearType::CurrentLine))?;

        // Omit the number of matches if there is no room for it
        let count = format!("{}/{}", self.matches.len(), self.items.len());
        if rest > count.len() {
            queue!(out, MoveTo(to_u16(width - count.len()), 0), Print(count))?;
        }

        // The prompt is printed last to leave the cursor behind the query
        queue!(
            out,
            MoveTo(0, 0),
            Print(PROMPT),
            Print(&self.query[start..])
        )
    }
}

fn to_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

/// Ignores the case. Always maps to a single character to keep the positions.
fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Splits the query into the terms that must all be included.
fn terms(query: &str) -> Vec<Vec<char>> {
    query
        .split_whitespace()
        .map(|term| term.chars().map(fold).collect())
        .collect()
}

/// Returns which characters match any of the terms, or `None` if a term is not included.
fn highlight(item: &[char], terms: &[Vec<char>]) -> Option<Vec<bool>> {
    let folded: Vec<char> = item.iter().copied().map(fold).collect();
    let mut marks = vec![false; item.len()];
    for term in terms {
        let mut found = false;
        for (i, window) in folded.windows(term.len()).enumerate() {
            if window == term.as_slice() {
                marks[i..i + term.len()].fill(true);
                found = true;
            }
        }

        if !found {
            return None;
        }
    }
    Some(marks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PickerSettings, Settings};

    const PAGE: usize = 2;

    fn state(items: &[&str]) -> State {
        state_with(items, Style::with_color(&PickerSettings::default()))
    }

    fn state_with(items: &[&str], style: Style) -> State {
        let items: Vec<_> = items.iter().map(|s| s.to_string()).collect();
        State::new(&items, style)
    }

    fn press(state: &mut State, code: KeyCode) -> Action {
        state.handle_key(KeyEvent::new(code, KeyModifiers::NONE), PAGE)
    }

    fn press_ctrl(state: &mut State, c: char) -> Action {
        state.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL), PAGE)
    }

    fn type_query(state: &mut State, query: &str) {
        for c in query.chars() {
            assert_eq!(press(state, KeyCode::Char(c)), Action::Continue);
        }
    }

    /// Returns the frame without the escape sequences, one string for each `MoveTo`.
    fn render(state: &mut State, width: usize, height: usize) -> Vec<String> {
        let mut out = Vec::new();

        state.render(&mut out, width, height).unwrap();
        let out = String::from_utf8(out).unwrap();

        let mut lines = Vec::new();
        for part in out.split('\x1b').skip(1) {
            let end = part.find(|c: char| c.is_ascii_alphabetic()).unwrap();
            if part[..=end].ends_with('H') {
                lines.push(String::new());
            }
            lines.last_mut().unwrap().push_str(&part[end + 1..]);
        }
        lines
    }

    /// The selected line is filled with spaces up to the right edge.
    fn pad(line: &str, width: usize) -> String {
        format!("{line:width$}")
    }

    #[test]
    fn filters_by_all_terms_ignoring_case() {
        for (query, want) in [
            ("", vec![0, 1, 2]),
            ("  ", vec![0, 1, 2]),
            ("SRC", vec![0, 1]),
            ("src foo", vec![0]),
            ("foo src", vec![0]),
            ("ドキュ", vec![2]),
            ("sf", vec![]),
        ] {
            let mut s = state(&["/src/Foo", "/src/bar", "/ドキュメント"]);
            type_query(&mut s, query);
            assert_eq!(s.matches, want, "{query:?}");
        }
    }

    #[test]
    fn selects_the_original_index() {
        let mut s = state(&["/a", "/b1", "/b2"]);
        type_query(&mut s, "b");
        press(&mut s, KeyCode::Down);
        assert_eq!(press(&mut s, KeyCode::Enter), Action::Select(2));

        // The cursor returns to the top when the query changes
        press(&mut s, KeyCode::Backspace);
        assert_eq!(press_ctrl(&mut s, 'j'), Action::Select(0));
    }

    #[test]
    fn nothing_to_select() {
        let mut s = state(&["/a"]);
        type_query(&mut s, "x");
        for code in [KeyCode::Up, KeyCode::Down, KeyCode::PageUp] {
            press(&mut s, code);
        }
        press(&mut s, KeyCode::PageDown);
        assert_eq!(press(&mut s, KeyCode::Enter), Action::Continue);

        press_ctrl(&mut s, 'u');
        assert_eq!(press(&mut s, KeyCode::Enter), Action::Select(0));
    }

    #[test]
    fn moves_the_cursor() {
        let mut s = state(&["/a", "/b", "/c", "/d"]);
        for (code, want) in [
            (KeyCode::Up, 3),
            (KeyCode::Down, 0),
            (KeyCode::Down, 1),
            (KeyCode::PageDown, 3),
            (KeyCode::PageDown, 3),
            (KeyCode::PageUp, 1),
            (KeyCode::PageUp, 0),
        ] {
            press(&mut s, code);
            assert_eq!(s.cursor, want, "{code:?}");
        }
        press_ctrl(&mut s, 'n');
        assert_eq!(s.cursor, 1);
        press_ctrl(&mut s, 'p');
        assert_eq!(s.cursor, 0);
    }

    #[test]
    fn cancels() {
        let mut s = state(&["/a"]);
        assert_eq!(press(&mut s, KeyCode::Esc), Action::Cancel);
        assert_eq!(press_ctrl(&mut s, 'c'), Action::Cancel);
    }

    #[test]
    fn modifiers_and_released_keys() {
        let mut s = state(&["/a"]);
        let mut key = KeyEvent::new(KeyCode::Char('@'), KeyModifiers::ALT);
        s.handle_key(key, PAGE);
        assert_eq!(s.query, "");

        key.modifiers = KeyModifiers::CONTROL | KeyModifiers::ALT;
        s.handle_key(key, PAGE);
        assert_eq!(s.query, "@");

        key.kind = KeyEventKind::Release;
        s.handle_key(key, PAGE);
        assert_eq!(s.query, "@");
    }

    #[test]
    fn renders_the_visible_lines() {
        let mut s = state(&["/a", "/b", "/c"]);
        assert_eq!(
            render(&mut s, 20, 3),
            [&pad("/a", 20), "/b", "", "3/3", "QUERY> "]
        );

        press(&mut s, KeyCode::Up);
        assert_eq!(render(&mut s, 20, 3)[..2], ["/b", &pad("/c", 20)]);
        press(&mut s, KeyCode::Up);
        assert_eq!(render(&mut s, 20, 3)[..2], [&pad("/b", 20), "/c"]);

        type_query(&mut s, "a");
        assert_eq!(
            render(&mut s, 20, 3),
            [&pad("/a", 20), "", "", "1/3", "QUERY> a"]
        );
    }

    /// Returns the sequences drawing the selected line "/ab" when "a" is typed.
    fn selected_line(style: Style) -> String {
        let s = state_with(&["/ab"], style);
        let mut out = Vec::new();
        s.render_item(&mut out, 0, &terms("a"), true, 5).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn style(config: &str) -> Style {
        let settings: Settings = toml::from_str(config).unwrap();
        Style::with_color(&settings.picker)
    }

    #[test]
    fn colors_of_the_selected_line() {
        for (config, want) in [
            ("", "\x1b[7m/\x1b[38;5;14ma\x1b[39mb  \x1b[0m"),
            (
                "picker.match = 1",
                "\x1b[7m/\x1b[38;5;1ma\x1b[39mb  \x1b[0m",
            ),
            (
                "picker = { match = 1, selected_fg = 2, selected_bg = '#010203' }",
                "\x1b[38;5;2m\x1b[48;2;1;2;3m/\x1b[38;5;1ma\x1b[38;5;2mb  \x1b[0m",
            ),
            (
                "picker.selected_bg = 3",
                "\x1b[39m\x1b[48;5;3m/\x1b[38;5;14ma\x1b[39mb  \x1b[0m",
            ),
        ] {
            assert_eq!(selected_line(style(config)), want, "{config}");
        }
        assert_eq!(selected_line(Style::without_color()), "\x1b[7m/ab  \x1b[0m");
    }

    #[test]
    fn match_color_does_not_reach_the_right_edge() {
        let mut out = Vec::new();
        let s = state(&["/a"]);
        s.render_item(&mut out, 0, &terms("a"), true, 5).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.ends_with("a\x1b[39m   \x1b[0m"), "{out:?}");
    }

    #[test]
    fn fills_the_enlarged_terminal() {
        let mut s = state(&["/a", "/b", "/c"]);
        press(&mut s, KeyCode::Up);
        assert_eq!(render(&mut s, 5, 2)[..1], ["/c   "]);
        assert_eq!(render(&mut s, 5, 3)[..2], ["/b", "/c   "]);
        assert_eq!(render(&mut s, 5, 5)[..4], ["/a", "/b", "/c   ", ""]);
    }

    #[test]
    fn fits_the_width() {
        let mut s = state(&["/日本語", "/\x1b[2J\n"]);
        assert_eq!(
            render(&mut s, 6, 3)[..2],
            ["/日本 ", "/\u{fffd}[2J\u{fffd}"]
        );

        type_query(&mut s, "日本語");
        // The query is limited to its end, and there is no room for the count
        assert_eq!(render(&mut s, 12, 2)[1..], ["", "QUERY> 本語"]);
        // Must not panic even if there is no room at all
        render(&mut s, 1, 1);
    }

    #[test]
    fn highlights_every_occurrence() {
        let item: Vec<char> = "aXbxa".chars().collect();
        assert_eq!(
            highlight(&item, &terms("x")),
            Some(vec![false, true, false, true, false])
        );
        assert_eq!(highlight(&item, &terms("xx")), None);
    }
}
