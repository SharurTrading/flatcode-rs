//! A compact, caller-owned disclosure tree for structured navigation.
use eframe::egui::{Button, Ui, vec2};
use std::collections::BTreeSet;

/// A destination and its nested destinations.
#[derive(Debug)]
pub struct OutlineNode<'a> {
    /// Stable unique node identifier.
    pub id: u64,
    /// Visible destination.
    pub label: &'a str,
    /// Child destinations.
    pub children: &'a [OutlineNode<'a>],
}

/// Shows expanded nodes and returns a selection request.
///
/// Disclosure clicks only change expansion. Collapsed descendants are not rendered.
pub fn outline_tree(
    ui: &mut Ui,
    nodes: &[OutlineNode<'_>],
    selected: Option<u64>,
    expanded: &mut BTreeSet<u64>,
) -> Option<u64> {
    let mut activation = None;
    for node in nodes {
        ui.push_id(node.id, |ui| {
            ui.horizontal(|ui| {
                if node.children.is_empty() {
                    ui.add_space(ui.spacing().interact_size.x);
                } else {
                    let open = expanded.contains(&node.id);
                    if ui
                        .small_button(if open { "▾" } else { "▸" })
                        .on_hover_text(if open { "Collapse" } else { "Expand" })
                        .clicked()
                    {
                        if open {
                            expanded.remove(&node.id);
                        } else {
                            expanded.insert(node.id);
                        }
                    }
                }
                if ui
                    .add(
                        Button::selectable(selected == Some(node.id), node.label)
                            .min_size(vec2(ui.available_width(), 24.0))
                            .truncate(),
                    )
                    .clicked()
                {
                    activation = Some(node.id);
                }
            });
            if expanded.contains(&node.id) {
                ui.indent("children", |ui| {
                    activation = outline_tree(ui, node.children, selected, expanded).or(activation);
                });
            }
        });
    }
    activation
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn only_expanded_descendants_are_rendered() {
        let children = [OutlineNode {
            id: 2,
            label: "parse",
            children: &[],
        }];
        let nodes = [OutlineNode {
            id: 1,
            label: "source",
            children: &children,
        }];
        let context = Context::default();
        let mut expanded = BTreeSet::new();
        for open in [false, true] {
            if open {
                expanded.insert(1);
            }
            let mut output = context.run_ui(RawInput::default(), |ui| {
                assert_eq!(outline_tree(ui, &nodes, None, &mut expanded), None);
            });
            output.textures_delta.clear();
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "source"))
            );
            assert_eq!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "parse")),
                open
            );
        }
    }
}
