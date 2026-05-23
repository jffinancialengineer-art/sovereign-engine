// ============================================================================
// SUPERHIGHWAY — JITTER DISTRIBUTION PANEL
// File: panels/jitter_distribution.rs
// Purpose:
//   • Visualize jitter stability vs chaos
//   • Show spread and clustering of timing variance
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Jitter Distribution");
        ui.label("Skeleton panel — plot jitter spread here.");
        ui.monospace(format!("Current jitter: {}", view.jitter));
    });
}
