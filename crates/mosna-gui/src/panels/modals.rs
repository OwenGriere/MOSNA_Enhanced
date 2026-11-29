//! The two modal dialogs: the mandatory working directory, and notices.

use crate::app::MosnaApp;
use crate::theme;

/// Draw whichever modal is due.
pub fn show(app: &mut MosnaApp, ctx: &egui::Context) {
    if let Some(message) = app.notice.clone() {
        egui::Window::new("MOSNA")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(message).color(theme::TEXT));
                ui.add_space(8.0);
                if ui.button("OK").clicked() {
                    app.notice = None;
                }
            });
        return;
    }

    // Before a niche analysis is queued: how much memory it will take.
    if app.memory_gate.is_some() {
        memory_gate(app, ctx);
        return;
    }

    // Before the sensitivity screen opens: the settings every run of a grid
    // will share, and what is missing from them.
    if app.sweep_gate.is_some() {
        sweep_gate(app, ctx);
        return;
    }

    // The Python asks for the working directory before anything else and closes
    // if the user declines; the same requirement is expressed as a modal that
    // cannot be dismissed without choosing.
    if app.needs_working_dir {
        egui::Window::new("Choose a working directory")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "MOSNA writes its results into a working directory.\n\
                         Choose one to continue.",
                    )
                    .color(theme::TEXT),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let button = egui::Button::new(
                        egui::RichText::new("Choose…")
                            .color(theme::TEXT_INVERSE)
                            .strong(),
                    )
                    .fill(theme::ACCENT);
                    if ui.add(button).clicked() {
                        if let Some(directory) = rfd::FileDialog::new()
                            .set_title("Choose working directory")
                            .pick_folder()
                        {
                            app.set_working_dir(directory);
                        }
                    }
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
    }
}

/// Confirm the settings a sweep will be built on, before it is built.
///
/// # Why it is shown even when nothing is wrong
///
/// Every run of a grid reads the same General settings, so one of them wrong is
/// a grid that fails from end to end — eighty-four runs in a few seconds,
/// reporting a count and nothing else. They are also the settings the user is
/// least likely to have looked at recently: they were chosen once, on another
/// screen, possibly in another session.
///
/// One glance before minutes of work is cheap. A dialog that only appeared when
/// something was already wrong would not have been.
fn sweep_gate(app: &mut MosnaApp, ctx: &egui::Context) {
    let Some(gate) = app.sweep_gate.clone() else {
        return;
    };

    egui::Window::new("Sensitivity analysis")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new("Do you confirm these settings?")
                    .color(theme::TEXT)
                    .size(theme::size::HEADING)
                    .strong(),
            );
            ui.label(
                egui::RichText::new("Every run of the grid will share them.")
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(10.0);

            egui::Grid::new("sweep_gate_summary")
                .striped(true)
                .spacing(egui::vec2(14.0, 4.0))
                .show(ui, |ui| {
                    for (name, value) in &gate.summary {
                        ui.label(egui::RichText::new(name).color(theme::TEXT_MUTED));
                        setting(ui, name, value);
                        ui.end_row();
                    }
                });

            if !gate.is_ready() {
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Fill these in on the main screen first:")
                        .color(theme::LOG_WARNING)
                        .strong(),
                );
                for problem in &gate.problems {
                    ui.label(egui::RichText::new(format!("• {problem}")).color(theme::LOG_WARNING));
                }
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    app.sweep_gate = None;
                }
                let go = egui::Button::new(
                    egui::RichText::new("Continue")
                        .color(theme::TEXT_INVERSE)
                        .strong(),
                )
                .fill(theme::ACCENT);
                if ui
                    .add_enabled(gate.is_ready(), go)
                    .on_disabled_hover_text("Some of the settings above are still empty")
                    .clicked()
                {
                    app.enter_sweep_screen();
                }
            });
        });
}

/// One setting's value, abbreviated when it is a long list.
///
/// `Column to aggregate` on a real cohort is thirty-four phenotypes. Spelt out,
/// they push the five other settings this dialog exists to show off the screen.
/// Past three the count stands in for them and the names are one click away —
/// the rule the main interface's column picker already follows, so the two read
/// alike.
fn setting(ui: &mut egui::Ui, name: &str, value: &crate::model::sweep::SettingValue) {
    let caption = value.caption();
    let colour = if value.is_missing() {
        theme::LOG_WARNING
    } else {
        theme::TEXT
    };

    if !value.is_abbreviated() {
        ui.label(egui::RichText::new(caption).color(colour));
        return;
    }

    // Stays open until the reader clicks away: scrolling thirty-four names is
    // not something to be interrupted by the list closing itself.
    crate::panels::multi_select(
        ui,
        format!("sweep_gate_{name}"),
        egui::RichText::new(caption).color(colour),
        None,
        |ui| {
            // Names only: nothing here is chosen, the dialog is confirming what
            // was chosen elsewhere.
            egui::ScrollArea::vertical()
                .max_height(240.0)
                .show(ui, |ui| {
                    for item in value.items() {
                        ui.label(egui::RichText::new(item).color(theme::TEXT));
                    }
                });
        },
    );
}

/// The memory a niche analysis will need, to be confirmed before it is queued.
///
/// # Why it asks
///
/// A cohort of millions of cells over thousands of columns can need more memory
/// than the machine has, and a run that runs out is not an error message: it is
/// a machine that swaps until it is unusable, or a process the system kills
/// half-way. The settings that decide it — the number of variable features, the
/// mode, the neighbours — are on this screen, so this is where to say so.
fn memory_gate(app: &mut MosnaApp, ctx: &egui::Context) {
    use crate::model::memory::MemoryGate;
    use mosna_core::memory::human;

    if let Some(gate) = &mut app.memory_gate {
        gate.poll();
    }
    let mut cancel = false;
    let mut launch = false;

    egui::Window::new("Niche Analysis — memory")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            let Some(gate) = &app.memory_gate else { return };
            match gate {
                MemoryGate::Estimating { .. } => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(egui::RichText::new("Counting the cohort…").color(theme::TEXT));
                    });
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                MemoryGate::Failed { error, .. } => {
                    ui.label(
                        egui::RichText::new("The memory could not be estimated:")
                            .color(theme::LOG_WARNING)
                            .strong(),
                    );
                    ui.label(egui::RichText::new(error).color(theme::TEXT));
                }
                MemoryGate::Ready { report, .. } => {
                    let estimate = &report.estimate;
                    ui.label(
                        egui::RichText::new(format!(
                            "Estimated peak memory: up to {}",
                            human(estimate.upper_bound)
                        ))
                        .color(theme::TEXT)
                        .size(theme::size::HEADING)
                        .strong(),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{} cells in {} samples. An upper estimate: the largest phase, \
                             +25 % and the process itself.",
                            report.cells, report.samples
                        ))
                        .color(theme::TEXT_MUTED),
                    );
                    if let Some(note) = &report.note {
                        ui.label(egui::RichText::new(note).color(theme::TEXT_MUTED));
                    }
                    for mode in &estimate.modes {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} — {} cells × {} feature columns",
                                mode.name, mode.cells, mode.feature_columns
                            ))
                            .color(theme::TEXT)
                            .strong(),
                        );
                        let peak = mode.peak().label.clone();
                        egui::Grid::new(format!("memory_{}", mode.name))
                            .striped(true)
                            .spacing(egui::vec2(14.0, 3.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("Feature table and ids (held throughout)")
                                        .color(theme::TEXT_MUTED),
                                );
                                ui.label(
                                    egui::RichText::new(human(mode.resident)).color(theme::TEXT),
                                );
                                ui.end_row();
                                for phase in &mode.phases {
                                    let text = egui::RichText::new(&phase.label);
                                    let text = if phase.label == peak {
                                        text.color(theme::TEXT).strong()
                                    } else {
                                        text.color(theme::TEXT_MUTED)
                                    };
                                    ui.label(text);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "+{} → {}",
                                            human(phase.transient),
                                            human(phase.total)
                                        ))
                                        .color(theme::TEXT),
                                    );
                                    ui.end_row();
                                }
                            });
                    }
                    ui.add_space(8.0);
                    match report.system {
                        Some((available, total)) => {
                            let line = format!(
                                "This machine: {} available of {}.",
                                human(available),
                                human(total)
                            );
                            if report.exceeds_available() {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{line} The run may not fit: lower n_variable_features, \
                                         or run it on a larger machine."
                                    ))
                                    .color(theme::LOG_WARNING)
                                    .strong(),
                                );
                            } else {
                                ui.label(egui::RichText::new(line).color(theme::TEXT_MUTED));
                            }
                        }
                        None => {
                            ui.label(
                                egui::RichText::new(
                                    "This machine does not report its free memory.",
                                )
                                .color(theme::TEXT_MUTED),
                            );
                        }
                    }
                }
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
                let ready = !matches!(gate, MemoryGate::Estimating { .. });
                let go = egui::Button::new(
                    egui::RichText::new("Launch")
                        .color(theme::TEXT_INVERSE)
                        .strong(),
                )
                .fill(theme::ACCENT);
                if ui
                    .add_enabled(ready, go)
                    .on_disabled_hover_text("Still counting the cohort")
                    .clicked()
                {
                    launch = true;
                }
            });
        });

    if cancel {
        app.memory_gate = None;
    } else if launch {
        app.confirm_memory_gate();
    }
}
