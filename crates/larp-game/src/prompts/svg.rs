//! VI-M: the mouse pictures of the key caps ([`super::mouse`]) from SVG
//! files, so a picture can be drawn in any vector editor and swapped
//! without a build.
//!
//! The folder is `symbole` beside `larp.exe` (or `LARP_PROMPT_SVG_DIR`). A
//! file named for a picture ([`NAMES`], `mouse-left.svg` and so on) takes
//! that picture's place; a picture without a file, or whose file does not
//! read, keeps the drawn one. Only the `d` of each `<path>` is read: its
//! subpaths are filled by the even-odd rule (a subpath inside one other is a
//! hole, inside two filled again), whatever `fill-rule` says. A path with
//! `fill="none"` is left out. Curves and arcs become lines. The picture is
//! placed as the drawn ones are: its outline's height is the mouse's.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::Glyph;
use super::mouse::{self, Piece, Unit};

/// Each mouse picture's file name, without `.svg`.
pub(super) const NAMES: &[(char, &str)] = &[
    (mouse::LEFT, "mouse-left"),
    (mouse::RIGHT, "mouse-right"),
    (mouse::MIDDLE, "mouse-middle"),
    (mouse::BACK, "mouse-back"),
    (mouse::FORWARD, "mouse-forward"),
    (mouse::WHEEL_UP, "wheel-up"),
    (mouse::WHEEL_DOWN, "wheel-down"),
    (mouse::WHEEL, "wheel"),
    (mouse::MOVE, "mouse-move"),
    (mouse::SPACE, "space"),
];

/// Lines a curve or a quarter of an arc is drawn with.
const CURVE_LINES: usize = 12;

/// The picture's glyph from its SVG file; `None` keeps the drawn one.
pub(super) fn glyph(character: char) -> Option<Glyph> {
    loaded().get(&character).cloned()
}

fn loaded() -> &'static HashMap<char, Glyph> {
    static LOADED: OnceLock<HashMap<char, Glyph>> = OnceLock::new();
    LOADED.get_or_init(|| {
        let Some(dir) = folder() else {
            return HashMap::new();
        };
        let (found, refused) = load(&dir);
        if !found.is_empty() || !refused.is_empty() {
            tracing::info!(
                folder = %dir.display(),
                pictures = found.len(),
                ?refused,
                "prompts: mouse pictures from SVG files (LARP_PROMPT_SVG_DIR)"
            );
        }
        found
    })
}

/// `LARP_PROMPT_SVG_DIR`, else `symbole` beside the program.
fn folder() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("LARP_PROMPT_SVG_DIR")
        && !dir.trim().is_empty()
    {
        return Some(PathBuf::from(dir.trim()));
    }
    Some(std::env::current_exe().ok()?.parent()?.join("symbole"))
}

/// The pictures of `dir` that read, and the names of the files that did not.
fn load(dir: &Path) -> (HashMap<char, Glyph>, Vec<String>) {
    let mut found = HashMap::new();
    let mut refused = Vec::new();
    for &(character, name) in NAMES {
        let Ok(text) = std::fs::read_to_string(dir.join(format!("{name}.svg"))) else {
            continue;
        };
        match glyph_of(&text) {
            Ok(glyph) => {
                found.insert(character, glyph);
            }
            Err(why) => refused.push(format!("{name}.svg: {why}")),
        }
    }
    (found, refused)
}

/// An SVG document's paths as a glyph.
pub(super) fn glyph_of(svg: &str) -> Result<Glyph, String> {
    let mut polygons = Vec::new();
    for d in path_data(svg) {
        polygons.extend(parse_path(&d)?);
    }
    polygons.retain(|p| p.len() >= 3 && area(p).abs() > 1e-9);
    if polygons.is_empty() {
        return Err("no closed outline".into());
    }
    // In the drawn pictures' unit: the outline's height is 1.
    let (top, bottom) = polygons
        .iter()
        .flatten()
        .fold((f64::MAX, f64::MIN), |(t, b), p| (t.min(p[1]), b.max(p[1])));
    let height = bottom - top;
    if height <= 0.0 {
        return Err("an outline without height".into());
    }
    for point in polygons.iter_mut().flatten() {
        *point = [point[0] / height, point[1] / height];
    }
    let pieces: Vec<Piece> = polygons
        .iter()
        .enumerate()
        .map(|(i, points)| {
            // Even-odd: filled when inside an even number of the others.
            let inside = polygons
                .iter()
                .enumerate()
                .filter(|&(j, other)| j != i && contains(other, points[0]))
                .count();
            Piece {
                points: points.clone(),
                filled: inside % 2 == 0,
            }
        })
        .collect();
    Ok(mouse::to_glyph(&pieces))
}

/// The `d` of every `<path>` not drawn with `fill="none"`.
fn path_data(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(at) = rest.find("<path") {
        rest = &rest[at + 5..];
        let end = rest.find('>').unwrap_or(rest.len());
        let tag = &rest[..end];
        if attribute(tag, "fill").is_some_and(|f| f.trim() == "none") {
            continue;
        }
        if let Some(d) = attribute(tag, "d") {
            out.push(d.to_string());
        }
    }
    out
}

/// The value of `name="..."` (or `'...'`) in a tag's text.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut search = tag;
    while let Some(at) = search.find(name) {
        let before = search[..at].chars().next_back();
        let after = &search[at + name.len()..];
        let after_trimmed = after.trim_start();
        if before.is_none_or(char::is_whitespace) && after_trimmed.starts_with('=') {
            let value = after_trimmed[1..].trim_start();
            let quote = value.chars().next()?;
            if quote == '"' || quote == '\'' {
                let value = &value[1..];
                return value.find(quote).map(|end| &value[..end]);
            }
        }
        search = &search[at + name.len()..];
    }
    None
}

/// Twice the signed area of a polygon.
fn area(points: &[Unit]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum()
}

/// Whether `point` lies inside `polygon` (crossings of a ray to the right).
fn contains(polygon: &[Unit], point: Unit) -> bool {
    let mut inside = false;
    let n = polygon.len();
    for i in 0..n {
        let [x1, y1] = polygon[i];
        let [x2, y2] = polygon[(i + 1) % n];
        if (y1 > point[1]) != (y2 > point[1]) {
            let x = x1 + (point[1] - y1) / (y2 - y1) * (x2 - x1);
            if point[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// A path's subpaths as polygons (curves and arcs in lines). Every subpath
/// is taken as closed.
pub(super) fn parse_path(d: &str) -> Result<Vec<Vec<Unit>>, String> {
    let tokens = tokenize(d)?;
    let mut polygons: Vec<Vec<Unit>> = Vec::new();
    let mut current: Vec<Unit> = Vec::new();
    let mut pen: Unit = [0.0, 0.0];
    let mut start: Unit = [0.0, 0.0];
    // The last curve's second control point, for S and T.
    let mut last_cubic: Option<Unit> = None;
    let mut last_quad: Option<Unit> = None;
    let mut i = 0;
    let mut command = ' ';
    let finish = |current: &mut Vec<Unit>, polygons: &mut Vec<Vec<Unit>>| {
        if current.len() >= 2 {
            polygons.push(std::mem::take(current));
        } else {
            current.clear();
        }
    };
    while i < tokens.len() {
        if let Token::Command(c) = tokens[i] {
            command = c;
            i += 1;
            if c == 'Z' || c == 'z' {
                finish(&mut current, &mut polygons);
                pen = start;
                last_cubic = None;
                last_quad = None;
                continue;
            }
        } else if command == ' ' {
            return Err("a number before any command".into());
        }
        let relative = command.is_ascii_lowercase();
        let base = if relative { pen } else { [0.0, 0.0] };
        let mut take = |n: usize| -> Result<Vec<f64>, String> {
            let mut out = Vec::with_capacity(n);
            for _ in 0..n {
                match tokens.get(i) {
                    Some(Token::Number(v)) => out.push(*v),
                    _ => return Err(format!("command {command} wants {n} numbers")),
                }
                i += 1;
            }
            Ok(out)
        };
        let at = |v: &[f64]| [base[0] + v[0], base[1] + v[1]];
        match command.to_ascii_uppercase() {
            'M' => {
                let v = take(2)?;
                finish(&mut current, &mut polygons);
                pen = at(&v);
                start = pen;
                current.push(pen);
                // Further pairs after a move are lines.
                command = if relative { 'l' } else { 'L' };
                last_cubic = None;
                last_quad = None;
            }
            'L' => {
                let v = take(2)?;
                pen = at(&v);
                current.push(pen);
                last_cubic = None;
                last_quad = None;
            }
            'H' => {
                let v = take(1)?;
                pen = [if relative { pen[0] + v[0] } else { v[0] }, pen[1]];
                current.push(pen);
                last_cubic = None;
                last_quad = None;
            }
            'V' => {
                let v = take(1)?;
                pen = [pen[0], if relative { pen[1] + v[0] } else { v[0] }];
                current.push(pen);
                last_cubic = None;
                last_quad = None;
            }
            'C' | 'S' => {
                let (c1, c2, to) = if command.eq_ignore_ascii_case(&'C') {
                    let v = take(6)?;
                    (at(&v[0..2]), at(&v[2..4]), at(&v[4..6]))
                } else {
                    let v = take(4)?;
                    let c1 = last_cubic.map_or(pen, |c| [2.0 * pen[0] - c[0], 2.0 * pen[1] - c[1]]);
                    (c1, at(&v[0..2]), at(&v[2..4]))
                };
                for k in 1..=CURVE_LINES {
                    let t = k as f64 / CURVE_LINES as f64;
                    let u = 1.0 - t;
                    current.push([
                        u * u * u * pen[0] + 3.0 * u * u * t * c1[0] + 3.0 * u * t * t * c2[0] + t * t * t * to[0],
                        u * u * u * pen[1] + 3.0 * u * u * t * c1[1] + 3.0 * u * t * t * c2[1] + t * t * t * to[1],
                    ]);
                }
                pen = to;
                last_cubic = Some(c2);
                last_quad = None;
            }
            'Q' | 'T' => {
                let (c, to) = if command.eq_ignore_ascii_case(&'Q') {
                    let v = take(4)?;
                    (at(&v[0..2]), at(&v[2..4]))
                } else {
                    let v = take(2)?;
                    let c = last_quad.map_or(pen, |c| [2.0 * pen[0] - c[0], 2.0 * pen[1] - c[1]]);
                    (c, at(&v[0..2]))
                };
                for k in 1..=CURVE_LINES {
                    let t = k as f64 / CURVE_LINES as f64;
                    let u = 1.0 - t;
                    current.push([
                        u * u * pen[0] + 2.0 * u * t * c[0] + t * t * to[0],
                        u * u * pen[1] + 2.0 * u * t * c[1] + t * t * to[1],
                    ]);
                }
                pen = to;
                last_quad = Some(c);
                last_cubic = None;
            }
            'A' => {
                let v = take(7)?;
                let to = at(&v[5..7]);
                arc(pen, v[0], v[1], v[2], v[3] != 0.0, v[4] != 0.0, to, &mut current);
                pen = to;
                last_cubic = None;
                last_quad = None;
            }
            other => return Err(format!("unknown command {other}")),
        }
    }
    finish(&mut current, &mut polygons);
    // A closed subpath repeats its start at the end: once is enough.
    for polygon in &mut polygons {
        while polygon.len() > 1 && near(polygon[0], polygon[polygon.len() - 1]) {
            polygon.pop();
        }
    }
    Ok(polygons)
}

fn near(a: Unit, b: Unit) -> bool {
    (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
}

/// An elliptical arc from `from` to `to` (SVG's endpoint form) as lines.
#[allow(clippy::too_many_arguments)]
fn arc(from: Unit, rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, to: Unit, out: &mut Vec<Unit>) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || near(from, to) {
        out.push(to);
        return;
    }
    let phi = rotation.to_radians();
    let (sin, cos) = phi.sin_cos();
    let dx = (from[0] - to[0]) / 2.0;
    let dy = (from[1] - to[1]) / 2.0;
    let x1 = cos * dx + sin * dy;
    let y1 = -sin * dx + cos * dy;
    // Radii too small for the endpoints grow until they reach.
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut factor = (num / den).max(0.0).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let cx1 = factor * rx * y1 / ry;
    let cy1 = -factor * ry * x1 / rx;
    let cx = cos * cx1 - sin * cy1 + (from[0] + to[0]) / 2.0;
    let cy = sin * cx1 + cos * cy1 + (from[1] + to[1]) / 2.0;
    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| {
        let dot = ux * vx + uy * vy;
        let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
        let mut a = (dot / len).clamp(-1.0, 1.0).acos();
        if ux * vy - uy * vx < 0.0 {
            a = -a;
        }
        a
    };
    let start = angle(1.0, 0.0, (x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut delta = angle((x1 - cx1) / rx, (y1 - cy1) / ry, (-x1 - cx1) / rx, (-y1 - cy1) / ry);
    if !sweep && delta > 0.0 {
        delta -= std::f64::consts::TAU;
    } else if sweep && delta < 0.0 {
        delta += std::f64::consts::TAU;
    }
    let steps = ((delta.abs() / std::f64::consts::FRAC_PI_2).ceil() as usize).max(1) * CURVE_LINES;
    for k in 1..=steps {
        let theta = start + delta * k as f64 / steps as f64;
        let (s, c) = theta.sin_cos();
        out.push([cx + rx * c * cos - ry * s * sin, cy + rx * c * sin + ry * s * cos]);
    }
    if let Some(last) = out.last_mut() {
        *last = to;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Command(char),
    Number(f64),
}

/// A path's letters and numbers ("1.5.5" is 1.5 and .5; "-1-2" two numbers).
fn tokenize(d: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let chars: Vec<char> = d.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
        } else if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            out.push(Token::Command(c));
            i += 1;
        } else if c.is_ascii_digit() || c == '.' || c == '-' || c == '+' {
            let begin = i;
            let mut seen_dot = false;
            let mut seen_exp = false;
            if c == '-' || c == '+' {
                i += 1;
            }
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot && !seen_exp {
                    seen_dot = true;
                    i += 1;
                } else if (ch == 'e' || ch == 'E') && !seen_exp {
                    seen_exp = true;
                    i += 1;
                    if i < chars.len() && (chars[i] == '-' || chars[i] == '+') {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            let text: String = chars[begin..i].iter().collect();
            let value = text.parse::<f64>().map_err(|_| format!("bad number {text:?}"))?;
            out.push(Token::Number(value));
        } else {
            return Err(format!("unexpected {c:?}"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_commands_split_as_svg_does() {
        let t = tokenize("M1.5.5-2e1L3,4z").unwrap();
        assert_eq!(
            t,
            vec![
                Token::Command('M'),
                Token::Number(1.5),
                Token::Number(0.5),
                Token::Number(-20.0),
                Token::Command('L'),
                Token::Number(3.0),
                Token::Number(4.0),
                Token::Command('z'),
            ]
        );
    }

    #[test]
    fn relative_lines_and_implicit_lines_after_a_move() {
        let p = parse_path("m10 10 10 0 0 10 h-10 z").unwrap();
        assert_eq!(p, vec![vec![[10.0, 10.0], [20.0, 10.0], [20.0, 20.0], [10.0, 20.0]]]);
    }

    #[test]
    fn a_half_circle_arc_ends_where_asked_and_bulges_out() {
        let p = parse_path("M0 0 A10 10 0 0 1 20 0 Z").unwrap();
        let last = *p[0].last().unwrap();
        assert!(near(last, [20.0, 0.0]));
        // Sweep 1 from (0,0) to (20,0) in y-down goes through y = -10.
        let top = p[0].iter().map(|q| q[1]).fold(f64::MAX, f64::min);
        assert!((top + 10.0).abs() < 1e-6, "{top}");
    }

    #[test]
    fn a_box_inside_a_box_is_a_hole_and_inside_that_filled_again() {
        let svg = r#"<svg viewBox="0 0 10 10"><path d="M0 0H10V10H0Z M2 2H8V8H2Z"/><path d="M4 4H6V6H4Z"/><path fill="none" d="M0 0L1 1L0 1Z"/></svg>"#;
        let glyph = glyph_of(svg).unwrap();
        assert_eq!(glyph.contours.len(), 3);
        // Filled outlines run one way, holes the other (as a font's do).
        let turn = |c: &larp_formats::gfx::Contour<super::super::EmPoint>| {
            let pts: Vec<Unit> = c.points().collect();
            area(&pts) > 0.0
        };
        assert_eq!(turn(&glyph.contours[0]), turn(&glyph.contours[2]));
        assert_ne!(turn(&glyph.contours[0]), turn(&glyph.contours[1]));
    }

    #[test]
    fn attributes_are_read_by_their_whole_name() {
        assert_eq!(attribute(r#" id="x" d="M0 0" "#, "d"), Some("M0 0"));
        assert_eq!(attribute(r#" fill-rule="evenodd" fill='none' "#, "fill"), Some("none"));
    }

    /// VI-M's own pictures (tools/moritz/vim-paket/symbole) all read, and
    /// each has a filled body and at least one window.
    #[test]
    fn vim_pictures_read() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/moritz/vim-paket/symbole");
        let (found, refused) = load(&dir);
        assert!(refused.is_empty(), "{refused:?}");
        assert_eq!(found.len(), NAMES.len());
        for (&character, glyph) in &found {
            if character == mouse::SPACE {
                // One line, wide and low.
                assert_eq!(glyph.contours.len(), 1);
                assert!(glyph.advance_ems > 1.5, "{}", glyph.advance_ems);
                continue;
            }
            assert!(glyph.contours.len() >= 2);
            assert!(glyph.advance_ems > 0.3 && glyph.advance_ems < 1.5, "{}", glyph.advance_ems);
        }
    }
}
