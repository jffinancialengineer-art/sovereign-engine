// ============================================================================
// SUPERHIGHWAY — AGENCY TRAJECTORY PANEL
// File: panels/agency_trend.rs
// Purpose:
//   • Track executive function / agency over time
//   • Show collapse vs recovery phases
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Agency Trajectory");
        ui.label("Skeleton panel — plot agency curve here.");
        ui.monospace(format!("Current agency: {}", view.agency));
    });
}
