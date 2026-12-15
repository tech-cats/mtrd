use quick_xml::escape::escape;
use unicode_width::UnicodeWidthStr;

use super::{
    error::PidsRenderError as RenderError,
    manifest::{Line, Screen},
    model::{IntervalState, StationState, Window},
};

const INK: &str = "#142237";
const MUTED: &str = "#536378";

/// Pick a contrasting foreground for a validated #RRGGBB background.
fn contrast(color: &str) -> &'static str {
    let rgb = u32::from_str_radix(&color[1..], 16).expect("validated color");
    let channel = |shift: u32| {
        let v = ((rgb >> shift) & 255) as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    if 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0) > 0.179 {
        "black"
    } else {
        "white"
    }
}

// Estimate advances in em without consulting fonts installed on the host.
fn advance(s: &str) -> f64 {
    s.width() as f64 * 0.59
}

fn label(
    s: &str,
    x: f64,
    y: f64,
    width: f64,
    size: f64,
    fill: &str,
    bold: bool,
) -> Result<String, RenderError> {
    let size = size.min(width / advance(s));
    if size < 14. {
        return Err(RenderError::TextOverflow(s.into()));
    }
    let weight = if bold { 700 } else { 500 };
    Ok(format!(
        r#"<text x="{x}" y="{y}" font-size="{size:.2}" font-weight="{weight}" fill="{fill}">{}</text>
"#,
        escape(s)
    ))
}

fn station_label(
    name: &str,
    x: f64,
    width: f64,
    fill: &str,
    bold: bool,
) -> Result<String, RenderError> {
    // Prefer a balanced word break over reducing the size of the whole name.
    if advance(name) * 29. > width
        && let Some((at, _)) = name
            .match_indices(' ')
            .min_by_key(|(i, _)| name[..*i].width().abs_diff(name[*i + 1..].width()))
    {
        let (a, b) = name.split_at(at);
        let b = b.trim_start();
        let size = 29_f64.min(width / advance(a).max(advance(b)));
        return Ok(label(a, x, 259., width, size, fill, bold)?
            + &label(b, x, 295., width, size, fill, bold)?);
    }
    label(name, x, 259., width, 29., fill, bold)
}

fn panel(m: &Screen, w: &Window) -> Result<String, RenderError> {
    let stop = &m.stops[w.next];
    let lines = &m.interchanges;
    let offset = if lines.is_empty() { 43. } else { 0. };
    let mut svg = String::from(r#"<g id="information" text-anchor="start">"#);
    svg += &label(
        &m.labels.next_station,
        36.,
        145. + offset,
        472.,
        28.,
        MUTED,
        false,
    )?;
    svg += &label(stop, 36., 210. + offset, 472., 55., INK, true)?;
    if !lines.is_empty() {
        svg += r#"<g id="interchanges">"#;
        svg += &label(&m.labels.interchange, 36., 265., 472., 23., MUTED, false)?;
        svg += r#"<g text-anchor="middle">"#;
        // Share the row in proportion to text width, leaving room for gaps and padding.
        let preferred = |line: &Line| (advance(&line.name) * 29. + 24.).max(88.);
        let available = 484. - 12. * lines.len() as f64;
        let scale = (available / lines.iter().map(preferred).sum::<f64>()).min(1.);
        let mut x = 36.;
        for line in lines {
            let width = preferred(line) * scale;
            let color = &line.color;
            svg += &format!(
                r#"<rect x="{x}" y="279" rx="6" width="{width}" height="48" fill="{color}"/>"#
            );
            svg += &label(
                &line.name,
                x + width / 2.,
                312.,
                width - 12.,
                29.,
                contrast(color),
                true,
            )?;
            x += width + 12.;
        }
        svg += "</g></g>";
    }
    svg += "</g>";
    Ok(svg)
}

fn diagram(m: &Screen, w: &Window) -> Result<String, RenderError> {
    let line = &m.line.color;
    let past = &m.display.past_color;
    let step = 1340. / w.indices.len() as f64;
    if step < 100. {
        return Err(RenderError::Crowded);
    }
    let center = |i: usize| 560. + step * (0.5 + (i - w.indices.start) as f64);
    let mut svg = String::from(r#"<g id="route">"#);
    for i in w.indices.start..w.indices.end - 1 {
        let x = center(i);
        let end = center(i + 1);
        let state = w.interval(i);
        if state == IntervalState::Current {
            svg += &format!(
                r#"<g class="current" fill="none" stroke="{line}" stroke-width="8" stroke-linejoin="round">"#
            );
            let count = ((step - 50.) / 30.).floor().max(1.) as usize;
            for k in 0..count {
                let left = x + step / 2. + (k as f64 - (count - 1) as f64 / 2.) * 30. - 7.;
                svg += &format!(r#"<path d="M{left} 170 l14 14 -14 14"/>"#);
            }
            svg += "</g>";
        } else {
            let (class, color) = if state == IntervalState::Past {
                ("past", past)
            } else {
                ("future", line)
            };
            svg += &format!(
                r#"<path class="{class}" d="M{x} 184 H{end}" stroke="{color}" stroke-width="10"/>"#
            );
        }
    }
    for i in w.indices.clone() {
        let x = center(i);
        let (stroke, fill, radius, caption) = match w.station(i) {
            StationState::Past => (past, "white", 13, past.as_str()),
            StationState::Next => (line, line.as_str(), 20, INK),
            StationState::Future => (line, "white", 13, INK),
        };
        svg += &format!(
            r#"<circle cx="{x}" cy="184" r="{radius}" fill="{fill}" stroke="{stroke}" stroke-width="7"/>"#
        );
        svg += &station_label(&m.stops[i], x, step - 20., caption, i == w.next)?;
    }
    svg += "</g>";
    Ok(svg)
}

pub fn render(m: &Screen) -> Result<String, RenderError> {
    m.validate()?;
    let d = &m.display;
    let w = Window::new(m.stops.len(), d.visible_stations, m.next);
    let terminus = m.stops.last().expect("validated route");
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 1920 360" preserveAspectRatio="none" font-family="{}, sans-serif" text-anchor="middle">
<rect width="1920" height="360" fill="white"/>
<rect width="1920" height="88" fill="{INK}"/>
<rect width="540" height="88" fill="{}"/>
<path d="M540 88 V360" stroke="#D3DAE3" stroke-width="3"/>
"##,
        d.width,
        d.height,
        escape(&d.font_family),
        m.line.color
    );
    svg += &label(
        &m.line.name,
        270.,
        59.,
        470.,
        43.,
        contrast(&m.line.color),
        true,
    )?;
    svg += &label(
        &format!("{}: {}", m.labels.terminus, terminus),
        1230.,
        59.,
        1300.,
        43.,
        "white",
        true,
    )?;
    svg += &panel(m, &w)?;
    svg += &diagram(m, &w)?;
    svg += "</svg>\n";
    Ok(svg)
}
