// ============================================================================
// SOVEREIGN ENGINE — HUD MMF READER (NT-SIDE CONTRACT)
// File: nt_reader.rs
// Version: v26.4.8
// Purpose:
//   • Provide a deterministic reader for the SOVEREIGN_HUD_STATE MMF backing file
//   • Parse the ASCII, newline-delimited payload written by mmf.rs / hud.rs
//   • Expose a clean, audit-ready snapshot struct for downstream consumers
//   • Mirror the sovereign contract without mutating or rewriting the file
//   • Intended as the reference reader for NinjaTrader / external tools
// ============================================================================

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::mmf::{MMF_PATH, MMF_SIZE};

// ============================================================================
// SNAPSHOT MODEL — PARSED HUD STATE
// ============================================================================
#[derive(Clone, Debug)]
pub struct SovereignHudSnapshot {
    pub iso: String,
    pub latency: f64,
    pub jitter: String,
    pub agency: i32,
    pub verdict: String,
}

// ============================================================================
// PUBLIC API — READ + PARSE HUD SNAPSHOT
// Purpose:
//   • Read the fixed-size MMF backing file (SOVEREIGN_HUD_STATE)
//   • Interpret ASCII payload written by the sovereign engine
//   • Return a parsed SovereignHudSnapshot or an error
//   • Never mutate or truncate the file
// ============================================================================
pub fn read_hud_snapshot() -> Result<SovereignHudSnapshot, String> {
    if !Path::new(MMF_PATH).exists() {
        return Err(format!("MMF backing file not found: {}", MMF_PATH));
    }

    let mut file = File::open(MMF_PATH)
        .map_err(|e| format!("Failed to open MMF backing file: {e}"))?;

    // Ensure we read exactly MMF_SIZE bytes (or less if file is smaller)
    let mut buf = vec![0u8; MMF_SIZE];
    let bytes_read = file
        .read(&mut buf)
        .map_err(|e| format!("Failed to read MMF backing file: {e}"))?;

    // Reset cursor for any other readers that might expect it
    let _ = file.seek(SeekFrom::Start(0));

    // Interpret as ASCII, stop at first NUL
    let slice = &buf[..bytes_read];
    let nul_pos = slice.iter().position(|b| *b == 0).unwrap_or(bytes_read);
    let ascii = String::from_utf8_lossy(&slice[..nul_pos]);

    parse_payload(&ascii)
}

// ============================================================================
// INTERNAL — PARSE ASCII PAYLOAD
// Expected format (newline-delimited, key=value):
//   ISO=2026-05-23T00:00:00Z
//   LATENCY=0.003
//   JITTER=stable
//   AGENCY=92
//   VERDICT=CLEARED
// ============================================================================
fn parse_payload(payload: &str) -> Result<SovereignHudSnapshot, String> {
    let mut iso = None;
    let mut latency = None;
    let mut jitter = None;
    let mut agency = None;
    let mut verdict = None;

    for line in payload.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.splitn(2, '=');
        let key = parts.next().unwrap_or("").trim();
        let value = parts.next().unwrap_or("").trim();

        match key {
            "ISO" => iso = Some(value.to_string()),
            "LATENCY" => {
                let parsed = value
                    .parse::<f64>()
                    .map_err(|e| format!("Failed to parse LATENCY: {e}"))?;
                latency = Some(parsed);
            }
            "JITTER" => jitter = Some(value.to_string()),
            "AGENCY" => {
                let parsed = value
                    .parse::<i32>()
                    .map_err(|e| format!("Failed to parse AGENCY: {e}"))?;
                agency = Some(parsed);
            }
            "VERDICT" => verdict = Some(value.to_string()),
            _ => {
                // Unknown key — ignore, but do not fail
            }
        }
    }

    Ok(SovereignHudSnapshot {
        iso: iso.ok_or("Missing ISO field in MMF payload")?,
        latency: latency.ok_or("Missing LATENCY field in MMF payload")?,
        jitter: jitter.ok_or("Missing JITTER field in MMF payload")?,
        agency: agency.ok_or("Missing AGENCY field in MMF payload")?,
        verdict: verdict.ok_or("Missing VERDICT field in MMF payload")?,
    })
}
