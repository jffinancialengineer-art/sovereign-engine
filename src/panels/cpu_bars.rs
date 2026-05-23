// ============================================================================
// SUPERHIGHWAY — CPU LOAD BARS PANEL
// File: panels/cpu_bars.rs
// Purpose:
//   • Show per-core or aggregate CPU load as bars
//   • Represent metabolic load of the system
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("CPU Load");
        ui.label("Skeleton panel — draw CPU bars here.");
        ui.monospace(format!("CPU load: {:.1}%", view.cpu_load_pct));
    });
}
