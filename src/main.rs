// ============================================================================
// SUPERHIGHWAY — ENTRYPOINT (COCKPIT EXECUTABLE)
// File: main.rs
// Version: v0.1.0
// Purpose:
//   • Launch the SuperHighway cockpit application
//   • Configure viewport, window size, and title
//   • Wire all modules cleanly and sovereignly
// ============================================================================

// ---------------------------------------------------------------------------
// MODULE MAP
// ---------------------------------------------------------------------------
mod app;           // src/app/
mod panels;        // src/panels/
mod state_view;    // src/state_view.rs
mod mmf_reader;    // src/mmf_reader.rs

// ---------------------------------------------------------------------------
// IMPORTS
// ---------------------------------------------------------------------------
use app::app::SuperHighwayApp;
use eframe::egui::ViewportBuilder;

// ---------------------------------------------------------------------------
// MAIN — EXECUTABLE ENTRYPOINT
// ---------------------------------------------------------------------------
fn main() -> eframe::Result<()> {
    // Configure cockpit window
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1600.0, 900.0])
            .with_title("SuperHighway Cockpit"),
        ..Default::default()
    };

    // Launch cockpit
    eframe::run_native(
        "SuperHighway",
        options,
        Box::new(|_cc| Box::new(SuperHighwayApp::new())),
    )
}
