modules! {
    "data.scripted_reader@0.1.0" => "scripted_reader.rs" {
        binding: stringify!(use app_components::scripted_reader::ScriptedReader;),
        interface: "ScriptedReader::new(steps:VecDeque<ReadStep>), Read, is_exhausted()",
        name: "Scripted reader",
        purpose: "Provide deterministic scripted short reads, interruptions, I/O failures and EOF through the standard Read trait.",
        assumption: "Byte steps are retained across smaller caller buffers; explicit End terminates reading; exhausting a script without End is a distinct I/O failure.",
        example: "ScriptedReader::new(steps)",
        requires: &[],
        aliases: &["scripted reader", "short read test"],
    }
    "data.scripted_writer@0.1.0" => "scripted_writer.rs" {
        binding: stringify!(use app_components::scripted_writer::ScriptedWriter;),
        interface: "ScriptedWriter::new(steps:VecDeque<WriteStep>), Write, bytes(), remaining_steps()",
        name: "Scripted writer",
        purpose: "Provide a deterministic standard Write implementation with scripted partial writes, zero writes and errors.",
        assumption: "Each nonempty write consumes one scripted step. Successful accepted bytes are retained for assertions. Flush succeeds without consuming a step.",
        example: "ScriptedWriter::new(steps)",
        requires: &[],
        aliases: &["scripted writer", "partial write test"],
    }
}
