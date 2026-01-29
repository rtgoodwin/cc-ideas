use zed_extension_api::{self as zed, SlashCommand, SlashCommandOutput, SlashCommandOutputSection};

pub mod dedup {
    use std::collections::HashSet;

    /// Remove duplicate lines from input text, preserving order of first occurrence.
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
}

struct TextyExtension;

impl zed::Extension for TextyExtension {
    fn new() -> Self {
        TextyExtension
    }

    fn complete_slash_command_argument(
        &self,
        command: &SlashCommand,
        _args: Vec<String>,
    ) -> Result<Vec<zed::SlashCommandArgumentCompletion>, String> {
        match command.name.as_str() {
            "dedup" => Ok(vec![]),
            _ => Ok(vec![]),
        }
    }

    fn run_slash_command(
        &self,
        command: &SlashCommand,
        args: Vec<String>,
        _worktree: Option<&zed::Worktree>,
    ) -> Result<SlashCommandOutput, String> {
        match command.name.as_str() {
            "dedup" => {
                let input = args.join(" ");
                if input.is_empty() {
                    return Err("Please provide text to deduplicate.".to_string());
                }
                let normalized = input.replace("\\n", "\n");
                let output = dedup::remove_duplicate_lines(&normalized);
                let line_count_before = normalized.lines().count();
                let line_count_after = output.lines().count();
                let removed = line_count_before - line_count_after;

                let label = format!(
                    "Dedup: {} lines → {} lines ({} duplicates removed)",
                    line_count_before, line_count_after, removed
                );

                Ok(SlashCommandOutput {
                    text: output.clone(),
                    sections: vec![SlashCommandOutputSection {
                        range: (0..output.len()).into(),
                        label,
                    }],
                })
            }
            _ => Err(format!("Unknown command: {}", command.name)),
        }
    }
}

zed::register_extension!(TextyExtension);
