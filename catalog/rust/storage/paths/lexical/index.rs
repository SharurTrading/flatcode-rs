modules! {
    "storage.relative_lexical_path@0.1.0" => "relative_lexical_path.rs" {
        binding: stringify!(use app_components::relative_lexical_path::relative_lexical_path;),
        interface: "relative_lexical_path(base:&Path,target:&Path)->Result<PathBuf,RelativePathError>",
        name: "Relative lexical path",
        purpose: "Compute a relative path between two pre-normalized lexical paths sharing the same path anchor.",
        assumption: "Neither input may contain a parent component. Relative inputs share the caller's origin. This operation compares components without filesystem lookup.",
        example: "relative_lexical_path(&base, &target)",
        requires: &[],
        aliases: &["relative lexical path", "relative path validation"],
    }
}
