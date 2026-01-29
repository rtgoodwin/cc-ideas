use std::collections::HashSet;
use std::io::{self, Read, Write};
use std::process::Command;

/// Remove duplicate lines, preserving order of first occurrence.
pub fn remove_duplicate_lines(input: &str) -> String {
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    for line in input.lines() {
        if seen.insert(line) {
            result.push(line);
        }
    }

    result.join("\n")
}

/// Copy text to system clipboard. Tries xclip, xsel, pbcopy, then wl-copy.
fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let tools = [
        ("xclip", &["-selection", "clipboard"][..]),
        ("xsel", &["--clipboard", "--input"][..]),
        ("pbcopy", &[][..]),
        ("wl-copy", &[][..]),
    ];

    for (cmd, args) in &tools {
        if let Ok(mut child) = Command::new(cmd)
            .args(*args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            if let Some(ref mut stdin) = child.stdin {
                let _ = stdin.write_all(text.as_bytes());
            }
            if let Ok(status) = child.wait() {
                if status.success() {
                    return Ok(());
                }
            }
        }
    }

    Err("No clipboard tool found (tried xclip, xsel, pbcopy, wl-copy)".to_string())
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");

    let output = remove_duplicate_lines(&input);
    let before = input.lines().count();
    let after = output.lines().count();

    // Write deduplicated text to stdout
    print!("{}", output);

    // Copy to clipboard
    match copy_to_clipboard(&output) {
        Ok(()) => {
            eprintln!(
                "texty: {} lines → {} lines ({} duplicates removed). Copied to clipboard.",
                before, after, before - after
            );
        }
        Err(e) => {
            eprintln!(
                "texty: {} lines → {} lines ({} duplicates removed). Clipboard: {}",
                before, after, before - after, e
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_duplicates() {
        assert_eq!(remove_duplicate_lines("a\nb\nc"), "a\nb\nc");
    }

    #[test]
    fn test_all_duplicates() {
        assert_eq!(remove_duplicate_lines("a\na\na"), "a");
    }

    #[test]
    fn test_mixed() {
        assert_eq!(remove_duplicate_lines("foo\nbar\nfoo\nbaz\nbar"), "foo\nbar\nbaz");
    }

    #[test]
    fn test_empty() {
        assert_eq!(remove_duplicate_lines(""), "");
    }

    #[test]
    fn test_single_line() {
        assert_eq!(remove_duplicate_lines("hello"), "hello");
    }

    #[test]
    fn test_preserves_order() {
        assert_eq!(
            remove_duplicate_lines("cherry\napple\nbanana\napple\ncherry"),
            "cherry\napple\nbanana"
        );
    }

    #[test]
    fn test_whitespace_lines_are_distinct() {
        assert_eq!(
            remove_duplicate_lines("  a\na\n  a"),
            "  a\na"
        );
    }

    #[test]
    fn test_blank_lines_deduped() {
        assert_eq!(
            remove_duplicate_lines("a\n\nb\n\nc"),
            "a\n\nb\nc"
        );
    }
}
