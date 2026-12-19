use super::{
    AREAS, ASYNC, BROWSE, Catalog, Completion, SHAPES, WorkbenchIcon, WorkbenchPalette,
    page_header::page_header, workbench_icon::paint_workbench_icon,
};
use eframe::egui::{self, Atom, Button, IdSalt, RichText, Ui, vec2};
use flatcode::application::{
    catalog::{Attribute, Constraint, PackageKind, SearchRequest, SearchResult},
    transactions::brief,
};

pub(super) struct Search {
    pub destination: u64,
    pub query: String,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            destination: SHAPES,
            query: String::new(),
        }
    }
}

impl Search {
    pub fn request(&self) -> SearchRequest {
        let mut request = SearchRequest::new(&self.query);
        request.modules_only = true;
        request.architectures_only = self.destination == SHAPES;
        request.completion = (self.destination == ASYNC).then_some(Completion::Asynchronous);
        request.folder = AREAS
            .iter()
            .find(|entry| entry.id == self.destination)
            .map(|area| area.detail.into());
        request.limit = usize::MAX;
        request
    }

    pub fn editor(&mut self, ui: &mut Ui) -> bool {
        let destination = BROWSE
            .iter()
            .chain(&AREAS)
            .find(|item| item.id == self.destination);
        let title = destination.map_or("Catalog", |entry| entry.label);
        let hint = if self.destination == SHAPES {
            "Choose a starting point and inspect the components it brings with it."
        } else {
            "Describe an operation, its constraints or an exact component ID."
        };
        page_header(ui, title, hint, |ui| {
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 70.0).max(80.0);
                let changed = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text(format!("Search {}…", title.to_lowercase()))
                            .desired_width(width)
                            .margin(egui::Margin::symmetric(12, 9)),
                    )
                    .changed();
                let clear = ui
                    .add_enabled(!self.query.is_empty(), Button::new("Clear"))
                    .clicked();
                if clear {
                    self.query.clear();
                }
                changed || clear
            })
            .inner
        })
    }
}

struct Component {
    name: String,
    pin: String,
    purpose: String,
    assumptions: String,
    asynchronous: bool,
    architecture: bool,
    children: Vec<String>,
    proof: Option<&'static str>,
}

impl Component {
    fn from_hit(hit: &SearchResult<'_>) -> Self {
        Self {
            name: hit.package.name.clone(),
            pin: hit.package.pin.to_string(),
            purpose: hit.package.purpose.clone(),
            assumptions: hit
                .variant
                .facts
                .iter()
                .filter_map(|fact| match fact {
                    Constraint::Attribute {
                        attribute: Attribute::Assumption,
                        value,
                    } => Some(value.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" "),
            asynchronous: hit
                .variant
                .facts
                .contains(&Constraint::Completion(Completion::Asynchronous)),
            architecture: hit.package.kind == PackageKind::Shape,
            proof: hit.proof_available(),
            children: hit
                .required_children
                .iter()
                .map(|child| child.child.pin.id.clone())
                .collect(),
        }
    }

    fn row(&self, ui: &mut Ui, colors: WorkbenchPalette, selected: bool) -> bool {
        let icon = if self.architecture {
            WorkbenchIcon::Dashboard
        } else {
            WorkbenchIcon::Document
        };
        let accent = if self.asynchronous {
            colors.success
        } else {
            colors.accent
        };
        let mode = if self.asynchronous { "ASYNC" } else { "SYNC" };
        let glyph = IdSalt::new("glyph");
        let label = RichText::new(&self.name).size(16.0).strong();
        let left = Atom::custom(glyph, vec2(19.0, 19.0));
        let meta = RichText::new(format!(
            "{mode}   ·   {} {}",
            self.children.len().saturating_add(1),
            if self.children.is_empty() {
                "part"
            } else {
                "parts"
            }
        ))
        .monospace()
        .size(11.5)
        .color(accent);
        let row = Button::selectable(selected, (left, label, Atom::grow(), meta))
            .min_size(vec2(ui.available_width(), 42.0))
            .truncate()
            .atom_ui(ui);
        if let Some(rect) = row.rect(glyph) {
            paint_workbench_icon(ui, rect, icon, accent);
        }
        ui.add(egui::Label::new(RichText::new(&self.purpose).weak()).wrap());
        ui.add_space(4.0);
        ui.separator();
        row.response.clicked()
    }
}

pub(super) struct Library {
    catalog: Catalog,
    hits: Vec<Component>,
    pub selected: usize,
}

impl Library {
    pub fn new(catalog: Catalog) -> Self {
        let mut library = Self {
            catalog,
            hits: Vec::new(),
            selected: 0,
        };
        library.refresh(&Search {
            destination: super::ALL,
            ..Default::default()
        });
        library
    }
    pub fn count(&self) -> usize {
        self.hits.len()
    }

    pub fn refresh(&mut self, search: &Search) {
        self.hits = self
            .catalog
            .search(&search.request())
            .results
            .iter()
            .map(Component::from_hit)
            .collect();
        self.selected = 0;
    }

    pub fn results(&self, ui: &mut Ui, colors: WorkbenchPalette) -> Option<usize> {
        ui.add_space(6.0);
        if self.hits.is_empty() {
            ui.label("No matches. Try fewer constraints or a different collection.");
            return None;
        }
        ui.label(
            RichText::new(format!(
                "{} {}",
                self.count(),
                if self.count() == 1 {
                    "MATCH"
                } else {
                    "MATCHES"
                }
            ))
            .small()
            .color(colors.muted),
        );
        let mut select = None;
        for (idx, hit) in self.hits.iter().enumerate() {
            if ui
                .push_id(&hit.pin, |ui| hit.row(ui, colors, idx == self.selected))
                .inner
            {
                select = Some(idx);
            }
        }
        select
    }

    pub fn inspector(&self, ui: &mut Ui, colors: WorkbenchPalette) {
        let Some(hit) = self.hits.get(self.selected) else {
            ui.weak("Select a component to inspect its contract.");
            return;
        };
        ui.add_space(6.0);
        ui.label(RichText::new(&hit.name).strong().size(18.0));
        ui.label(RichText::new(&hit.pin).monospace().color(colors.accent));
        ui.add_space(8.0);
        match brief(&hit.pin) {
            Ok(usage) => {
                if ui.button("Copy usage brief").clicked() {
                    ui.ctx().copy_text(usage);
                }
            }
            Err(error) => {
                ui.label(format!("Usage brief unavailable ({error})"));
            }
        }
        if let Some(claim) = hit.proof {
            ui.label(format!("Verus can check {claim}."));
            if ui.button("Copy proof command").clicked() {
                ui.ctx()
                    .copy_text(format!("flatcode-dev prove {}", hit.pin));
            }
        }
        if ui.button("Copy assemble command").clicked() {
            ui.ctx()
                .copy_text(format!("flatcode-dev assemble {} ../components", hit.pin));
        }
        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new("Assumptions").strong());
        ui.add(egui::Label::new(RichText::new(&hit.assumptions).weak()).wrap());
        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new(format!("Dependencies   {}", hit.children.len())).strong());
        for child in &hit.children {
            ui.label(RichText::new(child).monospace().color(colors.muted));
        }
    }
}
