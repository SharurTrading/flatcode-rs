//! Composite workspace for navigating diagnostics while editing.
use crate::{
    diagnostic_browser::{Diagnostic, DiagnosticBrowser},
    pane_switcher::{PaneChoice, pane_switcher},
    tool_console::{ConsoleLine, tool_console},
    tool_drawer::tool_drawer,
};
use eframe::egui::{Id, Ui};
/// Retained diagnostic filter and current drawer tab.
#[derive(Default, Debug)]
pub struct DiagnosticsWorkspace {
    panel: DiagnosticBrowser,
    selected: Option<u64>,
}
/// Workspace output.
pub struct DiagnosticsResponse<R> {
    /// Active diagnostic request, if any.
    pub diagnostic: Option<u64>,
    /// Output of the main editor slot.
    pub main: R,
}
impl DiagnosticsWorkspace {
    /// Renders the primary editor and optionally its diagnostic drawer.
    pub fn show<R>(
        &mut self,
        ui: &mut Ui,
        id: Id,
        diagnostics: &[Diagnostic<'_>],
        output: &[ConsoleLine<'_>],
        open: bool,
        main: impl FnOnce(&mut Ui) -> R,
    ) -> DiagnosticsResponse<R> {
        let response = tool_drawer(
            ui,
            id,
            open,
            |ui| {
                pane_switcher(
                    ui,
                    &[
                        PaneChoice {
                            id: 1,
                            label: "Problems",
                            enabled: true,
                        },
                        PaneChoice {
                            id: 2,
                            label: "Output",
                            enabled: true,
                        },
                    ],
                    &mut self.selected,
                );
                ui.separator();
                if self.selected == Some(2) {
                    tool_console(ui, id.with("console"), output, true);
                    None
                } else {
                    self.panel.show(ui, diagnostics)
                }
            },
            main,
        );
        DiagnosticsResponse {
            diagnostic: response.drawer.flatten(),
            main: response.main,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{diagnostic_browser::DiagnosticSeverity, tool_console::ConsoleTone};
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn switching_drawer_tabs_keeps_editor_and_active_tool_content() {
        let diagnostics = [Diagnostic {
            id: 1,
            severity: DiagnosticSeverity::Error,
            location: "src",
            message: "Missing token",
        }];
        let logs = [ConsoleLine {
            source: "Build",
            message: "Finished",
            tone: ConsoleTone::Output,
        }];
        let context = Context::default();
        let mut state = DiagnosticsWorkspace::default();
        for (selected, expected) in [(Some(1), "Missing token"), (Some(2), "Finished")] {
            state.selected = selected;
            let mut output = context.run_ui(RawInput::default(), |ui| {
                let response =
                    state.show(ui, Id::unique("tools"), &diagnostics, &logs, true, |ui| {
                        ui.label("Editor");
                        42
                    });
                assert_eq!(response.main, 42);
                assert_eq!(response.diagnostic, None);
            });
            output.textures_delta.clear();
            for label in [expected, "Editor"] {
                assert!(
                    output
                        .shapes
                        .iter()
                        .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
                );
            }
        }
    }
}
