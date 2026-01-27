# Texty — Zed Text Manipulation Extension

A Zed editor extension providing text manipulation slash commands.

## Features

### `/dedup` — Remove Duplicate Lines

Paste multi-line text as the argument. Returns only unique lines (preserving original order) with a summary of how many duplicates were removed.

**Usage in Zed Assistant:**

```
/dedup line one
line two
line one
line three
line two
```

**Output:**

```
Deduplicated: 5 lines -> 3 unique (2 duplicates removed)

line one
line two
line three
```

Select and copy the output to your clipboard, then paste it back into your editor tab.

## Installation (Dev Extension)

1. Install Rust via [rustup](https://rustup.rs/)
2. Add the WASM target: `rustup target add wasm32-wasip2`
3. In Zed, open the Extensions panel
4. Click **Install Dev Extension**
5. Select the `ideas/texty` directory

## Current Limitations

Zed's extension API does not yet expose direct buffer manipulation or clipboard access. This extension works as a slash command in the Assistant panel. You paste text in, get deduplicated text back, and copy it manually.

When Zed adds buffer/clipboard APIs, Texty will be updated to work directly on the active editor tab.

## Building

```sh
cd ideas/texty
cargo build --target wasm32-wasip2
```

## License

MIT
