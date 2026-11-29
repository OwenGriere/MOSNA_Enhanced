//! The working-directory bar.

use crate::app::MosnaApp;
use crate::docs::Language;
use crate::theme;

/// Draw the bar carrying the working directory and its picker.
pub fn show(app: &mut MosnaApp, ui: &mut egui::Ui) {
    egui::containers::Panel::top("top_bar")
        .frame(
            egui::Frame::new()
                .fill(theme::BACKGROUND)
                .inner_margin(egui::Margin::symmetric(14, 9)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Top left, before anything else: which of the two MOSNA
                // interfaces this window is.
                crate::panels::badge::show(ui);

                let text = match app.working_dir() {
                    Some(path) => format!("Working directory: {}", path.display()),
                    None => "Working directory: not set".to_string(),
                };
                ui.label(
                    egui::RichText::new(text)
                        .color(theme::TEXT_MUTED)
                        .size(theme::size::BODY),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Right to left: the language wheel first, so it sits to
                    // the right of the working-directory button.
                    language_menu(app, ui);

                    let button = egui::Button::new(
                        egui::RichText::new("📁 Set working dir")
                            .color(theme::TEXT_INVERSE)
                            .size(theme::size::LABEL)
                            .strong(),
                    )
                    .fill(theme::ACCENT)
                    .corner_radius(egui::CornerRadius::same(4));

                    if ui
                        .add_sized([210.0, theme::MIN_INTERACT_HEIGHT], button)
                        .clicked()
                    {
                        if let Some(directory) = rfd::FileDialog::new()
                            .set_title("Choose working directory")
                            .pick_folder()
                        {
                            app.set_working_dir(directory);
                        }
                    }
                });
            });
        });
}

/// The ⚙ menu choosing the language of the hover hints and of the manual —
/// one setting for both, so the manual's own toggle stays in step with it.
fn language_menu(app: &mut MosnaApp, ui: &mut egui::Ui) {
    let current = app.manual.language;
    let wheel = egui::RichText::new(format!("⚙ {}", current.code()))
        .color(theme::ACCENT_STRONG)
        .size(theme::size::LABEL)
        .strong();
    ui.menu_button(wheel, |ui| {
        for language in [Language::French, Language::English] {
            if ui
                .selectable_label(current == language, language.label())
                .clicked()
            {
                app.manual.language = language;
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(match current {
        Language::French => "Langue des infobulles et de la documentation",
        Language::English => "Language of the hints and of the manual",
    });
}
