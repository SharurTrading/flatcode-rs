modules! {
    "ui.egui.form_errors@0.1.0" => "form_errors.rs" {
        binding: stringify!(use app_components::form_errors::form_errors;),
        interface: "form_errors(ui, &[FieldError]) -> Option<Id>",
        name: "Form validation summary",
        purpose: "Present actionable field-specific validation messages and request focus for selected errors.",
        assumption: "Supply unique stable focus IDs and caller-authored messages.",
        example: "Focus a missing entry from the form error list.",
        requires: &[],
        aliases: &["validation summary", "error list", "field focus"],
    }
    "ui.egui.key_value_editor@0.1.0" => "key_value_editor.rs" {
        binding: stringify!(use app_components::key_value_editor::key_value_editor;),
        interface: "key_value_editor(ui, id, &mut [KeyValueRow]) -> KeyValueResponse",
        name: "Editable key-value rows",
        purpose: "Edit row values and emit explicit add and remove requests.",
        assumption: "The host owns identities, collection structure and validation.",
        example: "Edit metadata or record attributes.",
        requires: &[],
        aliases: &["key value fields", "row editor", "metadata editor"],
    }
    "ui.egui.multi_select_field@0.1.0" => "multi_select_field.rs" {
        binding: stringify!(use app_components::multi_select_field::multi_select_field;),
        interface: "multi_select_field(ui, id, label, &[SelectOption], &mut BTreeSet<u64>) -> bool",
        name: "Multi-select field",
        purpose: "Show a scrollable checkbox list with stable identifiers and preserve disabled selections.",
        assumption: "Supply complete options with unique IDs. The caller owns the selected values.",
        example: "Choose several record categories.",
        requires: &["ui.egui.select_field@0.1.0"],
        aliases: &["checkbox list", "multi select", "option list"],
    }
    "ui.egui.numeric_field@0.1.0" => "numeric_field.rs" {
        binding: stringify!(use app_components::numeric_field::numeric_field;),
        interface: "numeric_field(ui, id, label, &mut String, RangeInclusive<i64>) -> NumericFieldResponse",
        name: "Validated integer input",
        purpose: "Edit numeric text and report integer parsing and host range validation without replacing invalid text.",
        assumption: "Supply a nonempty inclusive range and handle committing the value in the host.",
        example: "Enter a record quantity with explicit limits.",
        requires: &[],
        aliases: &["integer field", "numeric input", "range validation"],
    }
    "ui.egui.select_field@0.1.0" => "select_field.rs" {
        binding: stringify!(use app_components::select_field::select_field;),
        interface: "select_field(ui, id, label, &[SelectOption], &mut Option<u64>) -> SelectFieldResponse",
        name: "Single-select dropdown",
        purpose: "Choose an enabled option by stable ID and normalize removed selections.",
        assumption: "Supply the complete choice list with unique option IDs.",
        example: "Select the status of a record.",
        requires: &[],
        aliases: &["combobox", "dropdown", "select input"],
    }
    "ui.egui.text_area@0.1.0" => "text_area.rs" {
        binding: stringify!(use app_components::text_area::text_area;),
        interface: "text_area(ui, id, label, &mut String, max_characters) -> TextAreaResponse",
        name: "Multiline text area",
        purpose: "Edit multiline text with a visible Unicode scalar count and explicit over-limit state.",
        assumption: "The caller determines the allowed character count and accepts or rejects submission.",
        example: "Enter a record description.",
        requires: &[],
        aliases: &["multiline input", "character count", "notes editor"],
    }
    "ui.egui.validated_text_field@0.1.0" => "validated_text_field.rs" {
        binding: stringify!(use app_components::validated_text_field::validated_text_field;),
        interface: "validated_text_field(ui, id, TextFieldLabels, &mut String, validate) -> ValidatedTextResponse",
        name: "Validated text field",
        purpose: "Show a labelled input and validate the resulting text with caller-supplied logic.",
        assumption: "The caller owns text and returns validation messages.",
        example: "Display a required-field error while editing.",
        requires: &[],
        aliases: &["text input", "field validation", "labelled input"],
    }
}
