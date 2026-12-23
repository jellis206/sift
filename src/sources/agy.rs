use anyhow::Result;

use super::{Emit, Source};

/// Streams prompts from Antigravity CLI's `history.jsonl` in
/// `~/.gemini/antigravity-cli`. agy has no variable for moving that
/// directory, so `SIFT_AGY_DIR` is sift's own override.
pub fn scan(emit: Emit) -> Result<()> {
    let Some(dir) = super::agent_dir("SIFT_AGY_DIR", ".gemini/antigravity-cli") else {
        return Ok(());
    };
    super::scan_history(&dir.join("history.jsonl"), Source::Agy, emit)
}
