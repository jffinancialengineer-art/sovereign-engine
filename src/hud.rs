// ============================================================================
// SOVEREIGN ENGINE — HUD RENDER + MMF WRITER
// File: hud.rs
// Version: v26.4.8
// Purpose:
//   • Render a single-run HUD snapshot to stdout (diagnostic only)
//   • Write SovereignState into a fixed-size memory-mapped file
//       → Contract name: SOVEREIGN_HUD_STATE
//       → Consumer: NinjaTrader / external HUD readers
//   • Guarantee deterministic, audit-ready output
//   • Avoid loops, polling, or long-lived diagnostics
//   • Maintain strict sovereign behavior: one snapshot, then exit
// ============================================================================

use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};
use memmap2::MmapMut;

use crate::state::SovereignState;

// ---------------------------------------------------------------------------
// CONSTANTS — MMF CONTRACT
// ---------------------------------------------------------------------------
// Backing file name for the memory-mapped HUD state
const MMF_PATH: &str = "SOVEREIGN_HUD_STATE";

// Fixed-size buffer (1 KB) — stable contract for external readers
const MMF_SIZE: usize = 1024;

// ---------------------------------------------------------------------------
// PUBLIC API — ENTRYPOINT
// ---------------------------------------------------------------------------
// Called by main.rs during preflight execution.
// Performs two deterministic actions:
//   1. Print HUD snapshot to console
//   2. Write MMF payload for external consumers
// ---------------------------------------------------------------------------
pub fn render_hud(state: &SovereignState) {
    print_hud_to_console(state);
    write_state_to_mmf(state);
}

// ---------------------------------------------------------------------------
// PHASE 1 — CONSOLE HUD SNAPSHOT
// Purpose:
//   • Provide a human-readable snapshot for diagnostics
//   • No loops, no refresh, no GUI — single-run only
// ---------------------------------------------------------------------------
fn print_hud_to_console(state: &SovereignState) {
    println!("HUD Render:");
    println!("ISO Stamp: {}", state.iso_stamp);
    println!("Latency Penalty: {:.3}", state.latency_penalty);
    println!("Jitter: {}", state.jitter);
    println!("Agency Score: {}", state.agency_score);

    let verdict = if state.latency_penalty < 0.005
        && state.jitter == "stable"
        && state.agency_score > 80
    {
        "CLEARED"
    } else {
        "DO NOT TRADE"
    };

    println!("Verdict: {}", verdict);
}

// ---------------------------------------------------------------------------
// PHASE 2 — MEMORY-MAPPED FILE WRITE
// Purpose:
//   • Serialize SovereignState into a fixed-size ASCII payload
//   • Write into a 1 KB MMF for external readers (NT, HUD, etc.)
//   • Guarantee deterministic layout and zero ambiguity
//
// Payload format (ASCII, newline-delimited):
//   ISO=2026-05-23T00:00:00Z
//   LATENCY=0.003
//   JITTER=stable
//   AGENCY=92
//   VERDICT=CLEARED
//
// Remaining bytes are zero-filled.
// ---------------------------------------------------------------------------
fn write_state_to_mmf(state: &SovereignState) {
    let verdict = if state.latency_penalty < 0.005
        && state.jitter == "stable"
        && state.agency_score > 80
    {
        "CLEARED"
    } else {
        "DO NOT TRADE"
    };

    // Construct ASCII payload
    let payload = format!(
        "ISO={}\nLATENCY={:.3}\nJITTER={}\nAGENCY={}\nVERDICT={}\n",
        state.iso_stamp,
        state.latency_penalty,
        state.jitter,
        state.agency_score,
        verdict
    );

    // Open or create backing file
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(MMF_PATH)
        .expect("Failed to open MMF backing file");

    // Ensure fixed-size contract
    file.set_len(MMF_SIZE as u64)
        .expect("Failed to set MMF file length");

    // Map file into memory
    let mut mmap = unsafe { MmapMut::map_mut(&file) }
        .expect("Failed to memory-map MMF file");

    // Zero-fill entire buffer
    for b in mmap.iter_mut() {
        *b = 0;
    }

    // Write payload at start (truncate if needed)
    let bytes = payload.as_bytes();
    let len = bytes.len().min(MMF_SIZE);
    mmap[..len].copy_from_slice(&bytes[..len]);

    // Flush to disk
    mmap.flush().expect("Failed to flush MMF");

    // Reset cursor for external tools that expect it
    let _ = file.seek(SeekFrom::Start(0));
}
