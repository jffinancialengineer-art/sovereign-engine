// ============================================================================
// SUPERHIGHWAY — LATENCY HISTOGRAM PANEL
// File: panels/latency_histogram.rs
// Purpose:
//   • Show distribution of recent latency samples
//   • Indicate shifts from low-latency to degraded bands
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Latency Histogram");
        ui.label("Skeleton panel — draw histogram bars here.");
        ui.monospace(format!("Current latency: {:.6}", view.latency));
    });
}
