// ============================================================================
// SUPERHIGHWAY — GATING SIGNALS PANEL
// File: panels/gating_signals.rs
// Purpose:
//   • Show individual gating conditions (pass/fail)
//   • Represent reflex arcs that allow or block trading
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Gating Signals");
        ui.label("Skeleton panel — list gating checks here.");

        for gate in &view.gates {
            let status = if gate.passed { "PASS" } else { "FAIL" };
            ui.monospace(format!("{} — {}", gate.name, status));
        }
    });
}
