// ============================================================================
// SUPERHIGHWAY — PROCESS TABLE PANEL
// File: panels/process_table.rs
// Purpose:
//   • List key processes and their resource usage
//   • Represent organ activity in the machine organism
// ============================================================================

use eframe::egui;
use crate::state_view::StateView;

pub fn render(ui: &mut egui::Ui, view: &StateView) {
    ui.group(|ui| {
        ui.heading("Process Table");
        ui.label("Skeleton panel — list processes here.");

        for proc in &view.processes {
            ui.monospace(format!(
                "{}  | CPU: {:>4.1}%  | Mem: {:>6} MB",
                proc.name, proc.cpu_pct, proc.mem_mb
            ));
        }
    });
}
