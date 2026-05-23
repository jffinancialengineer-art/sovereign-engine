// ============================================================================
// SUPERHIGHWAY — ENTROPY TREND PANEL
// File: panels/entropy_trend.rs
// Purpose:
//   • Track systemic entropy (order vs disorder) over time
//   • Highlight rising disorder and stabilization phases
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Entropy Trend");
        ui.label("Skeleton panel — plot entropy curve here.");
        ui.monospace(format!("Current entropy: {:.3}", view.entropy));
    });
}
