use crate::application::{
    catalog::Item,
    receipts::{self, CatalogTools, CatalogTrust, Operation, ReceiptTools, ReceiptTrust},
    transactions::Build,
};

const MODULE_USAGE: &str =
    "expected candidate MODULE OUT --revision COMMIT, rerun MODULE IN OUT or reuse MODULE RELEASE";

pub(super) fn dispatch(
    args: &[String],
    projects: &impl CatalogTools,
    tools: &impl ReceiptTools,
    trust: &(impl ReceiptTrust + CatalogTrust),
) -> Result<String, String> {
    let [action, pin, first, rest @ ..] = args else {
        return Err("expected registry candidate|rerun|reuse PACKAGE FILE [OPTIONS]".into());
    };
    if Item::lookup(pin).is_some() {
        let build = Build::select(pin, &[]).map_err(|e| e.to_string())?;
        let operation = match (action.as_str(), rest) {
            ("candidate", [flag, revision]) if flag == "--revision" => Operation::Candidate {
                revision,
                out: first,
            },
            ("rerun", [out]) => Operation::Rerun { source: first, out },
            ("reuse", []) => Operation::Reuse { source: first },
            _ => return Err(MODULE_USAGE.into()),
        };
        return receipts::catalog(projects, trust, &build, operation).map_err(|e| e.to_string());
    }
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
        return Err("expected a catalog module or numeric.floor_div".into());
    };
    match output {
        Some(out) => receipts::rerun(tools, pin, &bindings, first, out),
        None if action == "candidate" => receipts::candidate(tools, pin, &bindings, first),
        None => receipts::reuse(tools, trust, pin, &bindings, first),
    }
    .map_err(|e| e.to_string())
}
