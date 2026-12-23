use anyhow::Result;

use super::{Emit, Source};

/// Streams prompts from `$CLAUDE_CONFIG_DIR/history.jsonl` (default
/// `~/.claude`).
pub fn scan(emit: Emit) -> Result<()> {
    let Some(dir) = super::agent_dir("CLAUDE_CONFIG_DIR", ".claude") else {
        return Ok(());
    };
    super::scan_history(&dir.join("history.jsonl"), Source::Claude, emit)
}
