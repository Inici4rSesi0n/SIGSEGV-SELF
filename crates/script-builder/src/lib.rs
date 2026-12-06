// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use std::fs;
use std::path::Path;
use domain::{CinematicSequence, CinematicStep};
pub fn build_cinematic(source: &Path, output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let source_text = fs::read_to_string(source)?;
    let mut steps = Vec::new();
    for line in source_text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(text) = line.strip_prefix("LOG ") {
            steps.push(CinematicStep::LogLine { text: text.to_string() });
        } else if let Some(text) = line.strip_prefix("PROMPT ") {
            steps.push(CinematicStep::Prompt { text: text.to_string() });
        } else if let Some(text) = line.strip_prefix("CMD ") {
            steps.push(CinematicStep::Command { text: text.to_string() });
        } else if let Some(text) = line.strip_prefix("INLINE ") {
            steps.push(CinematicStep::InlineCommand { text: text.to_string() });
            steps.push(CinematicStep::Command { text: text.to_string() });
        } else if let Some(text) = line.strip_prefix("SUB ") {
            steps.push(CinematicStep::Subtitle { text: text.to_string() });
        } else if let Some(secs) = line.strip_prefix("WAIT ") {
            if let Ok(seconds) = secs.parse::<f32>() {
                steps.push(CinematicStep::Wait { seconds });
            }
        }
    }
    let sequence = CinematicSequence { steps };
    let ron_string = ron::ser::to_string_pretty(&sequence, ron::ser::PrettyConfig::default())?;
    fs::write(output, ron_string)?;
    Ok(())
}
