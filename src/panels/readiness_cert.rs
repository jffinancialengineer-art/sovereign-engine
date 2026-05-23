// ============================================================================
// SUPERHIGHWAY — READINESS CERTIFICATION PANEL
// File: panels/readiness_cert.rs
// Purpose:
//   • Provide a single, decision-grade readiness verdict
//   • Summarize multiple subsystems into a clear ENTER / DO NOT ENTER signal
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Readiness Certification");

        ui.monospace(format!("Verdict: {}", view.verdict));
        ui.monospace(format!("Reason: {}", view.verdict_reason));

        ui.separator();
        ui.label("Skeleton panel — later: badges, thresholds, and gating summary.");
    });
}
