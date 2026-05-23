// ============================================================================
// SOVEREIGN ENGINE — STATE MODEL
// File: state.rs
// Version: v26.4.8
// Purpose:
//   • Define the canonical SovereignState snapshot structure
//   • Provide deterministic, audit‑ready fields for HUD + MMF + logging
//   • Expose a constructor for clean instantiation from engine modules
//   • Maintain strict forensic clarity and zero‑entropy data modeling
// ============================================================================

#[derive(Clone, Debug)]
pub struct SovereignState {
    pub iso_stamp: String,        // ISO‑8601 timestamp of snapshot
    pub latency_penalty: f64,     // Computed latency penalty (normalized)
    pub jitter: String,           // Jitter classification (stable / volatile)
    pub agency_score: i32,        // Sovereign agency score (0–100)
}

// ============================================================================
// IMPLEMENTATION — CONSTRUCTOR
// Purpose:
//   • Provide a clean, explicit constructor for SovereignState
//   • Avoid ad‑hoc struct literals scattered across the codebase
//   • Maintain forensic clarity and auditability
// ============================================================================
impl SovereignState {
    pub fn new(iso_stamp: &str, latency_penalty: f64, jitter: &str, agency_score: i32) -> Self {
        Self {
            iso_stamp: iso_stamp.to_string(),
            latency_penalty,
            jitter: jitter.to_string(),
            agency_score,
        }
    }
}
