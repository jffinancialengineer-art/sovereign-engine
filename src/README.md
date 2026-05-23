# ============================================================================
# SOVEREIGN ENGINE — FORENSIC OVERVIEW
# File: README.md
# Version: v26.4.8
# Purpose:
#   • Document the sovereign preflight engine architecture
#   • Define module responsibilities and boundaries
#   • Declare the MMF contract for external HUD readers
#   • Provide deterministic, audit-ready operational flow
#   • Serve as the authoritative reference for future maintenance
# ============================================================================

## 1. SYSTEM OVERVIEW
The Sovereign Engine is a deterministic preflight execution layer designed to:
- Render a single-run HUD snapshot
- Write a fixed-size memory-mapped file (MMF) for external consumers
- Append an audit log entry
- Launch the SovereignHook GUI
- Auto-minimize after user confirmation
- Remain alive as a zero-CPU taskbar presence

The system is intentionally minimal, sovereign, and free of telemetry, polling, or drift.

---

## 2. MODULE MAP (FORENSIC)

### `state.rs`
**Purpose:**  
Define the canonical `SovereignState` model and provide a deterministic constructor.

**Guarantees:**  
- Stable field ordering  
- No heap allocations except strings  
- Audit-ready snapshot structure  

---

### `hud.rs`
**Purpose:**  
Render a human-readable HUD snapshot and delegate MMF writing to `mmf.rs`.

**Guarantees:**  
- Single-run output  
- No loops, no GUI refresh  
- Deterministic verdict logic  

---

### `mmf.rs`
**Purpose:**  
Provide the sovereign MMF contract.  
Write ASCII payload into a fixed 1 KB buffer.

**Guarantees:**  
- Zero-filled buffer  
- Truncated writes  
- Deterministic layout  
- External readers can rely on contract stability  

---

### `logging.rs`
**Purpose:**  
Append a single-line audit entry per engine run.

**Guarantees:**  
- Append-only  
- Human-readable  
- No rotation or mutation  

---

### `main.rs`
**Purpose:**  
Orchestrate the entire preflight sequence.

**Phases:**  
1. Build initial state  
2. Render HUD  
3. Write MMF  
4. Log run  
5. Launch GUI  
6. Auto-minimize  
7. Zero-CPU idle  

---

### `nt_reader.rs`
**Purpose:**  
Provide a deterministic reader for the MMF contract (Rust reference implementation).

**Guarantees:**  
- ASCII-safe parsing  
- Graceful handling of missing fields  
- Stable snapshot struct  

---

## 3. MMF CONTRACT (SOVEREIGN_HUD_STATE)

### File:
