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
    "storage.confined_path@0.1.0" => "confined_path.rs" {
        binding: stringify!(use app_components::confined_path::confined_join;),
        interface: "confined_join(root, relative) -> Result<PathBuf, ConfinedPathError>",
        name: "Confined lexical path join",
        purpose: "Join a relative path under a root, rejecting absolute paths and escapes above the root.",
        assumption: "Purely lexical: symlinks inside the root are not resolved and can still point outside.",
        example: "Join a user-supplied filename under an upload directory.",
        requires: &[],
        aliases: &["confined join", "path traversal guard", "safe join"],
    }
}
