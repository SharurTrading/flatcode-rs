use super::{Build, JobApp, SelectionError};

/// Give a client the parameter contract for one supported local recipe.
///
/// # Errors
/// Rejects an unsupported package or version.
pub fn brief(pin: &str) -> Result<String, SelectionError> {
    let build = Build::select(pin, &[])?;
    let guidance = match build {
        Build::Pages(_) => {
            "Count complete groups only. The caller must reject zero.\nReturn just four space-separated names from the requested API in this order:\nFUNCTION_NAME COUNT_PARAMETER SIZE_PARAMETER RESULT_NAME\nExample for pallets: full_pallets carton_count cartons_per_pallet pallets\nUse identifiers only. Never put the package ID, types, code or example numbers in these fields."
        }
        Build::Jobs { app, .. } => {
            let mut message = format!(
                "{}\nThe backend owns job state. Submit attempts dispatch once. Retry pending jobs explicitly.\nThe default rule accepts every instant at or after the schedule.\nFor an inclusive upper bound, return --window-ms followed by a positive integer in milliseconds. Use digits only, no separators or units. Example for two seconds: --window-ms 2000",
                build.pin()
            );
            if app == JobApp::Desktop {
                message.push_str("\nUse --title followed by one business name (up to 24 characters) for the window and header. Keep the shared controls, focus behaviour and status colours.");
            }
            return Ok(message);
        }
    };
    Ok(format!("{}\n{guidance}", build.pin()))
}
