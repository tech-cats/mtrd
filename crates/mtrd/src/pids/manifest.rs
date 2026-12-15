use serde::{Deserialize, Serialize};

use super::error::PidsRenderError as Error;

pub struct Screen {
    pub line: Line,
    pub next: usize,
    pub stops: Vec<String>,
    pub interchanges: Vec<Line>,
    pub display: Display,
    pub labels: Labels,
}

pub struct Line {
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Display {
    pub width: u32,
    pub height: u32,
    #[serde(alias = "font_family")]
    pub font_family: String,
    #[serde(alias = "visible_stations")]
    pub visible_stations: usize,
    #[serde(alias = "past_color")]
    pub past_color: String,
}

impl Default for Display {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 360,
            font_family: "Noto Sans".into(),
            visible_stations: 5,
            past_color: "#AAAAAA".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Labels {
    pub terminus: String,
    #[serde(alias = "next_station")]
    pub next_station: String,
    pub interchange: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            terminus: "Terminus".into(),
            next_station: "Next Station".into(),
            interchange: "Interchange for".into(),
        }
    }
}

fn text(field: &'static str, s: &str) -> Result<(), Error> {
    if s.trim().is_empty()
        || s.contains(|c: char| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
    {
        return Err(Error::Text(field));
    }
    Ok(())
}

fn color(s: &str) -> Result<(), Error> {
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::Color(s.into()));
    }
    Ok(())
}

impl Screen {
    pub fn validate(&self) -> Result<(), Error> {
        let m = self;

        if m.stops.len() < 2 {
            return Err(Error::ShortRoute);
        }
        let d = &m.display;
        if d.width == 0 || d.height == 0 || d.visible_stations < 2 {
            return Err(Error::Dimensions);
        }
        text("font-family", &d.font_family)?;
        text("line.name", &m.line.name)?;
        for label in [
            &m.labels.terminus,
            &m.labels.next_station,
            &m.labels.interchange,
        ] {
            text("label", label)?;
        }
        color(&d.past_color)?;
        color(&m.line.color)?;
        for line in &m.interchanges {
            text("interchange name", &line.name)?;
            color(&line.color)?;
        }
        for name in &m.stops {
            text("stop name", name)?;
        }
        Ok(())
    }
}
