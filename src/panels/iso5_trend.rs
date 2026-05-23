// ============================================================================
// SUPERHIGHWAY — ISO-5 TREND PANEL
// File: panels/iso5_trend.rs
// Purpose:
//   • Visualize ISO-5 (environmental / immune integrity) over time
//   • Indicate recovery vs degradation phases
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("ISO-5 Trend");
        ui.label("Skeleton panel — plot ISO-5 history here.");
        ui.monospace(format!("Current ISO-5: {}", view.iso5));
    });
}
