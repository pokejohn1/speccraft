//! Specs › Print / Export (W13): the whole project or chosen sections, to PDF or Word, as one
//! combined file or a file per section. Added by the Speccraft fork; not part of the original
//! WordCraft.
//!
//! The window ticks the project's included sections to start with; All, None and a division
//! change the ticks. Export runs Project Manual (combined) or Publish (one file each) with the
//! ticked sections, into the project's Published folder.

use egui::{RichText, Ui};
use serde_json::{Value, json};

use crate::WordApp;
use crate::theme::Tokens;

/// The window's choices.
#[derive(Clone, Debug)]
pub(crate) struct ExportForm {
    /// (file, number, title, ticked).
    sections: Vec<(String, String, String, bool)>,
    combined: bool,
    contents: bool,
    format: String,
    /// The last export's folder, for Open Folder.
    done: Option<String>,
}

impl ExportForm {
    pub(crate) fn new(app: &WordApp) -> ExportForm {
        let info = app.speccraft.info.clone().unwrap_or(Value::Null);
        let sections = super::rows(&info).into_iter().filter(|r| r.exists).map(|r| (r.file, r.number, r.title, r.included)).collect();
        let format = if app.speccraft.publish_format.is_empty() { "pdf".to_string() } else { app.speccraft.publish_format.clone() };
        ExportForm { sections, combined: true, contents: true, format, done: None }
    }

    fn ticked(&self) -> Vec<String> {
        self.sections.iter().filter(|s| s.3).map(|s| s.0.clone()).collect()
    }

    /// The command and its parameters for Export.
    fn request(&self) -> (&'static str, Value) {
        let files = self.ticked();
        if self.combined {
            ("ui.spec.manual", json!({"files": files, "format": self.format, "contents": self.contents}))
        } else {
            ("ui.spec.publish", json!({"files": files, "format": self.format}))
        }
    }
}

/// Run the export the form describes.
fn export(app: &mut WordApp, form: &ExportForm) -> Result<Value, String> {
    if form.ticked().is_empty() {
        return Err(tl!("Tick at least one section").to_string());
    }
    let (cmd, args) = form.request();
    app.run(cmd, args)
}

/// The Print / Export window, while open.
pub(crate) fn show(app: &mut WordApp, ctx: &egui::Context) {
    let Some(mut form) = app.speccraft.export.take() else { return };
    let mut open = true;
    let mut go = false;
    let mut open_folder = false;
    egui::Window::new(tl!("Print / Export Project"))
        .id(egui::Id::unique("spec_export_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(420.0)
        .show(ctx, |ui| body(ui, &mut form, &mut go, &mut open_folder, &mut app.speccraft.publish_form));
    if go {
        match export(app, &form) {
            Ok(_) => {
                let project = super::project_path(app).unwrap_or_default();
                let dir = std::path::Path::new(&project).parent().map(|d| d.join("Published"));
                form.done = dir.map(|d| d.to_string_lossy().into_owned());
            }
            Err(e) => app.status(e),
        }
    }
    if open_folder && let Some(dir) = &form.done {
        ctx.open_url(egui::OpenUrl::new_tab(format!("file://{dir}")));
    }
    if open {
        app.speccraft.export = Some(form);
    }
}

fn body(ui: &mut Ui, form: &mut ExportForm, go: &mut bool, open_folder: &mut bool, publish_form: &mut wordcraft_engine::cmd::spec::forms::Form) {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(tl!("Sections")).strong());
    ui.horizontal_wrapped(|ui| {
        if ui.small_button(tl!("All")).clicked() {
            form.sections.iter_mut().for_each(|s| s.3 = true);
        }
        if ui.small_button(tl!("None")).clicked() {
            form.sections.iter_mut().for_each(|s| s.3 = false);
        }
        let mut divisions: Vec<String> = form.sections.iter().map(|s| super::division(&s.1)).filter(|d| !d.is_empty()).collect();
        divisions.dedup();
        ui.menu_button(RichText::new(tl!("Division")).small(), |ui| {
            for d in divisions {
                let name = wordcraft_engine::cmd::spec::library::division_name(&d);
                if ui.button(format!("{d} {name}")).on_hover_text(tl!("Tick only this division's sections")).clicked() {
                    form.sections.iter_mut().for_each(|s| s.3 = super::division(&s.1) == d);
                    ui.close();
                }
            }
        });
        let n = form.ticked().len().to_string();
        let all = form.sections.len().to_string();
        ui.label(RichText::new(crate::i18n::fmt(tl!("{n} of {all} ticked"), &[("n", &n), ("all", &all)])).small().color(t.text_dim));
    });
    egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
        if form.sections.is_empty() {
            ui.label(RichText::new(tl!("The project has no sections yet")).small().color(t.text_dim));
        }
        for (_, number, title, ticked) in form.sections.iter_mut() {
            ui.checkbox(ticked, format!("{number}  {}", super::title_case(title)));
        }
    });
    ui.separator();
    ui.label(RichText::new(tl!("As")).strong());
    ui.radio_value(&mut form.combined, true, tl!("One combined file (project manual)"));
    ui.add_enabled_ui(form.combined, |ui| {
        ui.indent("spec_export_contents", |ui| {
            ui.checkbox(&mut form.contents, tl!("Table of contents first"));
        });
    });
    ui.radio_value(&mut form.combined, false, tl!("One file per section"));
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tl!("Format")).strong());
        ui.radio_value(&mut form.format, "pdf".to_string(), tl!("PDF"));
        ui.radio_value(&mut form.format, "docx".to_string(), tl!("Word"));
        ui.radio_value(&mut form.format, "both".to_string(), tl!("PDF and Word"));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tl!("Form")).strong());
        super::outline::form_choice(ui, "spec_export_form", publish_form);
    });
    ui.label(
        RichText::new(tl!(
            "Saved in the Published folder beside the project file. Print options (draft, odd pages, attachments…) are the project's."
        ))
        .small()
        .color(t.text_dim),
    );
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        *go = ui.add_enabled(!form.ticked().is_empty(), egui::Button::new(tl!("Export"))).clicked();
        if form.done.is_some() {
            ui.label(RichText::new(tl!("Done")).small().color(t.green));
            *open_folder = ui.small_button(tl!("Open Folder")).clicked();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_asks_for_the_ticked_sections() {
        let mut f = ExportForm {
            sections: vec![
                ("079200.docx".into(), "07 9200".into(), "JOINT SEALANTS".into(), true),
                ("092900.docx".into(), "09 2900".into(), "GYPSUM BOARD".into(), false),
            ],
            combined: true,
            contents: false,
            format: "docx".into(),
            done: None,
        };
        assert_eq!(f.request(), ("ui.spec.manual", json!({"files": ["079200.docx"], "format": "docx", "contents": false})));
        f.combined = false;
        f.sections[1].3 = true;
        assert_eq!(f.request(), ("ui.spec.publish", json!({"files": ["079200.docx", "092900.docx"], "format": "docx"})));
        // The window draws.
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let mut form = wordcraft_engine::cmd::spec::forms::Form::default();
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let (mut go, mut open) = (false, false);
            body(ui, &mut f, &mut go, &mut open, &mut form);
        });
        out.drop_without_applying_deltas();
    }
}
