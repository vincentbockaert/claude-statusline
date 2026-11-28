# claude-statusline

A fast [Claude Code status line](https://code.claude.com/docs/en/statusline) written in Rust. It shows the model and how full the context window is, with a colored bar:

```
[Opus] ▓▓▓▓▓▓░░░░ 62% (125k / 200k)
```

- **Green**: below 50%
- **Yellow**: 50–70%, where quality on long sessions often starts to slip
- **Red**: 70% and above, consider `/compact` or `/clear`

Change the limits with `WARN_PCT` and `DANGER_PCT` in `src/main.rs`.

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

Claude Code sends session JSON on stdin. The fields used are `model.display_name`, `context_window.used_percentage` (null early in a session and right after `/compact`) and `context_window.context_window_size`.
