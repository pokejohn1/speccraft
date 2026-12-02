//! The Specs ribbon tab and the Sections pane (Speccraft milestone M4). Added by the Speccraft
//! fork; not part of the original WordCraft.
//!
//! The Sections pane shows the open project's sections by division. Clicking one saves the
//! section on screen (if it changed) and shows the other in the same window, so the author works
//! in one program. Everything goes through commands: the engine's `spec.project.*` for the
//! project file, and the UI commands here (`ui.spec.*`) for the pane, so the control channel, MCP
//! and tests can drive it like the mouse does.

use std::path::{Path, PathBuf};

use egui::{RichText, Ui};
use serde_json::{Value, json};

use crate::WordApp;
use crate::file_dialogs::{AfterPick, FileDialogRequest};
use crate::theme::{Tokens, regular, semibold};
use crate::widgets::{big, big_toggle, group};

pub(crate) mod checks;
pub(crate) mod choices;
pub(crate) mod comments_view;
pub(crate) mod export_dialog;
pub(crate) mod furniture_editor;
pub(crate) mod library;
pub(crate) mod manager;
pub(crate) mod marks;
pub(crate) mod outline;
pub(crate) mod overview;
pub(crate) mod project_rules;
pub(crate) mod project_settings;
pub(crate) mod rules_view;
pub(crate) mod tabs;
pub(crate) mod updates;

/// What the Specs tab and Sections pane keep between frames.
#[derive(Default)]
pub struct SpecUi {
    /// The Sections pane is open.
    pub pane_open: bool,
    /// The open project's `.speccraft` file.
    pub project: Option<PathBuf>,
    /// The project as `spec.project.info` last returned it.
    pub info: Option<Value>,
    /// The last `spec.project.validate` result.
    pub findings: Option<Value>,
    /// A file dialog asked for by the pane, waiting for its answer.
    waiting: Option<Pick>,
    /// The Spec Outline pane is open.
    pub outline_open: bool,
    /// The Print / Export window (W13), while open.
    pub(crate) export: Option<export_dialog::ExportForm>,
    /// The paragraph last switched with a click (W9): Shift+click another switches the range.
    pub switch_anchor: Option<String>,
    /// Paragraphs picked in the Spec Outline with Ctrl+click (W9), switched together.
    pub picked: Vec<String>,
    /// The page's spec marks are hidden (Specs › Show Marks off).
    pub hide_marks: bool,
    /// The Spec Outline pane's filter, search text and view.
    pub(crate) filter: outline::Filter,
    pub(crate) search: String,
    pub(crate) view: outline::View,
    /// Caches: the page's marks, `spec.outline`, and the Printed view's pages.
    pub(crate) marks_cache: Option<marks::MarksCache>,
    pub(crate) outline_cache: Option<((u64, u64), Value)>,
    pub(crate) fields_cache: Option<((u64, u64), Value)>,
    pub(crate) origin_cache: Option<((u64, u64), Value)>,
    pub(crate) rules_cache: Option<((u64, u64), Value)>,
    pub(crate) why_cache: Option<((u64, u64, String), Vec<String>)>,
    /// The Rules view's new-rule form.
    pub(crate) rule_form: rules_view::RuleForm,
    /// The Fill-ins view: filters, and text typed but not yet set, by field id.
    pub(crate) open_only: bool,
    pub(crate) printing_only: bool,
    pub(crate) drafts: std::collections::HashMap<String, String>,
    pub(crate) printed: Option<outline::Printed>,
    /// The project information being edited in the Sections pane.
    info_form: Option<InfoForm>,
    /// The Checks view's `spec.check`, per document revision (M10).
    pub(crate) check_cache: Option<((u64, u64), Value)>,
    /// Check Project's accepted findings are listed too.
    pub(crate) show_accepted: bool,
    /// The last Publish or Project Manual stopped at errors: which (the report offers to go
    /// ahead anyway).
    pub(crate) publish_blocked: Option<&'static str>,
    /// The form the Printed view shows, and the form Publish and Project Manual write (M16).
    /// The choice open on the page (M19): field id, where its list shows, and the frame it opened.
    pub(crate) choice_popup: Option<(String, egui::Pos2, u64)>,
    /// What is typed into a choice's blank on the page.
    pub(crate) choice_fill: String,
    /// The header and footer being edited (M21), the standards report and its titles being
    /// edited (M20).
    pub(crate) furniture_form: Option<furniture_editor::FurnitureForm>,
    pub(crate) standards: Option<Value>,
    /// Print Options opens in the Sections pane next time it draws (Specs › Print Options).
    pub(crate) show_print_options: bool,
    /// The files picked when several can be (W8: Add Sections).
    pub(crate) picks: Vec<String>,
    /// The section a PDF is being attached to (M23).
    pub(crate) attach_to: Option<String>,
    /// Comments view (M25): priorities hidden, and whether resolved and closed ones are hidden.
    pub(crate) comment_hidden: std::collections::BTreeSet<String>,
    pub(crate) comment_open_only: bool,
    /// Paragraph view (M26): (paragraph id, project note, tags) being edited.
    pub(crate) para_form: Option<(String, String, String)>,
    /// What Publish and Manual cover (M26): "all", a division's two digits, or "contents".
    pub(crate) publish_scope: String,
    /// Sections open in place of the one on screen instead of in tabs of their own (M26).
    pub(crate) in_place: bool,
    /// Margin columns hidden (M26): M* / U, the rule bar, the review bar.
    pub(crate) hide_origin: bool,
    pub(crate) hide_rule_bars: bool,
    pub(crate) hide_review_bars: bool,
    /// Attachment titles being edited (M26), by file.
    pub(crate) attachment_titles: std::collections::HashMap<String, String>,
    /// Terms view (M26): the search and the values being edited.
    pub(crate) term_search: String,
    pub(crate) term_drafts: std::collections::HashMap<String, String>,
    pub(crate) standard_drafts: std::collections::HashMap<String, (String, String)>,
    pub(crate) print_form: wordcraft_engine::cmd::spec::forms::Form,
    pub(crate) publish_form: wordcraft_engine::cmd::spec::forms::Form,
    /// `spec.short.list`, per revision; the short wording being typed (M16).
    pub(crate) short_cache: Option<((u64, u64), Value)>,
    pub(crate) short_draft: Option<(String, String)>,
    /// What Publish and Project Manual write: `pdf` (default), `docx` or `both` (M13).
    pub(crate) publish_format: String,
    /// Open section tabs, the one used last at the end (M15).
    pub(crate) tab_order: Vec<u64>,
    /// The add form for rules between sections (W3).
    pub(crate) project_rule_form: project_rules::ProjectRuleForm,
    /// The Project Overview pane (M12).
    pub overview: overview::OverviewUi,
    /// The Updates view (M11).
    pub(crate) update: updates::UpdateUi,
    /// The Master Library pane (M9).
    pub library: library::LibraryUi,
}

/// Project information as typed in the Sections pane, before it is saved.
#[derive(Clone, Default)]
struct InfoForm {
    name: String,
    number: String,
    issue: String,
    date: String,
    location: String,
    /// Named values: (name, value).
    values: Vec<(String, String)>,
}

/// What a file dialog the pane asked for is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    OpenProject,
    NewProject,
    AddMaster,
    /// A PDF to attach to the section in `SpecUi::attach_to` (M23).
    AttachPdf,
}

// ---------------------------------------------------------------------------------------------
// Commands

/// The `ui.spec.*` commands (see [`crate::app`]'s `ui_command`).
pub(crate) fn command(app: &mut WordApp, id: &str, p: &Value) -> Result<Value, String> {
    let s = |k: &str| p.get(k).and_then(Value::as_str).map(str::to_string);
    if id.starts_with("ui.spec.library") {
        return library::command(app, id, p);
    }
    if id == "ui.spec.addProjectRule" || id == "ui.spec.removeProjectRule" {
        return project_rules::command(app, id, p);
    }
    if id == "ui.spec.overview" {
        return overview::command(app, p);
    }
    if id.starts_with("ui.spec.update") {
        return updates::command(app, id, p);
    }
    match id {
        "ui.spec.sectionsPane" => {
            app.speccraft.pane_open = p.get("value").and_then(Value::as_bool).unwrap_or(!app.speccraft.pane_open);
            Ok(json!({"open": app.speccraft.pane_open}))
        }
        "ui.spec.outlinePane" => {
            app.speccraft.outline_open = p.get("value").and_then(Value::as_bool).unwrap_or(!app.speccraft.outline_open);
            if let Some(v) = s("view") {
                app.speccraft.view = match v.as_str() {
                    "printed" => outline::View::Printed,
                    "fields" => outline::View::Fields,
                    "rules" => outline::View::Rules,
                    "checks" => outline::View::Checks,
                    "updates" => outline::View::Updates,
                    "comments" | "review" => outline::View::Comments,
                    "paragraph" => outline::View::Paragraph,
                    "terms" => outline::View::Terms,
                    "standards" => outline::View::Standards,
                    _ => outline::View::Outline,
                };
            }
            if p.get("form").is_some() {
                app.speccraft.print_form = wordcraft_engine::cmd::spec::forms::Form::from_params(p).map_err(|e| e.to_string())?;
            }
            Ok(json!({"open": app.speccraft.outline_open}))
        }
        "ui.spec.marks" => {
            let show = p.get("value").and_then(Value::as_bool).unwrap_or(app.speccraft.hide_marks);
            app.speccraft.hide_marks = !show;
            Ok(json!({"shown": show}))
        }
        "ui.spec.units" | "ui.spec.autoSelectNew" => {
            // With a project open, a project setting every section takes (M20); else this section's.
            let value = p.get("value").cloned().unwrap_or(Value::Null);
            let in_project = app.speccraft.project.as_ref().is_some_and(|pr| app.session.path.as_deref().and_then(Path::parent) == pr.parent());
            let (engine, key) = if id == "ui.spec.units" { ("spec.units", "units") } else { ("spec.autoSelectNew", "autoSelectNew") };
            if in_project {
                project_settings::change(app, json!({ key: value }))?;
                Ok(json!({ key: value }))
            } else {
                app.run(engine, json!({"value": value}))
            }
        }
        "ui.spec.commentsReport" => {
            if let Err(e) = save_if_changed(app) {
                app.status(e);
            }
            let path = project_path(app)?;
            let format = s("format").unwrap_or_else(|| "docx".into());
            let r = app.run("spec.project.comments", json!({"path": path, "format": format}))?;
            let n = r.get("count").and_then(Value::as_u64).unwrap_or(0).to_string();
            let file = r.get("path").and_then(Value::as_str).unwrap_or("").to_string();
            app.status(crate::i18n::fmt(tl!("Comments report: {n} comments, {file}"), &[("n", &n), ("file", &file)]));
            Ok(r)
        }
        "ui.spec.printOptions" => {
            app.speccraft.pane_open = true;
            app.speccraft.show_print_options = true;
            Ok(json!({"open": true}))
        }
        "ui.spec.why" => {
            let mut args = json!({});
            if let Some(id) = s("id") {
                args["id"] = json!(id);
            }
            let r = app.run("spec.why", args)?;
            let reasons: Vec<&str> = r["reasons"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            app.status(reasons.join(" "));
            Ok(r)
        }
        "ui.spec.deleteAdded" => {
            // With several paragraphs selected, every added one in the selection (M18).
            let sel = &app.session.sel;
            let body = wordcraft_doc::StoryRef::Body;
            let spans = sel.anchor.story == body && sel.focus.story == body && sel.anchor.path.0.first() != sel.focus.path.0.first();
            let args = match s("id") {
                Some(id) if !spans => json!({"id": id}),
                _ => json!({}),
            };
            let r = app.run("spec.removeParagraph", args)?;
            let n = r["ids"].as_array().map_or(0, Vec::len);
            if r["kept"].as_u64().unwrap_or(0) > 0 {
                app.status(crate::i18n::fmt(
                    tl!("Deleted {n} added paragraphs; master paragraphs in the selection were kept (switch them off instead)"),
                    &[("n", &n.to_string())],
                ));
            }
            Ok(r)
        }
        "ui.spec.openProject" => match s("path") {
            Some(path) => open_project(app, PathBuf::from(path)),
            None => ask(app, Pick::OpenProject),
        },
        "ui.spec.newProject" => match s("path") {
            Some(path) => new_project(app, PathBuf::from(path), s("name")),
            None => ask(app, Pick::NewProject),
        },
        "ui.spec.closeProject" => {
            app.speccraft.project = None;
            app.speccraft.info = None;
            app.speccraft.findings = None;
            Ok(json!({"closed": true}))
        }
        "ui.spec.addSection" => match (s("master"), p.get("masters").and_then(Value::as_array)) {
            (Some(master), _) => add_section(app, &master),
            (None, Some(list)) => {
                let masters: Vec<String> = list.iter().filter_map(Value::as_str).take(500).map(str::to_string).collect();
                add_sections(app, &masters)
            }
            (None, None) => ask(app, Pick::AddMaster),
        },
        "ui.spec.openSection" => {
            let file = s("file").ok_or("`file` must name a section file of the project")?;
            open_section(app, &file)
        }
        "ui.spec.tab" => {
            let tab = p.get("id").and_then(Value::as_u64).ok_or("`id` must be an open tab")?;
            tabs::switch(app, tab)?;
            Ok(json!({"id": tab}))
        }
        "ui.spec.closeTab" => {
            let tab = p.get("id").and_then(Value::as_u64).unwrap_or_else(|| app.session.document_id());
            tabs::close(app, tab)?;
            Ok(json!({"closed": tab, "tabs": app.session.documents().len()}))
        }
        "ui.spec.followReference" => {
            let (number, file) =
                tabs::reference_at_caret(app).ok_or_else(|| tl!("No section is named at the caret (as in \"Section 07 9200\")").to_string())?;
            let file = file.ok_or_else(|| crate::i18n::fmt(tl!("Section {n} is not in this project"), &[("n", &number)]))?;
            open_section(app, &file)
        }
        "ui.spec.goTo" => {
            let file = s("file").ok_or("`file` must name a section file of the project")?;
            let shown = app.session.path.as_deref().and_then(Path::file_name).is_some_and(|n| n.to_string_lossy() == file.as_str());
            if !shown {
                open_section(app, &file)?;
            }
            if let Some(para) = s("para") {
                checks::go_to_para(app, &para)?;
            }
            if let Some(view) = s("view") {
                app.run("ui.spec.outlinePane", json!({"value": true, "view": view}))?;
            }
            Ok(json!({"file": file}))
        }
        "ui.spec.acknowledge" => {
            let path = project_path(app)?;
            let key = p.get("key").and_then(Value::as_str).ok_or("`key` must be a finding's key")?;
            let mut args = json!({"path": path, "key": key, "undo": p.get("undo").and_then(Value::as_bool).unwrap_or(false)});
            if let Some(n) = s("note") {
                args["note"] = json!(n);
            }
            let r = app.run("spec.project.acknowledge", args)?;
            let check = app.run("spec.project.validate", json!({"path": path}))?;
            app.speccraft.findings = Some(check);
            Ok(r)
        }
        "ui.spec.check" => {
            let path = project_path(app)?;
            // It reads the section files: open sections with changes are saved first.
            save_if_changed(app)?;
            let r = app.run("spec.project.validate", json!({"path": path}))?;
            app.speccraft.publish_blocked = None;
            app.speccraft.findings = Some(r.clone());
            app.speccraft.pane_open = true;
            Ok(r)
        }
        "ui.spec.exportDialog" => {
            project_path(app)?;
            app.speccraft.export = Some(export_dialog::ExportForm::new(app));
            Ok(json!({"open": true}))
        }
        "ui.spec.publishFormat" => {
            let f = s("format").filter(|f| matches!(f.as_str(), "pdf" | "docx" | "both")).ok_or("`format` must be \"pdf\", \"docx\" or \"both\"")?;
            app.speccraft.publish_format = f.clone();
            Ok(json!({"format": f}))
        }
        "ui.spec.publish" | "ui.spec.manual" => {
            let path = project_path(app)?;
            save_if_changed(app)?;
            let force = p.get("force").and_then(Value::as_bool).unwrap_or(false);
            let format = s("format")
                .unwrap_or_else(|| if app.speccraft.publish_format.is_empty() { "pdf".into() } else { app.speccraft.publish_format.clone() });
            let (engine, which) =
                if id == "ui.spec.manual" { ("spec.project.manual", "ui.spec.manual") } else { ("spec.project.publish", "ui.spec.publish") };
            let form = app.speccraft.publish_form;
            let depth = if let wordcraft_engine::cmd::spec::forms::Form::Outline(d) = form { d } else { 1 };
            let form_name = s("form").unwrap_or_else(|| form.name().to_string());
            let mut args =
                json!({"path": path, "force": force, "format": format, "form": form_name, "depth": p.get("depth").cloned().unwrap_or(json!(depth))});
            // W13: chosen sections, a name and contents from the Print / Export window.
            for k in ["files", "name", "contents"] {
                if let Some(x) = p.get(k).filter(|x| !x.is_null()) {
                    args[k] = x.clone();
                }
            }
            // Scope (M26): one division, or only the manual's table of contents.
            match if p.get("files").is_some() { "all" } else { app.speccraft.publish_scope.as_str() } {
                "" | "all" => {}
                "contents" if id == "ui.spec.manual" => args["contentsOnly"] = json!(true),
                "contents" => {}
                d => args["division"] = json!(d),
            }
            let r = match app.run(engine, args) {
                Ok(r) => r,
                Err(e) => {
                    // Stopped by errors: show them, with a way to go ahead anyway beside them.
                    if let Ok(check) = app.run("spec.project.validate", json!({"path": path})) {
                        let errors = check.get("errors").and_then(Value::as_u64).unwrap_or(0) > 0;
                        app.speccraft.publish_blocked = errors.then_some(which);
                        app.speccraft.findings = Some(check);
                        app.speccraft.pane_open = true;
                    }
                    return Err(e);
                }
            };
            app.speccraft.publish_blocked = None;
            if id == "ui.spec.manual" {
                let pages = r.get("pages").and_then(Value::as_u64).unwrap_or(0).to_string();
                let n = r.get("sections").and_then(Value::as_array).map_or(0, Vec::len).to_string();
                app.status(crate::i18n::fmt(
                    tl!("Project manual published: {n} sections, {pages} pages, in the Published folder"),
                    &[("n", &n), ("pages", &pages)],
                ));
                return Ok(r);
            }
            let n = r.get("sections").and_then(Value::as_array).map_or(0, Vec::len);
            let failed = r.get("failed").and_then(Value::as_u64).unwrap_or(0);
            let msg = if failed == 0 {
                crate::i18n::fmt(tl!("Published {n} sections"), &[("n", &n.to_string())])
            } else {
                crate::i18n::fmt(tl!("Published with {failed} failures"), &[("failed", &failed.to_string())])
            };
            app.status(msg);
            Ok(r)
        }
        "ui.spec.ownFurniture" => {
            let file = s("file").ok_or("`file` must name a section file of the project")?;
            let value = p.get("value").and_then(Value::as_bool).unwrap_or(true);
            project_settings::change(app, json!({"file": file, "ownFurniture": value}))?;
            Ok(json!({"file": file, "ownFurniture": value}))
        }
        "ui.spec.attach" => {
            let file = s("file").ok_or("`file` must name a section file of the project")?;
            app.speccraft.attach_to = Some(file);
            ask(app, Pick::AttachPdf)
        }
        "ui.spec.detach" => {
            let path = project_path(app)?;
            let file = s("file").ok_or("`file` must name an attachment")?;
            let r = app.run("spec.project.detach", json!({"path": path, "file": file}))?;
            app.speccraft.info = Some(app.run("spec.project.info", json!({"path": path}))?);
            Ok(r)
        }
        "ui.spec.include" | "ui.spec.removeSection" | "ui.spec.move" => {
            let path = project_path(app)?;
            let file = s("file").ok_or("`file` must name a section file of the project")?;
            let r = match id {
                "ui.spec.include" => {
                    let on = p.get("included").and_then(Value::as_bool).ok_or("`included` must be true or false")?;
                    app.run("spec.project.include", json!({"path": path, "file": file, "included": on}))?
                }
                "ui.spec.removeSection" => app.run("spec.project.removeSection", json!({"path": path, "file": file}))?,
                _ => {
                    let by = p.get("by").and_then(Value::as_i64).unwrap_or(1);
                    let files = moved(app.speccraft.info.as_ref(), &file, by).ok_or("that section can't move further")?;
                    app.run("spec.project.order", json!({"path": path, "files": files}))?
                }
            };
            app.speccraft.info = Some(r.clone());
            Ok(r)
        }
        _ => Err(format!("unknown command `{id}`")),
    }
}

/// The program's name as the window, title bar and About show it (W7). The app id, settings
/// folder and file names stay WordCraft's, so preferences and recent files carry over.
pub const APP_NAME: &str = "Speccraft";

/// What Help ▸ Check for Updates says: Speccraft doesn't update itself.
pub const NO_SELF_UPDATE: &str =
    "Speccraft doesn't update itself. To update, run the newest Speccraft installer (packaging/speccraft/windows/build-installer.ps1 makes one).";

/// The Speccraft logo (W7), drawn in code: the same design as `packaging/speccraft-icon.py`
/// (a spec page on a deep blue tile, outline lines with sequence-number boxes and a rule bar).
pub fn draw_logo(painter: &egui::Painter, rect: egui::Rect) {
    use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, pos2};
    let k = rect.width().min(rect.height()) / 1024.0;
    let at = |x: f32, y: f32| pos2(rect.min.x + x * k, rect.min.y + y * k);
    let r = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));
    let round = |v: f32| CornerRadius::same((v * k).round().clamp(0.0, 255.0) as u8);
    painter.rect_filled(rect, round(224.0), Color32::from_rgb(24, 62, 112));
    let page: Vec<Pos2> = vec![at(232.0, 148.0), at(676.0, 148.0), at(800.0, 272.0), at(800.0, 876.0), at(232.0, 876.0)];
    painter.add(egui::Shape::convex_polygon(page, Color32::from_rgb(246, 243, 236), Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(
        vec![at(676.0, 148.0), at(800.0, 272.0), at(676.0, 272.0)],
        Color32::from_rgb(205, 214, 228),
        Stroke::NONE,
    ));
    let rows =
        [(0.0, 380.0, true, false), (48.0, 300.0, true, true), (96.0, 236.0, false, false), (48.0, 300.0, true, false), (96.0, 236.0, true, false)];
    let mut y = 322.0;
    for (indent, length, on, bar) in rows {
        let x = 300.0 + indent;
        let b = r(x, y - 26.0, x + 56.0, y + 26.0);
        if on {
            painter.rect_filled(b, round(10.0), Color32::from_rgb(43, 108, 210));
        } else {
            painter.rect_stroke(b, round(10.0), Stroke::new((8.0 * k).max(0.5), Color32::from_rgb(150, 160, 175)), StrokeKind::Inside);
        }
        if bar {
            painter.rect_filled(r(x + 64.0, y - 26.0, x + 74.0, y + 26.0), 0.0, Color32::from_rgb(46, 160, 90));
        }
        painter.rect_filled(r(x + 92.0, y - 12.0, x + 92.0 + length, y + 12.0), round(12.0), Color32::from_rgb(40, 48, 62));
        y += 112.0;
    }
}

/// The Speccraft settings kept between runs (M26): Sections pane › Options.
pub(crate) fn prefs_out(s: &SpecUi) -> Value {
    json!({
        "inPlace": s.in_place,
        "hideOrigin": s.hide_origin,
        "hideRuleBars": s.hide_rule_bars,
        "hideReviewBars": s.hide_review_bars,
        "hideMarks": s.hide_marks,
    })
}

/// Restore [`prefs_out`]; anything missing or of the wrong kind keeps its default.
pub(crate) fn prefs_in(s: &mut SpecUi, v: &Value) {
    let b = |k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    s.in_place = b("inPlace", s.in_place);
    s.hide_origin = b("hideOrigin", s.hide_origin);
    s.hide_rule_bars = b("hideRuleBars", s.hide_rule_bars);
    s.hide_review_bars = b("hideReviewBars", s.hide_review_bars);
    s.hide_marks = b("hideMarks", s.hide_marks);
}

/// The open project's file, as a string for the engine commands.
pub(crate) fn project_path(app: &WordApp) -> Result<String, String> {
    app.speccraft.project.as_ref().map(|p| p.to_string_lossy().into_owned()).ok_or_else(|| "open a project first".to_string())
}

/// Ask the host for a file; the answer is picked up by [`poll`].
fn ask(app: &mut WordApp, pick: Pick) -> Result<Value, String> {
    let req = match pick {
        Pick::OpenProject => FileDialogRequest::Open { purpose: "speccraft".into() },
        // Several at once (W8).
        Pick::AddMaster => FileDialogRequest::OpenMany { purpose: "document".into() },
        Pick::NewProject => FileDialogRequest::Save { name: "Project.speccraft".into(), dir: None },
        Pick::AttachPdf => FileDialogRequest::Open { purpose: "pdf".into() },
    };
    app.speccraft.pane_open = true;
    app.dialog_pick = None;
    app.speccraft.picks.clear();
    app.speccraft.waiting = Some(pick);
    let after = if matches!(req, FileDialogRequest::OpenMany { .. }) { AfterPick::ForDialogMany } else { AfterPick::ForDialog };
    let _ = app.ask_file(req, after);
    poll(app);
    Ok(json!({"asked": true}))
}

/// Finish a file dialog the pane asked for, once its answer is in.
fn poll(app: &mut WordApp) {
    let Some(pick) = app.speccraft.waiting else { return };
    if app.file_dialog_open() || app.file_browser_open() {
        return;
    }
    app.speccraft.waiting = None;
    let Some(path) = app.dialog_pick.take() else { return };
    let r = match pick {
        Pick::OpenProject => open_project(app, PathBuf::from(path)),
        Pick::NewProject => new_project(app, PathBuf::from(path), None),
        Pick::AddMaster => {
            let mut all = std::mem::take(&mut app.speccraft.picks);
            if all.is_empty() {
                all.push(path);
            }
            add_sections(app, &all)
        }
        Pick::AttachPdf => attach(app, &path),
    };
    if let Err(e) = r {
        app.status(e);
    }
}

/// Attach the picked PDF to the section chosen before (M23).
fn attach(app: &mut WordApp, pdf: &str) -> Result<Value, String> {
    let path = project_path(app)?;
    let section = app.speccraft.attach_to.take().ok_or("choose the section to attach to first")?;
    let r = app.run("spec.project.attach", json!({"path": path, "section": section, "source": pdf}))?;
    app.speccraft.info = Some(app.run("spec.project.info", json!({"path": path}))?);
    let name = r.get("name").and_then(Value::as_str).unwrap_or("");
    app.status(crate::i18n::fmt(tl!("Attached as {name}"), &[("name", name)]));
    Ok(r)
}

fn open_project(app: &mut WordApp, path: PathBuf) -> Result<Value, String> {
    let info = app.run("spec.project.info", json!({"path": path.to_string_lossy()}))?;
    app.speccraft.project = Some(path);
    app.speccraft.info = Some(info.clone());
    app.speccraft.findings = None;
    app.speccraft.pane_open = true;
    library::from_project(app, &info);
    Ok(info)
}

fn new_project(app: &mut WordApp, mut path: PathBuf, name: Option<String>) -> Result<Value, String> {
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("speccraft")) {
        path.set_extension("speccraft");
    }
    let name = name.unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
    // The project gets a folder of its own, named after it, for its file and its section copies
    // (so copies never sit beside or over their masters). An empty folder, or one already named
    // after the project, is used as it is. A folder of masters becomes the project's library.
    let chosen = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Project".into());
    let masters = folder_of_masters(&chosen);
    let named = chosen.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&stem));
    if !named && !folder_is_empty(&chosen) {
        let own = chosen.join(&stem);
        wordcraft_engine::io::create_dir_all(&own)?;
        path = own.join(path.file_name().unwrap_or_default());
    }
    app.run("spec.project.new", json!({"path": path.to_string_lossy(), "name": name}))?;
    if masters {
        app.run("spec.project.set", json!({"path": path.to_string_lossy(), "library": chosen.to_string_lossy()}))?;
    }
    let r = open_project(app, path.clone())?;
    let folder = path.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let note = if masters { tl!("Project folder: {folder}. The masters beside it are its library") } else { tl!("Project folder: {folder}") };
    app.status(crate::i18n::fmt(note, &[("folder", &folder)]));
    Ok(r)
}

/// A folder with nothing in it (or that doesn't exist yet).
fn folder_is_empty(dir: &Path) -> bool {
    wordcraft_engine::io::list_dir(dir, 10).map_or(true, |(entries, _)| entries.iter().all(|e| e.name.starts_with('.')))
}

/// A folder holding Word files and no project: a folder of masters.
fn folder_of_masters(dir: &Path) -> bool {
    let Ok((entries, _)) = wordcraft_engine::io::list_dir(dir, 5_000) else { return false };
    let ext = |e: &wordcraft_engine::io::DirEntry, x: &str| Path::new(&e.name).extension().is_some_and(|v| v.eq_ignore_ascii_case(x));
    let docx = entries.iter().any(|e| !e.dir && ext(e, "docx") && !e.name.starts_with("~$"));
    let project = entries.iter().any(|e| !e.dir && ext(e, "speccraft"));
    docx && !project
}

/// Add several masters at once (W8): each becomes a section; the first added opens. Masters
/// that can't be added are named in the status line, the others still go in.
fn add_sections(app: &mut WordApp, masters: &[String]) -> Result<Value, String> {
    if masters.len() == 1 {
        return masters.first().map_or(Ok(Value::Null), |m| add_section(app, m));
    }
    let path = project_path(app)?;
    let mut added: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    for m in masters {
        match app.run("spec.project.addSection", json!({"path": path, "master": m})) {
            Ok(r) => {
                if let Some(f) = r.get("added").and_then(Value::as_str) {
                    added.push(f.to_string());
                }
                app.speccraft.info = Some(r);
            }
            Err(e) => {
                let name = Path::new(m).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| m.clone());
                failed.push(format!("{name}: {e}"));
            }
        }
    }
    if let Some(first) = added.first().cloned() {
        open_section(app, &first)?;
    }
    let n = added.len().to_string();
    let msg = if failed.is_empty() {
        crate::i18n::fmt(tl!("Added {n} sections"), &[("n", &n)])
    } else {
        crate::i18n::fmt(tl!("Added {n} sections; not added: {list}"), &[("n", &n), ("list", &failed.join("; "))])
    };
    app.status(msg);
    Ok(json!({"added": added, "failed": failed}))
}

fn add_section(app: &mut WordApp, master: &str) -> Result<Value, String> {
    let path = project_path(app)?;
    let r = app.run("spec.project.addSection", json!({"path": path, "master": master}))?;
    app.speccraft.info = Some(r.clone());
    if let Some(file) = r.get("added").and_then(Value::as_str).map(str::to_string) {
        open_section(app, &file)?;
    }
    Ok(r)
}

/// Save the document on screen if it has a file and unsaved changes.
fn save_if_changed(app: &mut WordApp) -> Result<(), String> {
    if app.session.dirty && app.session.path.is_some() {
        app.run("file.save", json!({}))?;
    }
    // Sections waiting in other tabs too (M15): the project's checks and outputs read the files.
    tabs::save_sections(app)
}

/// Show section `file` of the project in a tab of its own (M15), or its tab if it is open.
fn open_section(app: &mut WordApp, file: &str) -> Result<Value, String> {
    let project = app.speccraft.project.clone().ok_or("open a project first")?;
    let folder = project.parent().map(Path::to_path_buf).unwrap_or_default();
    let known = app
        .speccraft
        .info
        .as_ref()
        .and_then(|i| i.get("sections"))
        .and_then(Value::as_array)
        .is_some_and(|s| s.iter().any(|x| x.get("file").and_then(Value::as_str).is_some_and(|f| f.eq_ignore_ascii_case(file))));
    if !known {
        return Err(format!("{file} is not a section of this project"));
    }
    let path = folder.join(file);
    if app.session.path.as_deref() == Some(path.as_path()) {
        return Ok(json!({"path": path.to_string_lossy(), "alreadyOpen": true}));
    }
    // In a tab of its own (M15): the section on screen keeps its changes in its tab.
    let was_open = tabs::open(app, &path)?;
    // In place (M26): the other section tabs close (saved first).
    if app.speccraft.in_place {
        let here = app.session.document_id();
        for id in app.speccraft.tab_order.clone() {
            if id != here
                && app.session.is_open(id)
                && let Err(e) = tabs::close(app, id)
            {
                app.status(e);
            }
        }
    }
    // Terms, references, units and the header and footer as the project has them now (M20, M21).
    project_settings::sync_open(app);
    if !was_open {
        app.status(crate::i18n::fmt(tl!("Opened {file}"), &[("file", file)]));
    }
    Ok(json!({"path": path.to_string_lossy(), "alreadyOpen": was_open}))
}

/// The project's files in order with `file` moved `by` places, or `None` if it can't move.
fn moved(info: Option<&Value>, file: &str, by: i64) -> Option<Vec<String>> {
    let mut files: Vec<String> =
        info?.get("sections")?.as_array()?.iter().filter_map(|s| s.get("file").and_then(Value::as_str).map(str::to_string)).collect();
    let i = files.iter().position(|f| f.eq_ignore_ascii_case(file))?;
    let j = i64::try_from(i).ok()?.checked_add(by)?;
    let j = usize::try_from(j).ok().filter(|j| *j < files.len())?;
    let f = files.remove(i);
    files.insert(j, f);
    Some(files)
}

// ---------------------------------------------------------------------------------------------
// The Specs tab

/// The Specs ribbon tab.
pub(crate) fn ribbon(app: &mut WordApp, ui: &mut Ui) {
    poll(app);
    library::poll(app);
    let has_project = app.speccraft.project.is_some();
    group(ui, "Project", None, app, |ui, app| {
        big(ui, app, "open", "Open\nProject…", "ui.spec.openProject", json!({}), false);
        big(ui, app, "plus", "New\nProject…", "ui.spec.newProject", json!({}), false);
        let open = app.speccraft.pane_open;
        big_toggle(ui, app, "navPane", "Sections\nPane", "ui.spec.sectionsPane", open);
        let lib = app.speccraft.library.open;
        big_toggle(ui, app, "search", "Master\nLibrary", "ui.spec.library", lib);
        ui.add_enabled_ui(has_project, |ui| {
            big(ui, app, "file", "Add\nSection…", "ui.spec.addSection", json!({}), false);
            big(ui, app, "checkErrors", "Check\nProject", "ui.spec.check", json!({}), false);
            big(ui, app, "export", "Publish\nProject", "ui.spec.publish", json!({}), false);
            big(ui, app, "coverPage", "Project\nManual", "ui.spec.manual", json!({}), false);
            big(ui, app, "print", "Print /\nExport", "ui.spec.exportDialog", json!({}), false);
            big(ui, app, "print", "Print\nOptions", "ui.spec.printOptions", json!({}), false);
            let shown = app.speccraft.overview.open;
            big(ui, app, "tableOfFigures", "Project\nOverview", "ui.spec.overview", json!({"value": !shown}), shown);
        });
    });
    group(ui, "Section", None, app, |ui, app| {
        big(ui, app, "multilevel", "Import\nParagraphs", "spec.import", json!({}), false);
        big(ui, app, "check", "Switch\nOn / Off", "spec.toggle", json!({}), false);
        let open = app.speccraft.outline_open;
        big_toggle(ui, app, "outline", "Outline\nPane", "ui.spec.outlinePane", open);
        let shown = !app.speccraft.hide_marks;
        big_toggle(ui, app, "pilcrow", "Show\nMarks", "ui.spec.marks", shown);
        big(ui, app, "ccComboBox", "Fill-ins", "ui.spec.outlinePane", json!({"value": true, "view": "fields"}), false);
        big(ui, app, "link", "Rules", "ui.spec.outlinePane", json!({"value": true, "view": "rules"}), false);
        big(ui, app, "checkErrors", "Check\nSection", "ui.spec.outlinePane", json!({"value": true, "view": "checks"}), false);
        big(ui, app, "compare", "Master\nUpdates", "ui.spec.outlinePane", json!({"value": true, "view": "updates"}), false);
        big(ui, app, "readMode", "Printed\nView", "ui.spec.outlinePane", json!({"value": true, "view": "printed"}), false);
        // Review rounds (M24).
        let tracking = app.session.doc.settings.track_changes;
        big(ui, app, "trackChanges", "Track\nChanges", "spec.review.track", json!({"value": !tracking}), tracking);
        big(ui, app, "acceptAll", "New Review\nRound", "spec.review.newRound", json!({}), false);
        big(ui, app, "newComment", "Review\nComments", "ui.spec.outlinePane", json!({"value": true, "view": "comments"}), false);
        big(ui, app, "export", "Export\nPDF", "spec.exportPdf", json!({}), false);
        big(ui, app, "link", "Go to\nSection", "ui.spec.followReference", json!({}), false);
        big(ui, app, "saveAs", "Export\nWord", "spec.exportDocx", json!({}), false);
    });
    group(ui, "Edits", None, app, |ui, app| {
        big(ui, app, "plus", "Add\nParagraph", "spec.addParagraph", json!({}), false);
        big(ui, app, "copy", "Duplicate", "spec.duplicate", json!({}), false);
        big(ui, app, "recover", "Restore\nWording", "spec.restore", json!({}), false);
        big(ui, app, "clear", "Delete\nAdded", "ui.spec.deleteAdded", json!({}), false);
        big(ui, app, "indent", "Indent", "spec.indent", json!({"by": 1}), false);
        big(ui, app, "outdent", "Outdent", "spec.indent", json!({"by": -1}), false);
        big(ui, app, "numbering", "No\nNumber", "spec.noNumber", json!({}), false);
        big(ui, app, "multilevel", "Fix\nHierarchy", "spec.fixHierarchy", json!({}), false);
        // Units of measure that print (M19): both, US only, metric only; a click goes to the next.
        let units = wordcraft_engine::cmd::spec::units::units(&app.session.doc);
        let (label, next) = match units {
            wordcraft_engine::cmd::spec::units::Units::Both => ("Units:\nUS + Metric", "us"),
            wordcraft_engine::cmd::spec::units::Units::Us => ("Units:\nUS", "metric"),
            wordcraft_engine::cmd::spec::units::Units::Metric => ("Units:\nMetric", "both"),
        };
        big(ui, app, "ruler", label, "ui.spec.units", json!({"value": next}), false);
        let auto = wordcraft_engine::cmd::spec::paragraphs::auto_select(&app.session.doc);
        big(ui, app, "check", "Auto-Select\nNew", "ui.spec.autoSelectNew", json!({"value": !auto}), auto);
    });
    group(ui, "Lines", None, app, |ui, app| {
        let opts = crate::widgets::MenuButtonOptions::new(
            "borders",
            Some("Rule\nLine"),
            "Rule Line: a line above or below the paragraph, margin to margin",
            true,
            "spec.ruleLine",
        );
        crate::widgets::menu_button(ui, app, opts, rule_line_menu);
    });
}

/// Specs › Lines › Rule Line: where the line goes, its weight and its gap from the text, for the
/// paragraphs selected (any story: body, header, footer). W12.
pub(crate) fn rule_line_menu(ui: &mut Ui, app: &mut WordApp) {
    let now = app.session.run("spec.ruleLineInfo", &json!({})).unwrap_or(Value::Null);
    let line = now.get("line").and_then(Value::as_str).unwrap_or("none").to_string();
    let weight = now.get("weight").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    let gap = now.get("gap").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    let run = |app: &mut WordApp, v: Value| {
        if let Err(e) = app.run("spec.ruleLine", v) {
            app.status(e);
        }
    };
    for (value, label) in [("below", "Line Below"), ("above", "Line Above"), ("both", "Lines Above and Below"), ("none", "No Line")] {
        if ui.add(egui::Button::selectable(line == value, tl!(label))).clicked() {
            run(app, json!({"line": value}));
            ui.close();
        }
    }
    ui.separator();
    ui.label(RichText::new(tl!("Weight")).small().weak());
    let fg = ui.visuals().text_color();
    for w in [0.5f32, 0.75, 1.0, 1.5, 2.25, 3.0, 4.5, 6.0] {
        let on = line != "none" && (weight - w).abs() < 0.01;
        let resp = ui.add(egui::Button::selectable(on, crate::i18n::fmt(tl!("{n} pt"), &[("n", &w.to_string())])).min_size(egui::vec2(150.0, 0.0)));
        let r = resp.rect;
        ui.painter()
            .line_segment([egui::pos2(r.left() + 62.0, r.center().y), egui::pos2(r.right() - 8.0, r.center().y)], egui::Stroke::new(w * 1.33, fg));
        if resp.clicked() {
            run(app, json!({"weight": w}));
            ui.close();
        }
    }
    ui.separator();
    // Any weight and gap, typed.
    let id = egui::Id::unique("speccraft_rule_line_form");
    let (mut w, mut g): (f32, f32) = ui.data(|d| d.get_temp(id)).unwrap_or((weight, gap));
    egui::Grid::new("spec_rule_line_grid").num_columns(2).show(ui, |ui| {
        ui.label(tl!("Weight:"));
        ui.add(egui::DragValue::new(&mut w).range(0.25..=12.0).speed(0.05).max_decimals(2).suffix(" pt"));
        ui.end_row();
        ui.label(tl!("Gap from text:"));
        ui.add(egui::DragValue::new(&mut g).range(0.0..=31.0).speed(0.25).max_decimals(1).suffix(" pt"));
        ui.end_row();
    });
    if ui.button(tl!("Apply")).clicked() {
        run(app, json!({"weight": w, "gap": g}));
        ui.data_mut(|d| d.remove::<(f32, f32)>(id));
        ui.close();
    } else {
        ui.data_mut(|d| d.insert_temp(id, (w, g)));
    }
}

// ---------------------------------------------------------------------------------------------
// The Sections pane

/// A section row of the pane, from `spec.project.info`.
/// Whether section file `file` keeps its own header and footer (M26).
fn section_keeps_own(info: &Value, file: &str) -> bool {
    info.get("sections")
        .and_then(Value::as_array)
        .and_then(|a| a.iter().find(|x| x.get("file").and_then(Value::as_str) == Some(file)))
        .and_then(|x| x.get("ownFurniture"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// The attachments of section file `file`, as "087100-ATT1 - Title" (M23).
fn attachments_of(info: &Value, file: &str) -> Vec<String> {
    info.get("attachments")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|x| x.get("section").and_then(Value::as_str) == Some(file))
                .map(|x| {
                    let f = x.get("file").and_then(Value::as_str).unwrap_or("");
                    let name = Path::new(f).file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match x.get("title").and_then(Value::as_str).filter(|t| !t.is_empty()) {
                        Some(t) => format!("{name} - {t}"),
                        None => name,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) struct Row {
    pub(crate) file: String,
    pub(crate) number: String,
    pub(crate) title: String,
    pub(crate) included: bool,
    pub(crate) exists: bool,
}

pub(crate) fn rows(info: &Value) -> Vec<Row> {
    let Some(sections) = info.get("sections").and_then(Value::as_array) else { return Vec::new() };
    let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    sections
        .iter()
        .map(|v| Row {
            file: s(v, "file"),
            number: s(v, "number"),
            title: s(v, "title"),
            included: v.get("included").and_then(Value::as_bool).unwrap_or(true),
            exists: v.get("exists").and_then(Value::as_bool).unwrap_or(false),
        })
        .collect()
}

/// The division of a section number: its first two digits ("09 2900" → "09").
pub(crate) fn division(number: &str) -> String {
    number.chars().filter(char::is_ascii_digit).take(2).collect()
}

/// Title case for an all-capitals section title ("GYPSUM BOARD" → "Gypsum Board").
pub(crate) fn title_case(t: &str) -> String {
    if t.chars().any(char::is_lowercase) {
        return t.to_string();
    }
    t.split(' ')
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_string() + &c.as_str().to_lowercase()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The Sections pane.
pub(crate) fn pane(app: &mut WordApp, ui: &mut Ui) {
    poll(app);
    let t = Tokens::get(ui.ctx());
    let Some(info) = app.speccraft.info.clone() else {
        ui.label(RichText::new(tl!("No project is open.")).font(regular(13.0)));
        ui.add_space(6.0);
        ui.label(RichText::new(tl!("A project lists the section files in one folder.")).small().color(t.text_dim));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(tl!("Open Project…")).clicked() {
                let _ = app.run("ui.spec.openProject", json!({}));
            }
            if ui.button(tl!("New Project…")).clicked() {
                let _ = app.run("ui.spec.newProject", json!({}));
            }
        });
        return;
    };
    let field = |k: &str| info.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    ui.label(RichText::new(field("name")).font(semibold(14.0)));
    let sub: Vec<String> = ["number", "issue", "date"].iter().map(|k| field(k)).filter(|s| !s.is_empty()).collect();
    if !sub.is_empty() {
        ui.label(RichText::new(sub.join(" · ")).small().color(t.text_dim));
    }
    // The project's settings scroll on their own, so the section list below stays in reach.
    let max = (ui.available_height() * 0.6).max(160.0);
    egui::ScrollArea::vertical().id_salt("spec_project_parts").max_height(max).auto_shrink([false, true]).show(ui, |ui| {
        project_info(app, ui, &info);
        project_settings::show(app, ui, &info);
        project_rules::show(app, ui, &info);
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.small_button(tl!("Add Section…")).clicked() {
            let _ = app.run("ui.spec.addSection", json!({}));
        }
        if ui.small_button(tl!("Check")).clicked() {
            let _ = app.run("ui.spec.check", json!({}));
        }
        if ui.small_button(tl!("Publish")).on_hover_text(tl!("Each included section as its own file")).clicked() {
            let _ = app.run("ui.spec.publish", json!({}));
        }
        ui.menu_button(tl!("Options"), |ui| {
            let mut tabs = !app.speccraft.in_place;
            ui.checkbox(&mut tabs, tl!("Open sections in tabs")).on_hover_text(tl!("Off: a section opens in place of the one on screen"));
            app.speccraft.in_place = !tabs;
            ui.separator();
            ui.label(RichText::new(tl!("Margin columns")).small());
            let mut show = !app.speccraft.hide_origin;
            ui.checkbox(&mut show, tl!("M* and U"));
            app.speccraft.hide_origin = !show;
            let mut show = !app.speccraft.hide_rule_bars;
            ui.checkbox(&mut show, tl!("Rule bars"));
            app.speccraft.hide_rule_bars = !show;
            let mut show = !app.speccraft.hide_review_bars;
            ui.checkbox(&mut show, tl!("Review bars"));
            app.speccraft.hide_review_bars = !show;
            let mut show = !app.speccraft.hide_marks;
            ui.checkbox(&mut show, tl!("Sequence numbers"));
            app.speccraft.hide_marks = !show;
        });
        if ui.small_button(tl!("Manual")).on_hover_text(tl!("All included sections as one project manual, with a table of contents")).clicked() {
            let _ = app.run("ui.spec.manual", json!({}));
        }
        let fmt = if app.speccraft.publish_format.is_empty() { "pdf".to_string() } else { app.speccraft.publish_format.clone() };
        let label = |f: &str| match f {
            "docx" => tl!("Word"),
            "both" => tl!("PDF and Word"),
            _ => tl!("PDF"),
        };
        outline::form_choice(ui, "spec_publish_form", &mut app.speccraft.publish_form);
        // Scope (M26): the whole project, one division, or the manual's contents only.
        let divisions: Vec<String> = {
            let mut d: Vec<String> = rows(&info).iter().filter(|r| r.included).map(|r| division(&r.number)).filter(|d| !d.is_empty()).collect();
            d.dedup();
            d
        };
        let scope = app.speccraft.publish_scope.clone();
        let shown = match scope.as_str() {
            "" | "all" => tl!("All sections").to_string(),
            "contents" => tl!("Contents only (manual)").to_string(),
            d => crate::i18n::fmt(tl!("Division {n}"), &[("n", d)]),
        };
        craft_ui::ComboBox::from_id_salt("spec_publish_scope").selected_text(shown).show_ui(ui, |ui| {
            if ui.selectable_label(scope.is_empty() || scope == "all", tl!("All sections")).clicked() {
                app.speccraft.publish_scope = "all".into();
            }
            for d in &divisions {
                if ui.selectable_label(scope == *d, crate::i18n::fmt(tl!("Division {n}"), &[("n", d)])).clicked() {
                    app.speccraft.publish_scope = d.clone();
                }
            }
            if ui.selectable_label(scope == "contents", tl!("Contents only (manual)")).clicked() {
                app.speccraft.publish_scope = "contents".into();
            }
        });
        craft_ui::ComboBox::from_id_salt("spec_publish_format").selected_text(label(&fmt)).show_ui(ui, |ui| {
            for f in ["pdf", "docx", "both"] {
                if ui.selectable_label(fmt == f, label(f)).clicked() {
                    app.speccraft.publish_format = f.to_string();
                }
            }
        });
    });
    ui.separator();
    let current = app.session.path.clone();
    let folder = app.speccraft.project.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let rows = rows(&info);
    let findings = app.speccraft.findings.clone();
    let mut action: Option<(&'static str, Value)> = None;
    egui::ScrollArea::vertical().id_salt("spec_sections").auto_shrink([false, true]).show(ui, |ui| {
        if rows.is_empty() {
            ui.label(RichText::new(tl!("No sections yet. Add one from a master.")).small().color(t.text_dim));
        }
        let mut last_division = None;
        for r in &rows {
            let d = division(&r.number);
            if last_division.as_ref() != Some(&d) {
                ui.add_space(4.0);
                let head = if d.is_empty() { tl!("Other sections").to_string() } else { crate::i18n::fmt(tl!("Division {n}"), &[("n", &d)]) };
                ui.label(RichText::new(head).font(semibold(11.5)).color(t.text_dim));
                last_division = Some(d);
            }
            let shown = current.as_deref() == Some(folder.join(&r.file).as_path());
            let name = if r.title.is_empty() { r.file.clone() } else { title_case(&r.title) };
            let mut text = RichText::new(format!("{}  {}", r.number, name)).font(regular(12.5));
            if !r.exists {
                text = text.color(t.red);
            } else if !r.included {
                text = text.color(t.text_disabled).strikethrough();
            }
            let attached = attachments_of(&info, &r.file);
            if !attached.is_empty() {
                text = RichText::new(format!("{}  {}  ", r.number, name)).font(regular(12.5));
                if !r.exists {
                    text = text.color(t.red);
                } else if !r.included {
                    text = text.color(t.text_disabled).strikethrough();
                }
            }
            let resp = ui
                .horizontal(|ui| {
                    let resp = ui.add(egui::Button::selectable(shown, text).frame_when_inactive(false)).on_hover_text(&r.file);
                    if !attached.is_empty() {
                        let n = attached.len().to_string();
                        ui.label(RichText::new(crate::i18n::fmt(tl!("+{n} PDF"), &[("n", &n)])).small().color(t.text_dim))
                            .on_hover_text(attached.join("\n"));
                    }
                    resp
                })
                .inner;
            if resp.clicked() && r.exists {
                action = Some(("ui.spec.openSection", json!({"file": r.file})));
            }
            resp.context_menu(|ui| {
                let label = if r.included { tl!("Leave Out of Project") } else { tl!("Include in Project") };
                if ui.button(label).clicked() {
                    action = Some(("ui.spec.include", json!({"file": r.file, "included": !r.included})));
                    ui.close();
                }
                if ui.button(tl!("Move Up")).clicked() {
                    action = Some(("ui.spec.move", json!({"file": r.file, "by": -1})));
                    ui.close();
                }
                if ui.button(tl!("Move Down")).clicked() {
                    action = Some(("ui.spec.move", json!({"file": r.file, "by": 1})));
                    ui.close();
                }
                let mut own = section_keeps_own(&info, &r.file);
                if ui.checkbox(&mut own, tl!("Keep Its Own Header and Footer")).on_hover_text(tl!("Not the project's header and footer")).clicked() {
                    action = Some(("ui.spec.ownFurniture", json!({"file": r.file, "value": own})));
                    ui.close();
                }
                ui.separator();
                if ui.button(tl!("Attach PDF…")).on_hover_text(tl!("A form, appendix or schedule that issues with this section")).clicked() {
                    action = Some(("ui.spec.attach", json!({"file": r.file})));
                    ui.close();
                }
                ui.separator();
                if ui.button(tl!("Remove from Project")).on_hover_text(tl!("The file itself is kept")).clicked() {
                    action = Some(("ui.spec.removeSection", json!({"file": r.file})));
                    ui.close();
                }
            });
        }
        if let Some(f) = &findings {
            ui.add_space(8.0);
            ui.separator();
            checks::project_report(app, ui, f, &mut action);
        }
    });
    if let Some((id, params)) = action
        && let Err(e) = app.run(id, params)
    {
        app.status(e);
    }
}

/// Project information and named values, editable in place. Values fill placeholders such as
/// `<Insert Architect Name>` when sections publish.
fn project_info(app: &mut WordApp, ui: &mut Ui, info: &Value) {
    let t = Tokens::get(ui.ctx());
    let header = egui::CollapsingHeader::new(RichText::new(tl!("Project Information")).small()).id_salt("spec_project_info").default_open(true);
    let shown = header.show(ui, |ui| {
        if app.speccraft.info_form.is_none() {
            let f = |k: &str| info.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let values = info
                .get("values")
                .and_then(Value::as_object)
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect())
                .unwrap_or_default();
            app.speccraft.info_form = Some(InfoForm { name: f("name"), number: f("number"), issue: f("issue"), date: f("date"), location: f("location"), values });
        }
        let Some(form) = app.speccraft.info_form.as_mut() else { return };
        egui::Grid::new("spec_info_grid").num_columns(2).spacing([6.0, 4.0]).show(ui, |ui| {
            for (label, field) in [
                ("Project Name", &mut form.name),
                ("Project ID", &mut form.number),
                ("Location", &mut form.location),
                ("Issue", &mut form.issue),
                ("Date", &mut form.date),
            ] {
                ui.label(RichText::new(tl!(label)).small());
                ui.add(egui::TextEdit::singleline(field).desired_width(160.0));
                ui.end_row();
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(tl!("Global terms: named values every section can use. Write <Insert Architect Name> in a section or {Architect Name} in the header and footer; sections show them in purple and print the value."))
                .small()
                .color(t.text_dim),
        );
        let mut remove = None;
        for (i, (k, v)) in form.values.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(k).hint_text(tl!("Name")).desired_width(90.0));
                ui.add(egui::TextEdit::singleline(v).hint_text(tl!("Value")).desired_width(90.0));
                if ui.small_button("×").on_hover_text(tl!("Remove")).clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            form.values.remove(i);
        }
        let mut save = false;
        ui.horizontal(|ui| {
            if ui.small_button(tl!("Add Value")).clicked() {
                form.values.push((String::new(), String::new()));
            }
            save = ui.small_button(tl!("Save")).clicked();
        });
        if save {
            let form = form.clone();
            if let Err(e) = save_info(app, info, &form) {
                app.status(e);
            }
        }
    });
    if shown.body_returned.is_none() {
        // Closed: show the saved values next time it opens.
        app.speccraft.info_form = None;
    }
}

/// Save the project information form: fields, and named values (dropped names removed).
fn save_info(app: &mut WordApp, info: &Value, form: &InfoForm) -> Result<Value, String> {
    let path = project_path(app)?;
    let mut values = serde_json::Map::new();
    if let Some(old) = info.get("values").and_then(Value::as_object) {
        for k in old.keys() {
            values.insert(k.clone(), Value::Null);
        }
    }
    for (k, v) in &form.values {
        if !k.trim().is_empty() {
            values.insert(k.trim().to_string(), json!(v));
        }
    }
    let r = app.run(
        "spec.project.set",
        json!({"path": path, "name": form.name, "number": form.number, "issue": form.issue, "date": form.date, "location": form.location, "values": values}),
    )?;
    app.speccraft.info = Some(r.clone());
    app.speccraft.info_form = None;
    // The section on screen shows the new values (M20).
    project_settings::sync_open(app);
    app.status(tl!("Project information saved"));
    Ok(r)
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_options_survive_a_restart() {
        let mut ui = SpecUi { in_place: true, hide_rule_bars: true, ..Default::default() };
        let saved = prefs_out(&ui);
        let mut back = SpecUi::default();
        prefs_in(&mut back, &saved);
        assert!(back.in_place && back.hide_rule_bars && !back.hide_origin);
        // Nothing saved, or junk: the defaults stay.
        ui = SpecUi::default();
        prefs_in(&mut ui, &serde_json::Value::Null);
        prefs_in(&mut ui, &serde_json::json!({"inPlace": "yes"}));
        assert!(!ui.in_place);
        // Through the whole UI preferences.
        let state = crate::UiState { speccraft: saved, ..Default::default() };
        let json = serde_json::to_vec(&state).unwrap();
        let again = crate::UiState::from_json(&json).unwrap();
        assert_eq!(again.speccraft["hideRuleBars"], true);
    }
    use serde_json::json;
    use wordcraft_engine::Session;

    use super::*;
    use crate::Services;

    fn app() -> WordApp {
        WordApp::new(Session::new(wordcraft_doc::Document::new()), Services::default())
    }

    /// A master section with a title, a Part and an end of section.
    fn master(number: &str, title: &str) -> wordcraft_doc::Document {
        use std::sync::Arc;
        let para = |style: &str, text: &str| {
            Arc::new(wordcraft_doc::Block::Para(wordcraft_doc::Paragraph::with_text(text, Default::default()).styled(style)))
        };
        let mut d = wordcraft_doc::Document::new();
        d.body = vec![para("SCT", &format!("SECTION {number} - {title}")), para("PRT", "GENERAL"), para("EOS", &format!("END OF SECTION {number}"))];
        d
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("speccraft-ui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A project saved in a folder of masters gets a folder of its own, and adding sections works.
    #[test]
    fn a_new_project_gets_its_own_folder() {
        let dir = scratch("own-folder");
        for (n, t, f) in [("01 1000", "SUMMARY", "011000-RIB-Summary.docx"), ("09 2900", "GYPSUM BOARD", "092900-RIB-Gypsum.docx")] {
            wordcraft_engine::io::save_path(&dir.join(f), &master(n, t)).unwrap();
        }
        let mut a = app();
        a.run("ui.spec.newProject", json!({"path": dir.join("Project3.speccraft").to_string_lossy()})).unwrap();
        let own = dir.join("Project3");
        assert_eq!(a.speccraft.project.as_deref(), Some(own.join("Project3.speccraft").as_path()));
        assert_eq!(a.speccraft.info.as_ref().unwrap()["library"], dir.to_string_lossy().as_ref(), "the masters are its library");
        a.run("ui.spec.addSection", json!({"master": dir.join("011000-RIB-Summary.docx").to_string_lossy()})).unwrap();
        assert!(own.join("011000-RIB-Summary.docx").is_file(), "the copy is in the project's folder");
        assert!(
            wordcraft_engine::io::open_path(&dir.join("011000-RIB-Summary.docx")).unwrap().custom_prop("Speccraft.Role").is_none(),
            "the master is untouched"
        );
        // An empty folder is used as it is.
        let empty = scratch("own-folder-empty");
        let mut b = app();
        b.run("ui.spec.newProject", json!({"path": empty.join("P.speccraft").to_string_lossy()})).unwrap();
        assert_eq!(b.speccraft.project.as_deref(), Some(empty.join("P.speccraft").as_path()));
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&empty).unwrap();
    }

    /// W8: several masters added at once; one that can't be added doesn't stop the others.
    #[test]
    fn several_sections_are_added_at_once() {
        let dir = scratch("many");
        let m = dir.join("masters");
        std::fs::create_dir_all(&m).unwrap();
        let mut masters = Vec::new();
        for (n, t, f) in
            [("09 2900", "GYPSUM BOARD", "092900.docx"), ("07 9200", "JOINT SEALANTS", "079200.docx"), ("08 7100", "DOOR HARDWARE", "087100.docx")]
        {
            wordcraft_engine::io::save_path(&m.join(f), &master(n, t)).unwrap();
            masters.push(m.join(f).to_string_lossy().to_string());
        }
        masters.push(m.join("missing.docx").to_string_lossy().to_string());
        std::fs::create_dir_all(dir.join("project")).unwrap();
        let mut a = app();
        a.run("ui.spec.newProject", json!({"path": dir.join("project").join("P.speccraft").to_string_lossy()})).unwrap();
        let r = a.run("ui.spec.addSection", json!({"masters": masters})).unwrap();
        assert_eq!(r["added"].as_array().unwrap().len(), 3, "{r}");
        assert_eq!(r["failed"].as_array().unwrap().len(), 1);
        assert_eq!(a.speccraft.info.as_ref().unwrap()["sections"].as_array().unwrap().len(), 3);
        assert_eq!(a.session.path.as_deref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).as_deref(), Some("092900.docx"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sections_open_in_tabs_and_changes_are_saved_before_checking() {
        let dir = scratch("switch");
        let project = dir.join("Riverside.speccraft");
        let mut a = app();
        a.run("ui.spec.newProject", json!({"path": project.to_string_lossy(), "name": "Riverside Library"})).unwrap();
        assert!(a.speccraft.pane_open);
        for (n, t, f) in [("09 2900", "GYPSUM BOARD", "m-gypsum.docx"), ("07 9200", "JOINT SEALANTS", "m-sealants.docx")] {
            let m = dir.join("masters");
            std::fs::create_dir_all(&m).unwrap();
            wordcraft_engine::io::save_path(&m.join(f), &master(n, t)).unwrap();
            a.run("ui.spec.addSection", json!({"master": m.join(f).to_string_lossy()})).unwrap();
        }
        // Adding a section shows it.
        assert_eq!(a.session.path.as_deref(), Some(dir.join("m-sealants.docx").as_path()));
        let docs = a.session.documents().len();

        // Both sections are open in tabs (M15): showing the other one keeps the change in its tab.
        a.run("text.insert", json!({"text": "Edited. "})).unwrap();
        assert!(a.session.dirty);
        a.run("ui.spec.openSection", json!({"file": "m-gypsum.docx"})).unwrap();
        assert_eq!(a.session.path.as_deref(), Some(dir.join("m-gypsum.docx").as_path()));
        assert_eq!(a.session.documents().len(), docs, "its tab was open: no new document");
        let saved = wordcraft_engine::io::open_path(&dir.join("m-sealants.docx")).unwrap();
        assert!(!saved.plain_text(wordcraft_doc::StoryRef::Body).contains("Edited. "), "waiting in its tab");
        // Checking the project saves the open sections first.
        a.run("ui.spec.check", json!({})).unwrap();
        let saved = wordcraft_engine::io::open_path(&dir.join("m-sealants.docx")).unwrap();
        assert!(saved.plain_text(wordcraft_doc::StoryRef::Body).contains("Edited. "));

        // Order, leave out, check.
        let r = a.run("ui.spec.move", json!({"file": "m-gypsum.docx", "by": -1})).unwrap();
        assert_eq!(r["sections"][0]["file"], "m-gypsum.docx");
        assert!(a.run("ui.spec.move", json!({"file": "m-gypsum.docx", "by": -1})).is_err());
        a.run("ui.spec.include", json!({"file": "m-sealants.docx", "included": false})).unwrap();
        let r = a.run("ui.spec.check", json!({})).unwrap();
        assert!(r.get("findings").is_some());
        assert!(a.run("ui.spec.openSection", json!({"file": "not-in-project.docx"})).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_pane_and_tab_draw_with_and_without_a_project() {
        let dir = scratch("draw");
        let mut a = app();
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let draw = |a: &mut WordApp| {
            let out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::Panel::left("spec_test").show(ui, |ui| pane(a, ui));
                egui::CentralPanel::default().show(ui, |ui| ui.horizontal(|ui| ribbon(a, ui)));
            });
            out.drop_without_applying_deltas();
        };
        draw(&mut a);
        let project = dir.join("P.speccraft");
        a.run("ui.spec.newProject", json!({"path": project.to_string_lossy()})).unwrap();
        assert_eq!(a.speccraft.info.as_ref().unwrap()["name"], "P");
        a.run("ui.spec.check", json!({})).unwrap();
        draw(&mut a);
        a.run("ui.spec.closeProject", json!({})).unwrap();
        assert!(a.speccraft.project.is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A section with a Part, an Article, a paragraph under it and a note, imported.
    fn imported_app() -> WordApp {
        use std::sync::Arc;
        let para = |style: &str, text: &str| {
            Arc::new(wordcraft_doc::Block::Para(wordcraft_doc::Paragraph::with_text(text, Default::default()).styled(style)))
        };
        let mut d = wordcraft_doc::Document::new();
        d.body = vec![
            para("SCT", "SECTION 09 2900 - GYPSUM BOARD"),
            para("PRT", "GENERAL"),
            para("ART", "SUMMARY"),
            para("CMT", "Retain this article."),
            para("PR1", "Section includes gypsum board."),
            para("EOS", "END OF SECTION 09 2900"),
        ];
        let mut a = WordApp::new(Session::new(d), Services::default());
        a.run("spec.import", json!({})).unwrap();
        a
    }

    /// W9: Shift+click switches a range; picked paragraphs switch together; notes are left alone.
    #[test]
    fn a_range_and_picked_paragraphs_switch_together() {
        let mut a = imported_app();
        let printing = |a: &mut WordApp| -> Vec<String> {
            let o = outline::outline(a);
            o["items"].as_array().unwrap().iter().filter(|i| i["state"] == "on").map(|i| i["id"].as_str().unwrap().to_string()).collect()
        };
        // Click Part 1, then Shift+click the paragraph under the Article: all three go on.
        outline::click_switch(&mut a, "p0002", false);
        outline::click_switch(&mut a, "p0005", true);
        assert_eq!(printing(&mut a), ["p0001", "p0002", "p0003", "p0005", "p0006"]);
        assert_eq!(outline::outline(&mut a)["items"][3]["state"], "note", "the note in the range is left alone");
        // Picked paragraphs switch off together.
        a.speccraft.picked = vec!["p0003".into(), "p0005".into()];
        outline::click_switch(&mut a, "p0005", false);
        assert_eq!(printing(&mut a), ["p0001", "p0002", "p0006"]);
        // The pane draws with picks.
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::Panel::right("outline_test").default_size(320.0).show(ui, |ui| outline::pane(&mut a, ui));
        });
        out.drop_without_applying_deltas();
    }

    #[test]
    fn the_outline_pane_lists_filters_and_switches_paragraphs() {
        let mut a = imported_app();
        a.run("ui.spec.outlinePane", json!({"value": true})).unwrap();
        assert!(crate::panes::open(&a).contains(&crate::panes::Pane::SpecOutline));
        let o = outline::outline(&mut a);
        assert_eq!(o["items"].as_array().unwrap().len(), 6);
        // Switching the paragraph under an off Article marks it refused, then the chain brings it on.
        assert_eq!(a.run("spec.toggle", json!({"id": "p0005"})).unwrap()["state"], "refused");
        a.run("spec.activate", json!({"ids": ["p0002", "p0003"]})).unwrap();
        let o = outline::outline(&mut a);
        let state = |id: &str| o["items"].as_array().unwrap().iter().find(|i| i["id"] == id).unwrap()["state"].clone();
        assert_eq!(state("p0005"), "on");
        assert_eq!(state("p0004"), "note");

        // The pane draws in both views, filtered and searched; the Printed view renders pages.
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        for (view, filter, search) in [
            (outline::View::Outline, outline::Filter::All, ""),
            (outline::View::Outline, outline::Filter::Notes, "retain"),
            (outline::View::Printed, outline::Filter::All, ""),
        ] {
            a.speccraft.view = view;
            a.speccraft.filter = filter;
            a.speccraft.search = search.into();
            let out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::Panel::right("outline_test").default_size(320.0).show(ui, |ui| outline::pane(&mut a, ui));
            });
            out.drop_without_applying_deltas();
        }
        let printed = a.speccraft.printed.as_ref().unwrap();
        assert_eq!(printed.pages.len(), 1, "{:?}", printed.note);
    }

    #[test]
    fn marks_are_found_for_every_paragraph_and_can_be_hidden() {
        let mut a = imported_app();
        let layout = a.session.layout();
        let marks = marks::marked(&mut a, &layout);
        assert_eq!(marks.len(), 6);
        assert!(marks.iter().all(|m| !m.pieces.is_empty()), "each paragraph is on a page");
        // Cached until the document changes.
        assert!(std::sync::Arc::ptr_eq(&marks, &marks::marked(&mut a, &layout)));
        a.run("spec.toggle", json!({"id": "p0002"})).unwrap();
        let layout = a.session.layout();
        let again = marks::marked(&mut a, &layout);
        assert!(!std::sync::Arc::ptr_eq(&marks, &again));
        assert_eq!(again.iter().find(|m| m.id == "p0002").unwrap().state, wordcraft_engine::cmd::spec::sections::State::On);
        assert_eq!(a.run("ui.spec.marks", json!({"value": false})).unwrap()["shown"], false);
        assert!(a.speccraft.hide_marks);
        assert_eq!(a.run("ui.spec.marks", json!({})).unwrap()["shown"], true);
    }

    #[test]
    fn project_information_is_saved_with_its_values() {
        let dir = scratch("info");
        let mut a = app();
        let project = dir.join("P.speccraft");
        a.run("ui.spec.newProject", json!({"path": project.to_string_lossy()})).unwrap();
        let info = a.speccraft.info.clone().unwrap();
        let form = InfoForm {
            name: "Riverside Library".into(),
            number: "2026-14".into(),
            issue: "Issued for Bid".into(),
            date: "December 1, 2026".into(),
            location: "Riverside, CA".into(),
            values: vec![("Architect Name".into(), "Studio North".into())],
        };
        save_info(&mut a, &info, &form).unwrap();
        let info = a.speccraft.info.clone().unwrap();
        assert_eq!((info["name"].clone(), info["values"]["Architect Name"].clone()), (json!("Riverside Library"), json!("Studio North")));
        // A value dropped from the form is removed from the project.
        let form = InfoForm { values: vec![], ..form };
        save_info(&mut a, &info, &form).unwrap();
        assert_eq!(a.speccraft.info.as_ref().unwrap()["values"], json!({}));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_fill_ins_view_lists_and_the_page_marks_fields() {
        let mut a = imported_app();
        // Give the paragraph a choice and a blank, then find them.
        let at = wordcraft_doc::Pos::new(wordcraft_doc::StoryRef::Body, wordcraft_doc::Path(vec![4]), 0);
        a.run("caret.set", json!({"pos": wordcraft_engine::cmd::pos_json(&at)})).unwrap();
        a.run("text.insert", json!({"text": "Thickness [1/2 inch] [5/8 inch], gap ___ mm. "})).unwrap();
        let r = a.run("spec.fields.detect", json!({})).unwrap();
        assert_eq!(r["added"], 2, "{r}");
        a.run("ui.spec.outlinePane", json!({"value": true, "view": "fields"})).unwrap();
        assert_eq!(a.speccraft.view, outline::View::Fields);
        assert_eq!(outline::field_list(&mut a)["count"], 2);
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        for open_only in [false, true] {
            a.speccraft.open_only = open_only;
            let out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::Panel::right("fill_ins_test").default_size(320.0).show(ui, |ui| outline::pane(&mut a, ui));
            });
            out.drop_without_applying_deltas();
        }
        let layout = a.session.layout();
        marks::marked(&mut a, &layout);
        let fields = a.speccraft.marks_cache.as_ref().unwrap().fields.clone();
        assert_eq!(fields.len(), 2);
        assert!(fields.iter().all(|f| !f.pieces.is_empty()));
        // Setting a choice shows in the list.
        a.run("spec.fields.set", json!({"id": "f0001", "option": 1})).unwrap();
        assert_eq!(outline::field_list(&mut a)["fields"][0]["value"], "5/8 inch");
    }

    #[test]
    fn edits_show_their_origin_in_the_outline_and_on_the_page() {
        let mut a = imported_app();
        // Reword p0005, add a paragraph after it.
        let at = wordcraft_doc::Pos::new(wordcraft_doc::StoryRef::Body, wordcraft_doc::Path(vec![4]), wordcraft_doc::para::OBJ.len_utf8());
        a.run("caret.set", json!({"pos": wordcraft_engine::cmd::pos_json(&at)})).unwrap();
        a.run("text.insert", json!({"text": "This "})).unwrap();
        a.run("spec.addParagraph", json!({"after": "p0005", "text": "Provide corner bead."})).unwrap();
        let o = outline::origins(&mut a);
        assert_eq!(o["counts"], json!({"added": 1, "master": 5, "modified": 1}));
        let layout = a.session.layout();
        let marks = marks::marked(&mut a, &layout);
        use wordcraft_engine::cmd::spec::edits::Origin;
        assert_eq!(marks.iter().find(|m| m.id == "p0005").unwrap().origin, Origin::Modified);
        assert_eq!(marks.iter().find(|m| m.id == "u0001").unwrap().origin, Origin::Added);
        // The outline draws filtered to changes, with the caret's details.
        a.speccraft.filter = outline::Filter::Changed;
        a.run("ui.spec.outlinePane", json!({"value": true, "view": "outline"})).unwrap();
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::Panel::right("edits_test").default_size(320.0).show(ui, |ui| outline::pane(&mut a, ui));
        });
        out.drop_without_applying_deltas();
        // Restore through the command the panel's button runs.
        a.run("spec.restore", json!({"id": "p0005"})).unwrap();
        assert_eq!(outline::origins(&mut a)["counts"], json!({"added": 1, "master": 6}));
    }

    #[test]
    fn rules_show_on_the_page_and_in_the_rules_view() {
        let mut a = imported_app();
        // SUMMARY (p0003) on requires "Section includes" (p0005); a recommendation on GENERAL.
        a.run("spec.rules.add", json!({"kind": "require", "if": [{"on": "p0003"}], "target": "p0005"})).unwrap();
        a.run("spec.rules.add", json!({"kind": "recommend", "if": [{"on": "p0002"}], "target": "p0003"})).unwrap();
        a.run("spec.activate", json!({"id": "p0002"})).unwrap();
        let layout = a.session.layout();
        let marks = marks::marked(&mut a, &layout);
        use wordcraft_engine::cmd::spec::rules::Standing;
        assert_eq!(marks.iter().find(|m| m.id == "p0003").unwrap().advice, Some(Standing::Suggested));
        a.run("spec.activate", json!({"id": "p0003"})).unwrap();
        let layout = a.session.layout();
        let marks = marks::marked(&mut a, &layout);
        use wordcraft_engine::cmd::spec::sections::State;
        assert_eq!(marks.iter().find(|m| m.id == "p0005").unwrap().state, State::Linked);
        a.run("spec.toggle", json!({"id": "p0005"})).unwrap();
        let layout = a.session.layout();
        let marks = marks::marked(&mut a, &layout);
        assert_eq!(marks.iter().find(|m| m.id == "p0005").unwrap().state, State::Overridden);
        // The Rules view and the outline details draw.
        a.run("ui.spec.outlinePane", json!({"value": true, "view": "rules"})).unwrap();
        assert_eq!(rules_view::rule_list(&mut a)["count"], 2);
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        for view in [outline::View::Rules, outline::View::Outline] {
            a.speccraft.view = view;
            let out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::Panel::right("rules_test").default_size(320.0).show(ui, |ui| outline::pane(&mut a, ui));
            });
            out.drop_without_applying_deltas();
        }
    }

    #[test]
    fn titles_and_divisions() {
        assert_eq!(title_case("GYPSUM BOARD"), "Gypsum Board");
        assert_eq!(title_case("Gypsum board"), "Gypsum board");
        assert_eq!(division("09 2900"), "09");
        assert_eq!(division(""), "");
        let info = json!({"sections": [{"file": "a.docx"}, {"file": "b.docx"}, {"file": "c.docx"}]});
        assert_eq!(moved(Some(&info), "c.docx", -2).unwrap(), ["c.docx", "a.docx", "b.docx"]);
        assert_eq!(moved(Some(&info), "a.docx", -1), None);
        assert_eq!(moved(Some(&info), "a.docx", i64::MAX), None);
    }
}
