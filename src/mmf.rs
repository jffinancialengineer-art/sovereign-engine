// ============================================================================
// SUPERHIGHWAY — MMF READER
// File: mmf_reader.rs
// Version: v0.1.0 (Skeleton)
// Purpose:
//   • Read the sovereign MMF contract (SOVEREIGN_HUD_STATE)
//   • Parse ASCII payload into a cockpit-ready StateView snapshot
//   • Provide deterministic, read-only access for all panels
//   • Never mutate, never loop, never drift
// ============================================================================

use std::fs::OpenOptions;
use std::io::Read;

use crate::state_view::{StateView, ProcessInfo, GateSignal};

// Fixed-size MMF contract (same as Sovereign Engine)
const MMF_PATH: &str = "SOVEREIGN_HUD_STATE";
const MMF_SIZE: usize = 1024;

// ============================================================================
// PUBLIC API — READ SNAPSHOT
// ============================================================================
pub fn read_snapshot() -> StateView {
    // Try to read MMF; fallback to default snapshot
    let raw = read_mmf().unwrap_or_else(|| String::from(""));

    if raw.is_empty() {
        return StateView::default();
    }

    parse_payload(&raw)
}

// ============================================================================
// READ RAW MMF BYTES
// ============================================================================
fn read_mmf() -> Option<String> {
    let mut file = OpenOptions::new()
        .read(true)
        .open(MMF_PATH)
        .ok()?;

    let mut buffer = vec![0u8; MMF_SIZE];
    file.read_exact(&mut buffer).ok()?;

    // Trim trailing zeros
    let trimmed = buffer.split(|b| *b == 0).next().unwrap_or(&[]);

    String::from_utf8(trimmed.to_vec()).ok()
}

// ============================================================================
// PARSE ASCII PAYLOAD INTO StateView
// ============================================================================
fn parse_payload(raw: &str) -> StateView {
    let mut view = StateView::default();

    for line in raw.lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "ISO" => view.iso5 = value.trim().to_string(),
                "LATENCY" => view.latency = value.trim().parse().unwrap_or(0.0),
                "JITTER" => view.jitter = value.trim().to_string(),
                "AGENCY" => view.agency = value.trim().parse().unwrap_or(0),
                "ENTROPY" => view.entropy = value.trim().parse().unwrap_or(0.0),
                "VERDICT" => view.verdict = value.trim().to_string(),
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // FUTURE EXTENSIONS (placeholder data)
    // -----------------------------------------------------------------------
    view.verdict_reason = "Skeleton reason — fill in later".into();

    view.cpu_load_pct = 0.0; // Replace with real system metrics later

    view.processes = vec![
        ProcessInfo {
            name: "placeholder.exe".into(),
            cpu_pct: 0.0,
            mem_mb: 0,
        }
    ];

    view.gates = vec![
        GateSignal {
            name: "Latency OK".into(),
            passed: view.latency < 0.005,
        },
        GateSignal {
            name: "Agency OK".into(),
            passed: view.agency > 80,
        }
    ];

    view
}
