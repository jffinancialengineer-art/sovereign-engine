// ============================================================================
// SOVEREIGN ENGINE — AUDIT LOGGING
// File: logging.rs
// Version: v26.4.8
// Purpose:
//   • Append a single-line audit entry for each engine execution
//   • Maintain an append-only, human-readable forensic trail
//   • Guarantee deterministic timestamping (local system time)
//   • Avoid rotation, parsing complexity, or external dependencies
//   • Preserve sovereign principles: simplicity, clarity, immutability
// ============================================================================

use std::fs::OpenOptions;
use std::io::Write;
use chrono::Local;

// ---------------------------------------------------------------------------
// CONSTANTS — AUDIT CONTRACT
// ---------------------------------------------------------------------------
// Audit log file name (append-only, never truncated)
const AUDIT_LOG_PATH: &str = "audit.log";

// ---------------------------------------------------------------------------
// PUBLIC API — APPEND AUDIT ENTRY
// Purpose:
//   • Called once per engine run
//   • Writes a timestamped line to audit.log
//   • Format:
//       [YYYY-MM-DD HH:MM:SS] <message>
//   • No additional metadata, no JSON, no noise
// ---------------------------------------------------------------------------
pub fn log_run(message: &str) {
    let now = Local::now();
    let line = format!("[{}] {}\n", now.format("%Y-%m-%d %H:%M:%S"), message);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(AUDIT_LOG_PATH)
        .expect("Failed to open audit.log");

    file.write_all(line.as_bytes())
        .expect("Failed to write to audit.log");
}
