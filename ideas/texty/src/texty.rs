use std::collections::HashSet;
use zed_extension_api::{self as zed, SlashCommand, SlashCommandOutput, SlashCommandOutputSection};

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
            "dedup" => Ok(Vec::new()),
            _ => Err(format!("Unknown command: {}", command.name)),
        }
    }

    fn run_slash_command(
        &self,
        command: &SlashCommand,
        args: Vec<String>,
        _worktree: Option<&zed::Worktree>,
    ) -> Result<SlashCommandOutput, String> {
        match command.name.as_str() {
            "dedup" => run_dedup(args),
            _ => Err(format!("Unknown command: {}", command.name)),
        }
    }
}

fn run_dedup(args: Vec<String>) -> Result<SlashCommandOutput, String> {
    let input = args.join(" ");
    if input.trim().is_empty() {
        return Err("Please provide text with lines to deduplicate.".to_string());
    }

    let mut seen = HashSet::new();
    let mut unique_lines: Vec<&str> = Vec::new();
    for line in input.lines() {
        if seen.insert(line) {
            unique_lines.push(line);
        }
    }

    let text = unique_lines.join("\n");

    let original_count = input.lines().count();
    let unique_count = unique_lines.len();
    let removed = original_count.saturating_sub(unique_count);

    let header = format!(
        "Deduplicated: {} lines -> {} unique ({} duplicates removed)\n\n",
        original_count, unique_count, removed
    );

    let full_text = format!("{}{}", header, text);

    Ok(SlashCommandOutput {
        text: full_text.clone(),
        sections: vec![SlashCommandOutputSection {
            range: (0..full_text.len()).into(),
            label: "Deduplicated Output".to_string(),
        }],
    })
}

zed::register_extension!(TextyExtension);
