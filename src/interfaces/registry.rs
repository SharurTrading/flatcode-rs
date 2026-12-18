use crate::application::{
    receipts::{self, ReceiptTools, ReceiptTrust},
    transactions::Build,
};

pub(super) fn dispatch(
    args: &[String],
    tools: &impl ReceiptTools,
    trust: &impl ReceiptTrust,
) -> Result<String, String> {
    let [action, pin, first, rest @ ..] = args else {
        return Err("expected registry candidate|rerun|reuse PACKAGE FILE [OPTIONS]".into());
    };
    let (output, names) = match (action.as_str(), rest) {
        ("rerun", [out, names @ ..]) => (Some(out), names),
        ("candidate" | "reuse", names) => (None, names),
        _ => {
            return Err(
                "expected candidate PACKAGE OUT, rerun PACKAGE IN OUT or reuse PACKAGE RELEASE"
                    .into(),
            );
        }
    };
    let Build::Pages(bindings) = Build::select(pin, names).map_err(|e| e.to_string())? else {
        return Err("registry evidence is available only for numeric.floor_div".into());
    };
    match output {
        Some(out) => receipts::rerun(tools, pin, &bindings, first, out),
        None if action == "candidate" => receipts::candidate(tools, pin, &bindings, first),
        None => receipts::reuse(tools, trust, pin, &bindings, first),
    }
    .map_err(|e| e.to_string())
}
