use super::Dialog;

/// Help ▸ About GridCraft: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.heading(crate::channel::name());
            ui.label(format!("Version {}", crate::channel::version()));
            if let Some(commit) = crate::channel::commit() {
                ui.label(egui::RichText::new(format!("Built from {commit}")).small());
            }
            ui.add_space(4.0);
            ui.label("A free spreadsheet editor that runs in your browser. It is a modified version based on GridCraft, an open-source project by the ArtCraft team and contributors, used under the MIT and Apache-2.0 licences. Not affiliated with or endorsed by the ArtCraft team.");
            ui.hyperlink_to("utilikit.eu/spreadsheet-editor", "https://utilikit.eu/spreadsheet-editor/");
            ui.hyperlink_to("Open-source project (GridCraft)", "https://github.com/storytold/gridcraft");
        }
    }
}
