modules! {
    "backend.layered_setting@0.1.0" => "layered_setting.rs" {
        binding: stringify!(use app_components::layered_setting::LayeredSetting;),
        interface: "LayeredSetting<T>::Inherit, Set(value), Clear, overlay(higher), resolve(parent:Option<T>)->Option<T>",
        name: "Layered setting",
        purpose: "Represent explicit configuration inheritance, assignment and clearing as distinct generic owned states.",
        assumption: "Layer precedence is provided by the caller; a higher explicit value or clear overrides lower state, while inheritance preserves it.",
        example: "LayeredSetting::Set(value)",
        requires: &[],
        aliases: &["layered setting"],
    }
}
