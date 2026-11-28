//! Claude Code status line: model + tokens in context with a colored bar.
//!
//! Claude Code pipes session JSON on stdin and shows whatever this prints.
//! Colors follow absolute tokens in context, not the percentage of the window:
//! with 1M windows, 50% is already far past where quality starts to drop.
//! The bar fills up to the model's red limit, so it tracks the range that matters.

use serde::Deserialize;
use std::io::{self, Read, Write};

/// Rules of thumb, not published figures: quality drops most around 100k–500k tokens.
const OPUS_LIMITS: Limits = Limits {
    warn: 200_000,
    danger: 350_000,
};
const SONNET_LIMITS: Limits = Limits {
    warn: 100_000,
    danger: 200_000,
}; // also any other model
const BAR_WIDTH: usize = 10;
const DEFAULT_WINDOW: u64 = 200_000;

const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

/// Token counts where the bar turns yellow (`warn`) and red (`danger`).
struct Limits {
    warn: u64,
    danger: u64,
}

impl Limits {
    fn for_model(id: Option<&str>) -> &'static Limits {
        match id {
            Some(id) if id.to_ascii_lowercase().contains("opus") => &OPUS_LIMITS,
            _ => &SONNET_LIMITS,
        }
    }
}

#[derive(Deserialize, Default)]
struct Input {
    #[serde(default)]
    model: Model,
    #[serde(default)]
    context_window: ContextWindow,
}

#[derive(Deserialize, Default)]
struct Model {
    id: Option<String>,
    display_name: Option<String>,
}

#[derive(Deserialize, Default)]
struct ContextWindow {
    /// Input + cache reads + cache writes now in context. 0 before the first response.
    total_input_tokens: Option<u64>,
    /// Null before the first API call and right after /compact.
    used_percentage: Option<f64>,
    context_window_size: Option<u64>,
}

/// Formats a token count as `180k` or `1M` / `1.5M`.
fn format_tokens(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        let millions = format!("{:.1}", tokens as f64 / 1_000_000.0);
        format!("{}M", millions.trim_end_matches(".0"))
    } else {
        format!("{:.0}k", tokens as f64 / 1000.0)
    }
}

fn render(input: &Input) -> String {
    let model = input.model.display_name.as_deref().unwrap_or("?");
    let window = &input.context_window;

    let (Some(tokens @ 1..), Some(pct)) = (window.total_input_tokens, window.used_percentage)
    else {
        return format!("[{model}] {DIM}context: n/a{RESET}");
    };

    let size = window
        .context_window_size
        .filter(|&s| s > 0)
        .unwrap_or(DEFAULT_WINDOW);
    let limits = Limits::for_model(input.model.id.as_deref());

    let color = if tokens >= limits.danger {
        RED
    } else if tokens >= limits.warn {
        YELLOW
    } else {
        GREEN
    };

    let filled =
        ((tokens as f64 / limits.danger as f64 * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH);
    let bar = "▓".repeat(filled) + &"░".repeat(BAR_WIDTH - filled);

    format!(
        "[{model}] {color}{bar} {}{RESET} {DIM}({pct:.0}% of {}){RESET}",
        format_tokens(tokens),
        format_tokens(size)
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

    fn render_json(json: &str) -> String {
        render(&serde_json::from_str(json).expect("test JSON should parse"))
    }

    fn session(model_id: &str, tokens: u64, pct: f64, size: u64) -> String {
        render_json(&format!(
            r#"{{"model":{{"id":"{model_id}","display_name":"M"}},"context_window":{{"total_input_tokens":{tokens},"used_percentage":{pct},"context_window_size":{size}}}}}"#
        ))
    }

    #[test]
    fn null_percentage_is_na() {
        let out = render_json(
            r#"{"model":{"display_name":"Opus"},"context_window":{"total_input_tokens":0,"used_percentage":null}}"#,
        );
        assert_eq!(out, format!("[Opus] {DIM}context: n/a{RESET}"));
    }

    #[test]
    fn zero_tokens_is_na() {
        let out = session("claude-opus-5-5", 0, 0.0, 1_000_000);
        assert!(out.contains("context: n/a"), "got: {out}");
    }

    #[test]
    fn bad_input_falls_back() {
        let input: Input = serde_json::from_str("not json").unwrap_or_default();
        assert_eq!(render(&input), format!("[?] {DIM}context: n/a{RESET}"));
    }

    #[test]
    fn opus_bands() {
        let green = session("claude-opus-5-5", 180_000, 18.0, 1_000_000);
        assert!(
            green.contains(GREEN),
            "180k on Opus should be green: {green}"
        );
        assert!(green.contains("▓▓▓▓▓░░░░░ 180k"), "got: {green}");
        assert!(green.contains("(18% of 1M)"), "got: {green}");

        let yellow = session("claude-opus-5-5", 200_000, 20.0, 1_000_000);
        assert!(
            yellow.contains(YELLOW),
            "200k on Opus should be yellow: {yellow}"
        );

        let red = session("claude-opus-5-5", 350_000, 35.0, 1_000_000);
        assert!(red.contains(RED), "350k on Opus should be red: {red}");
        assert!(red.contains("▓▓▓▓▓▓▓▓▓▓ 350k"), "got: {red}");
    }

    #[test]
    fn sonnet_bands() {
        let green = session("claude-sonnet-5-5", 99_000, 9.9, 1_000_000);
        assert!(
            green.contains(GREEN),
            "99k on Sonnet should be green: {green}"
        );
        assert!(green.contains("▓▓▓▓▓░░░░░ 99k"), "got: {green}");

        let yellow = session("claude-sonnet-5-5", 100_000, 10.0, 1_000_000);
        assert!(
            yellow.contains(YELLOW),
            "100k on Sonnet should be yellow: {yellow}"
        );

        let red = session("claude-sonnet-5-5", 200_000, 20.0, 1_000_000);
        assert!(red.contains(RED), "200k on Sonnet should be red: {red}");
    }

    #[test]
    fn unknown_model_uses_sonnet_limits() {
        let out = session("claude-haiku-4-5-20251001", 150_000, 75.0, 200_000);
        assert!(
            out.contains(YELLOW),
            "150k on an unknown model should be yellow: {out}"
        );
        assert!(out.contains("(75% of 200k)"), "got: {out}");

        let no_id =
            render_json(r#"{"context_window":{"total_input_tokens":250000,"used_percentage":25}}"#);
        assert!(
            no_id.contains(RED),
            "250k without a model id should be red: {no_id}"
        );
        assert!(no_id.starts_with("[?]"), "got: {no_id}");
    }

    #[test]
    fn bar_clamps_past_red_limit() {
        let out = session("claude-opus-5-5", 900_000, 90.0, 1_000_000);
        assert!(out.contains("▓▓▓▓▓▓▓▓▓▓ 900k"), "got: {out}");
    }

    #[test]
    fn formats_tokens() {
        assert_eq!(format_tokens(180_000), "180k");
        assert_eq!(format_tokens(1_000_000), "1M");
        assert_eq!(format_tokens(1_500_000), "1.5M");
    }
}
