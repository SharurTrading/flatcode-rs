modules! {
    "storage.with_seek_position@0.1.0" => "with_seek_position.rs" {
        binding: stringify!(use app_components::with_seek_position::with_seek_position;),
        interface: "with_seek_position(stream:&mut S,target:u64,operation:FnOnce(&mut S)->Result<T,E>)->Result<T,SeekScopeError<T,E>>",
        name: "With seek position",
        purpose: "Perform a fallible operation at a temporary seek position and explicitly restore the original position on normal return.",
        assumption: "Restoration is attempted after a target-seek failure and every returned operation outcome; if both operation and restoration fail both are retained.",
        example: "with_seek_position(&mut stream, target, operation)",
        requires: &[],
        aliases: &["with seek position", "restore file position"],
    }
}
