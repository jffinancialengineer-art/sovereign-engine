// ============================================================================
// SUPERHIGHWAY — COCKPIT APPLICATION
// File: app.rs
// Version: v0.1.0 (Skeleton)
// Purpose:
//   • Orchestrate the SuperHighway cockpit layout
//   • Pull a fresh StateView snapshot each frame
//   • Route data into all diagnostic panels
//   • Keep behavior deterministic and read-only
// ============================================================================

use eframe::egui;

use crate::mmf_reader::read_snapshot;
use crate::state_view::StateView;
use crate::panels::{
    verdict_timeline,
    iso5_trend,
    entropy_trend,
    latency_histogram,
    jitter_distribution,
    cpu_bars,
    process_table,
    readiness_cert,
    agency_trend,
    gating_signals,
};

// ---------------------------------------------------------------------------
// APP STRUCT
// ---------------------------------------------------------------------------
pub struct SuperHighwayApp;

impl SuperHighwayApp {
    pub fn new() -> Self {
        Self
    }
}

// ---------------------------------------------------------------------------
// MAIN UPDATE LOOP — COCKPIT LAYOUT
// ---------------------------------------------------------------------------
impl eframe::App for SuperHighwayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Single immutable snapshot for this frame
        let snapshot: StateView = read_snapshot();

        // Top: verdict timeline (history / big picture)
        egui::TopBottomPanel::top("verdict_timeline").show(ctx, |ui| {
            verdict_timeline::render(ui, &snapshot);
        });

        // Left: core biological trends
        egui::SidePanel::left("left_metrics")
            .resizable(true)
            .show(ctx, |ui| {
                iso5_trend::render(ui, &snapshot);
                entropy_trend::render(ui, &snapshot);
                latency_histogram::render(ui, &snapshot);
                jitter_distribution::render(ui, &snapshot);
            });

        // Right: agency + gating (decision layer)
        egui::SidePanel::right("right_metrics")
            .resizable(true)
            .show(ctx, |ui| {
                agency_trend::render(ui, &snapshot);
                gating_signals::render(ui, &snapshot);
                cpu_bars::render(ui, &snapshot);
            });

        // Center: readiness + process table (organism status)
        egui::CentralPanel::default().show(ctx, |ui| {
            readiness_cert::render(ui, &snapshot);
            ui.separator();
            process_table::render(ui, &snapshot);
        });
    }
}
