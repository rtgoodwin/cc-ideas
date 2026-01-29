# Texty — Zed Text Utilities Extension

A Zed editor extension for text manipulation. First feature: **remove duplicate lines** from text and copy the result to clipboard.

## Architecture

Texty ships as two components:

### 1. Zed Slash Command Extension (`/dedup`)
A WASM extension using `zed_extension_api`. Use `/dedup` in the Zed Assistant panel to deduplicate pasted text.

> **Note:** Zed's extension API does not yet support direct buffer manipulation (see [zed#46272](https://github.com/zed-industries/zed/discussions/46272)). The slash command works within the Assistant panel.

### 2. CLI Tool (`texty`)
A standalone binary that reads stdin, removes duplicate lines, writes to stdout, and copies the result to the system clipboard. This can be wired into Zed via Tasks (see `.zed/tasks.json`) to process the current file.

## Usage

### Slash command (in Zed Assistant)
```
/dedup line1\nline2\nline1
```

### CLI
```bash
cd ideas/texty/cli
cargo build --release
echo -e "foo\nbar\nfoo\nbaz" | ./target/release/texty
# Output: foo\nbar\nbaz (also copied to clipboard)
```

### Zed Task
Open any file in Zed, run the task **"texty: Remove duplicate lines (current file)"** to deduplicate in-place.

## Testing

```bash
cd ideas/texty/cli
cargo test
```

## Install as Dev Extension

1. Open Zed
2. `zed: install dev extension`
3. Select the `ideas/texty` directory

## License

MIT
