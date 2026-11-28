//! Claude Code status line: model + context window usage with a colored bar.
//!
//! Claude Code pipes session JSON on stdin and shows whatever this prints.
//! Colors: green below WARN_PCT, yellow below DANGER_PCT, red above.

use serde::Deserialize;
use std::io::{self, Read, Write};

const WARN_PCT: f64 = 50.0; // quality usually starts to slip around here on long sessions
const DANGER_PCT: f64 = 70.0; // consider /compact or /clear
const BAR_WIDTH: usize = 10;
const DEFAULT_WINDOW: u64 = 200_000;

const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

#[derive(Deserialize, Default)]
struct Input {
    #[serde(default)]
    model: Model,
    #[serde(default)]
    context_window: ContextWindow,
}

#[derive(Deserialize, Default)]
struct Model {
    display_name: Option<String>,
}

#[derive(Deserialize, Default)]
struct ContextWindow {
    /// Null before the first API call and right after /compact.
    used_percentage: Option<f64>,
    context_window_size: Option<u64>,
}

fn render(input: &Input) -> String {
    let model = input.model.display_name.as_deref().unwrap_or("?");

    let Some(pct) = input.context_window.used_percentage else {
        return format!("[{model}] {DIM}context: n/a{RESET}");
    };

    let size = input
        .context_window
        .context_window_size
        .filter(|&s| s > 0)
        .unwrap_or(DEFAULT_WINDOW);

    let color = if pct >= DANGER_PCT {
        RED
    } else if pct >= WARN_PCT {
        YELLOW
    } else {
        GREEN
    };

    let filled = ((pct / 100.0 * BAR_WIDTH as f64).round().max(0.0) as usize).min(BAR_WIDTH);
    let bar = "▓".repeat(filled) + &"░".repeat(BAR_WIDTH - filled);
    let used_k = pct * size as f64 / 100.0 / 1000.0;

    format!(
        "[{model}] {color}{bar} {pct:.0}%{RESET} {DIM}({used_k:.0}k / {}k){RESET}",
        size / 1000
    )
}

fn main() {
    let mut raw = String::new();
    let _ = io::stdin().read_to_string(&mut raw);
    let input: Input = serde_json::from_str(&raw).unwrap_or_default();

    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{}", render(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Input {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn shows_yellow_bar_mid_range() {
        let out = render(&parse(
            r#"{"model":{"display_name":"Opus"},"context_window":{"used_percentage":62.3,"context_window_size":200000}}"#,
        ));
        assert!(out.contains(YELLOW));
        assert!(out.contains("▓▓▓▓▓▓░░░░ 62%"));
        assert!(out.contains("(125k / 200k)"));
    }

    #[test]
    fn handles_null_percentage() {
        let out = render(&parse(
            r#"{"model":{"display_name":"Opus"},"context_window":{"used_percentage":null}}"#,
        ));
        assert!(out.contains("context: n/a"));
    }

    #[test]
    fn red_and_clamped_above_100() {
        let out = render(&parse(r#"{"context_window":{"used_percentage":120}}"#));
        assert!(out.contains(RED));
        assert!(out.contains("▓▓▓▓▓▓▓▓▓▓ 120%"));
        assert!(out.starts_with("[?]"));
    }

    #[test]
    fn green_with_1m_window() {
        let out = render(&parse(
            r#"{"model":{"display_name":"Sonnet"},"context_window":{"used_percentage":10,"context_window_size":1000000}}"#,
        ));
        assert!(out.contains(GREEN));
        assert!(out.contains("(100k / 1000k)"));
    }
}
