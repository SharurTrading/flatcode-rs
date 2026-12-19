//! Diagnostic browsing with independent severity and text filters.
use eframe::egui::{Button, Label, RichText, ScrollArea, TextEdit, Ui};

/// Diagnostic importance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    /// Failure requiring attention.
    Error,
    /// Potential issue.
    Warning,
    /// Informational message.
    Info,
}

impl DiagnosticSeverity {
    const fn label(self) -> &'static str {
        match self {
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Info => "Info",
        }
    }
}

/// A navigable diagnostic.
#[derive(Clone, Copy, Debug)]
pub struct Diagnostic<'a> {
    /// Stable diagnostic identifier.
    pub id: u64,
    /// Severity.
    pub severity: DiagnosticSeverity,
    /// Location or source.
    pub location: &'a str,
    /// Explanation.
    pub message: &'a str,
}

/// Local filters for a diagnostic panel.
#[derive(Debug, Default)]
pub struct DiagnosticBrowser {
    query: String,
    severity: Option<DiagnosticSeverity>,
}

impl DiagnosticBrowser {
    fn matches(&self, diagnostic: &Diagnostic<'_>) -> bool {
        let query = self.query.to_lowercase();
        self.severity
            .is_none_or(|level| level == diagnostic.severity)
            && query.split_whitespace().all(|word| {
                diagnostic.message.to_lowercase().contains(word)
                    || diagnostic.location.to_lowercase().contains(word)
            })
    }

    /// Displays a filtered list and emits a selected diagnostic ID.
    pub fn show(&mut self, ui: &mut Ui, diagnostics: &[Diagnostic<'_>]) -> Option<u64> {
        ui.add(
            TextEdit::singleline(&mut self.query)
                .hint_text("Filter diagnostics")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(self.severity.is_none(), "All")
                .clicked()
            {
                self.severity = None;
            }
            for level in [
                DiagnosticSeverity::Error,
                DiagnosticSeverity::Warning,
                DiagnosticSeverity::Info,
            ] {
                if ui
                    .selectable_label(self.severity == Some(level), level.label())
                    .clicked()
                {
                    self.severity = Some(level);
                }
            }
        });
        ui.separator();
        let mut selected = None;
        ScrollArea::vertical().show(ui, |ui| {
            let mut count = 0usize;
            for entry in diagnostics.iter().filter(|entry| self.matches(entry)) {
                count = count.saturating_add(1);
                ui.push_id(entry.id, |ui| {
                    let color = match entry.severity {
                        DiagnosticSeverity::Error => ui.visuals().error_fg_color,
                        DiagnosticSeverity::Warning => ui.visuals().warn_fg_color,
                        DiagnosticSeverity::Info => ui.visuals().text_color(),
                    };
                    ui.label(RichText::new(entry.severity.label()).small().color(color));
                    if ui
                        .add(Button::new(entry.message).frame(false).wrap())
                        .clicked()
                    {
                        selected = Some(entry.id);
                    }
                    ui.add(
                        Label::new(RichText::new(entry.location).monospace().small().weak()).wrap(),
                    );
                    ui.separator();
                });
            }
            if count == 0 {
                ui.label(RichText::new("No matching diagnostics").weak());
            }
        });
        selected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn query_and_severity_filter_conjoin_and_render_matches() {
        let entries = [
            Diagnostic {
                id: 1,
                severity: DiagnosticSeverity::Warning,
                location: "src/main.rs",
                message: "Unused field",
            },
            Diagnostic {
                id: 2,
                severity: DiagnosticSeverity::Error,
                location: "src/main.rs",
                message: "Missing field",
            },
        ];
        let mut state = DiagnosticBrowser {
            query: "MAIN field".into(),
            severity: Some(DiagnosticSeverity::Error),
        };
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(state.show(ui, &entries), None);
        });
        output.textures_delta.clear();
        let rendered = |value| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == value))
        };
        assert!(rendered("Missing field"));
        assert!(!rendered("Unused field"));
    }
}
