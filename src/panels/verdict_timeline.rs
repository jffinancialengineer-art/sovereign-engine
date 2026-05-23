// ============================================================================
// SUPERHIGHWAY — VERDICT TIMELINE PANEL
// File: panels/verdict_timeline.rs
// Purpose:
//   • Show historical readiness / verdict states over time
//   • Provide a quick visual of good→bad→good transitions
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Verdict Timeline");
        ui.label("Skeleton panel — hook to historical log later.");
        ui.monospace(format!("Current verdict: {}", view.verdict));
    });
}
