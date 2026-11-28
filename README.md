# claude-statusline

A fast [Claude Code status line](https://code.claude.com/docs/en/statusline) written in Rust. It shows the model and how many tokens are in context, with a colored bar:

```
[Opus] ▓▓▓▓▓░░░░░ 180k (18% of 1M)
```

Colors follow **absolute tokens**, not the percentage of the window. With a 1M window, 50% is already 500k tokens, well past where quality tends to drop. The limits are per model (matched on `model.id`):

| Model | Green | Yellow from | Red from |
|---|---|---|---|
| Opus | below 200k | 200k | 350k |
| Sonnet and any other model | below 100k | 100k | 200k |

These are rules of thumb, not published figures. In red, consider `/compact`, handing work to subagents or a new session.

The bar is scaled to the model's red limit, not the full window, so it fills up where it matters. It stays full past that limit. The percentage in brackets is still of the full window.

Change the limits with `OPUS_LIMITS` and `SONNET_LIMITS` in `src/main.rs`.

## Install

```
cargo install --path .
```

This puts `claude-statusline` in `~/.cargo/bin`. Then add this to `~/.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.cargo/bin/claude-statusline"
  }
}
```

On Windows, use the full path to `claude-statusline.exe`.

## Develop

```
cargo test
cargo build --release
```

Claude Code sends session JSON on stdin. The fields used are `model.id`, `model.display_name`, `context_window.total_input_tokens` (0 before the first response), `context_window.used_percentage` (null early in a session and right after `/compact`) and `context_window.context_window_size`. When there is no token count yet, it prints `context: n/a`.
