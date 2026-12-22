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
    "ui.egui.conditional_fields@0.1.0" => "conditional_fields.rs" {
        binding: stringify!(use app_components::conditional_fields::conditional_fields;),
        interface: "conditional_fields(ui, &[ConditionalField]) -> Option<u64>",
        name: "Conditional form review",
        purpose: "Show which configuration fields are active or ignored and emit a request to inspect the relevant field.",
        assumption: "Caller evaluates conditions and provides explanatory text.",
        example: "Review effective settings before saving a configuration.",
        requires: &[],
        aliases: &["conditional configuration", "inactive settings"],
    }
    "ui.egui.field_mapping_editor@0.1.0" => "field_mapping_editor.rs" {
        binding: stringify!(use app_components::field_mapping_editor::field_mapping_editor;),
        interface: "field_mapping_editor(ui, &[MappingTarget], &[MappingSource], &mut BTreeMap<u64,u64>)",
        name: "Field mapping editor",
        purpose: "Maintain one-to-one field mapping and show available unmapped source columns for each target.",
        assumption: "Supply stable unique target and source IDs. Host validates required field coverage.",
        example: "Map imported columns onto a target schema.",
        requires: &[],
        aliases: &["column mapping", "schema mapper", "import setup"],
    }
    "ui.egui.shortcut_capture@0.1.0" => "shortcut_capture.rs" {
        binding: stringify!(use app_components::shortcut_capture::ShortcutCapture;),
        interface: "ShortcutCapture::default().show(ui, id, current) -> Option<KeyboardShortcut>",
        name: "Keyboard shortcut recording field",
        purpose: "Capture one non-Escape keyboard shortcut only while the explicit recorder owns focus; Escape cancels.",
        assumption: "Caller validates availability and updates the binding when a candidate is emitted.",
        example: "Rebind a workspace keyboard action.",
        requires: &[],
        aliases: &["record shortcut", "keyboard binding editor"],
    }
    "ui.egui.validation_gate@0.1.0" => "validation_gate.rs" {
        binding: stringify!(use app_components::validation_gate::validation_gate;),
        interface: "validation_gate(ui, &[ValidationMessage]) -> bool",
        name: "Validation gate summary",
        purpose: "Distinguish blocking validation errors from nonblocking warnings and show actionable messages to the user.",
        assumption: "Caller validates current draft and uses returned readiness to guard submission.",
        example: "Review required setup checks before continuing.",
        requires: &[],
        aliases: &["blocking validation", "warning summary", "form readiness"],
    }
    "ui.egui.wizard_controls@0.1.0" => "wizard_controls.rs" {
        architecture: true,
        binding: stringify!(use app_components::wizard_controls::wizard_controls;),
        interface: "wizard_controls(ui, &mut WizardProgress, valid) -> WizardEvent",
        name: "Validated wizard controls",
        purpose: "Expose sequential progress and a next or finish action enabled only when the active step validates.",
        assumption: "Host renders step fields and determines current validation status.",
        example: "Navigate a multi-step import form.",
        requires: &["ui.egui.wizard_progress@0.1.0"],
        aliases: &["wizard footer", "step navigation"],
    }
    "ui.egui.wizard_progress@0.1.0" => "wizard_progress.rs" {
        binding: stringify!(use app_components::wizard_progress::WizardProgress;),
        interface: "WizardProgress::new, advance, retreat, index",
        name: "Sequential form progress",
        purpose: "Track positive step count with explicit next validation and reversible backward navigation.",
        assumption: "Call advance only with the current step's validation result. Host retains field drafts.",
        example: "Guide an import or setup flow through validated steps.",
        requires: &[],
        aliases: &["wizard steps", "multi-step form"],
    }
    "ui.egui.toggle_row@0.1.0" => "toggle_row.rs" {
        binding: stringify!(use app_components::toggle_row::toggle_row;),
        interface: "toggle_row(ui, id, WorkbenchTheme, ToggleRowSpec, &mut bool) -> ToggleRowResponse",
        name: "Settings toggle row",
        purpose: "Render a title, description, modified-from-default dot, reset trigger and aligned toggle switch.",
        assumption: "Caller supplies a stable Id, owns the boolean setting and reacts to changed/reset flags.",
        example: "toggle_row(ui, id, theme, spec, &mut compact_mode)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["settings switch", "preference toggle", "reset default toggle"],
    }
    "ui.egui.settings_section@0.1.0" => "settings_section.rs" {
        binding: stringify!(use app_components::settings_section::settings_section;),
        interface: "settings_section(ui, id, WorkbenchTheme, title, description, modified_count, content) -> bool",
        name: "Grouped settings section",
        purpose: "Frame related settings rows with a heading, modified-count pill and section reset trigger.",
        assumption: "Caller supplies a stable Id, computes modified_count and applies reset when true is returned.",
        example: "settings_section(ui, id, theme, \"Appearance\", desc, count, body)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["settings group", "preferences card", "reset section"],
    }
    "ui.egui.tag_chip_input@0.1.0" => "tag_chip_input.rs" {
        binding: stringify!(use app_components::tag_chip_input::tag_chip_input;),
        interface: "tag_chip_input(ui, id, WorkbenchTheme, TagChipSpec, &mut Vec<String>, &mut String) -> TagChipResponse",
        name: "Multi-tag chip editor",
        purpose: "Edit normalized unique tags with Enter and comma commit, optional max count and accessible chip removal buttons.",
        assumption: "Caller owns the tag list and draft text buffer.",
        example: "tag_chip_input(ui, id, theme, spec, &mut tags, &mut draft)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["tag input", "chip editor", "token field"],
    }
    "ui.egui.slider_setting_row@0.1.0" => "slider_setting_row.rs" {
        binding: stringify!(use app_components::slider_setting_row::slider_setting_row;),
        interface: "slider_setting_row(ui, id, WorkbenchTheme, SliderRowSpec, &mut f32) -> SliderRowResponse",
        name: "Settings slider row",
        purpose: "Render a density-aware numeric settings row with title, description, modified indicator, formatted readout, reset trigger and slider.",
        assumption: "Caller owns the numeric value and supplies valid min/max/step bounds.",
        example: "slider_setting_row(ui, id, theme, spec, &mut font_size)",
        requires: &["ui.egui.theme_tokens@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["preference slider", "numeric setting", "range setting row"],
    }
    "ui.egui.date_range_state@0.1.0" => "date_range_state.rs" {
        binding: stringify!(use app_components::date_range_state::DateRangeState;),
        interface: "DateRangeState::new, try_set, set_mode, apply_preset, contains, range, last_error",
        name: "Validated calendar date range state",
        purpose: "Validate Gregorian date intervals under inclusive or exclusive bounds with named presets and non-clobbering typed errors.",
        assumption: "Construct dates with CalendarDate::new before updating the range state.",
        example: "state.apply_preset(today, DateRangePreset::Last7Days)",
        requires: &[],
        aliases: &["date range", "calendar interval", "date presets"],
    }
}
