use super::{Build, SelectionError};

/// Give a client the parameter contract for one supported local recipe.
///
/// # Errors
/// Rejects an unsupported package or version.
pub fn brief(pin: &str) -> Result<String, SelectionError> {
    let build = Build::select(pin, &[])?;
    let guidance = match build {
        Build::Library(ref library) => {
            let item = library.primary;
            let inherited = library.pins().skip(1).collect::<Vec<_>>();
            let includes = if inherited.is_empty() {
                String::new()
            } else {
                format!(
                    "\nIncludes source and local tests: {}",
                    inherited.join(", ")
                )
            };
            let proof = item.proof.map_or_else(String::new, |claim| {
                format!(
                    "\nOptional proof of {claim} — run flatcode prove {}",
                    item.pin
                )
            });
            return Ok(format!(
                "{} · {} (local, unpublished)\n{} {}\n{}\nInterface: {}\nExample: {}{includes}{proof}",
                item.pin,
                item.name,
                item.purpose,
                item.assumption,
                item.binding,
                item.interface,
                item.example
            ));
        }
        Build::Pages(_) => {
            "Count complete groups only. Use ceiling division to include a partial page. The caller must reject zero.\nDefault job list: full_pages_for_items item_count page_size pages. Omit all four names to use this API.\nReturn just four space-separated names from the requested API in this order:\nFUNCTION_NAME COUNT_PARAMETER SIZE_PARAMETER RESULT_NAME\nExample for pallets: full_pallets carton_count cartons_per_pallet pallets\nUse identifiers only. Never put the package ID, types, code or example numbers in these fields."
        }
        Build::Application(ref app) => {
            let mut lines = vec![build.pin().to_owned(), app.recipe.guidance.to_owned()];
            lines.extend(app.recipe.parameters.iter().map(ToString::to_string));
            return Ok(lines.join("\n"));
        }
    };
    Ok(format!("{}\n{guidance}", build.pin()))
}
