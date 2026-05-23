// ============================================================================
// SUPERHIGHWAY — STATE VIEW SNAPSHOT
// File: state_view.rs
// Version: v0.1.0 (Skeleton)
// Purpose:
//   • Provide a clean, immutable snapshot for all cockpit panels
//   • Decouple raw MMF parsing from UI rendering
//   • Aggregate all biological + system metrics into one struct
//   • Ensure deterministic, read-only access for the SuperHighway
// ============================================================================

#[derive(Clone, Debug)]
pub struct StateView {
    // -----------------------------------------------------------------------
    // CORE METRICS (direct from Sovereign Engine MMF)
    // -----------------------------------------------------------------------
    pub iso5: String,          // Immune system integrity
    pub latency: f32,          // Neural conduction speed
    pub jitter: String,        // Synaptic stability
    pub agency: i32,           // Executive function
    pub entropy: f32,          // Metabolic disorder index
    pub verdict: String,       // CLEARED / DO NOT TRADE
    pub verdict_reason: String,

    // -----------------------------------------------------------------------
    // SYSTEM METRICS (machine organism vitals)
    // -----------------------------------------------------------------------
    pub cpu_load_pct: f32,     // Metabolic load
    pub processes: Vec<ProcessInfo>, // Organ activity table

    // -----------------------------------------------------------------------
    // GATING SIGNALS (reflex arcs)
    // -----------------------------------------------------------------------
    pub gates: Vec<GateSignal>, // Individual pass/fail checks

    // -----------------------------------------------------------------------
    // FUTURE EXTENSIONS (trendlines, history, etc.)
    // -----------------------------------------------------------------------
    pub iso5_history: Vec<f32>,
    pub entropy_history: Vec<f32>,
    pub agency_history: Vec<i32>,
    pub latency_samples: Vec<f32>,
    pub jitter_samples: Vec<f32>,
}

// ============================================================================
// PROCESS INFO — "Organ Activity"
// ============================================================================
#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub name: String,
    pub cpu_pct: f32,
    pub mem_mb: u32,
}

// ============================================================================
// GATE SIGNAL — "Reflex Arc"
// ============================================================================
#[derive(Clone, Debug)]
pub struct GateSignal {
    pub name: String,
    pub passed: bool,
}

// ============================================================================
// DEFAULT SNAPSHOT (used when MMF is missing or unreadable)
// ============================================================================
impl Default for StateView {
    fn default() -> Self {
        Self {
            iso5: "UNKNOWN".into(),
            latency: 0.0,
            jitter: "unknown".into(),
            agency: 0,
            entropy: 0.0,
            verdict: "UNKNOWN".into(),
            verdict_reason: "No data".into(),

            cpu_load_pct: 0.0,
            processes: vec![],

            gates: vec![],

            iso5_history: vec![],
            entropy_history: vec![],
            agency_history: vec![],
            latency_samples: vec![],
            jitter_samples: vec![],
        }
    }
}
