use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crossterm::style::Color;
use serde::Deserialize;
use serde::de::{self, Deserializer, Visitor};

use crate::Result;

/// The names of the 16 ANSI colors in the order of their numbers
const COLOR_NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright-black",
    "bright-red",
    "bright-green",
    "bright-yellow",
    "bright-blue",
    "bright-magenta",
    "bright-cyan",
    "bright-white",
];

/// The content of the config file. Everything is optional.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub picker: PickerSettings,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PickerSettings {
    /// The parts matching the query
    #[serde(rename = "match")]
    pub match_color: Option<ConfigColor>,
    pub selected_fg: Option<ConfigColor>,
    pub selected_bg: Option<ConfigColor>,
}

/// A color given by its name, its number (0-255) or in the form of "#rrggbb".
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfigColor(pub Color);

impl Settings {
    /// Reads the config file. Returns the default settings if it does not exist.
    pub fn read(path: &Path) -> Result<Self> {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        // Some editors on Windows put a byte order mark at the beginning
        let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
        Ok(toml::from_str(content)?)
    }
}

impl<'de> Deserialize<'de> for ConfigColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        deserializer.deserialize_any(ColorVisitor)
    }
}

struct ColorVisitor;

impl Visitor<'_> for ColorVisitor {
    type Value = ConfigColor;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(r##"a color such as "red", "bright-red", 0-255 or "#rrggbb""##)
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> std::result::Result<Self::Value, E> {
        u8::try_from(value)
            .map(|n| ConfigColor(Color::AnsiValue(n)))
            .map_err(|_| E::invalid_value(de::Unexpected::Signed(value), &self))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> std::result::Result<Self::Value, E> {
        parse_color(value)
            .map(ConfigColor)
            .ok_or_else(|| E::invalid_value(de::Unexpected::Str(value), &self))
    }
}

fn parse_color(value: &str) -> Option<Color> {
    if let Some(hex) = value.strip_prefix('#') {
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let [_, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        return Some(Color::Rgb { r, g, b });
    }

    let index = COLOR_NAMES
        .iter()
        .position(|name| name.eq_ignore_ascii_case(value))?;
    Some(Color::AnsiValue(u8::try_from(index).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(content: &str) -> Result<Settings> {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("config.toml");
        fs::write(&path, content).unwrap();
        Settings::read(&path)
    }

    #[test]
    fn default_settings() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = Settings::read(&tmp.path().join("none")).unwrap();
        assert_eq!(missing, Settings::default());

        for content in ["", "[picker]\n"] {
            assert_eq!(read(content).unwrap(), Settings::default(), "{content:?}");
        }
    }

    #[test]
    fn colors() {
        let rgb = Color::Rgb {
            r: 0xff,
            g: 0xcc,
            b: 0x01,
        };
        for (value, want) in [
            (r#""black""#, Color::AnsiValue(0)),
            (r#""cyan""#, Color::AnsiValue(6)),
            (r#""Bright-Cyan""#, Color::AnsiValue(14)),
            ("208", Color::AnsiValue(208)),
            (r##""#ffCC01""##, rgb),
        ] {
            let settings = read(&format!("[picker]\nmatch = {value}\n")).unwrap();
            let want = PickerSettings {
                match_color: Some(ConfigColor(want)),
                ..Default::default()
            };
            assert_eq!(settings.picker, want, "{value}");
        }
    }

    #[test]
    fn byte_order_mark() {
        let settings = read("\u{feff}[picker]\nselected_bg = 1\n").unwrap();
        let want = Some(ConfigColor(Color::AnsiValue(1)));
        assert_eq!(settings.picker.selected_bg, want);
    }

    #[test]
    fn invalid_settings() {
        for (content, want) in [
            ("[picker", "line 1"),
            ("[picker]\nmatches = 1", "unknown field `matches`"),
            ("[pick]", "unknown field `pick`"),
            (
                "[picker]\nmatch = \"pink\"",
                "invalid value: string \"pink\"",
            ),
            ("[picker]\nmatch = \"#fff\"", "line 2"),
            ("[picker]\nmatch = \"#+12345\"", "line 2"),
            ("[picker]\nmatch = 256", "invalid value: integer `256`"),
            ("[picker]\nmatch = -1", "invalid value: integer `-1`"),
            ("[picker]\nmatch = true", "expected a color such as"),
        ] {
            let error = read(content).unwrap_err().to_string();
            assert!(error.contains(want), "{content:?}: {error}");
        }
    }
}
