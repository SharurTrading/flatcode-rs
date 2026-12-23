//! Inbound interfaces for Flatcode.
//!
//! This layer depends inward on the application API, never on concrete
//! adapters; the composition root wires adapters. The command-line interface is
//! the first entry point. MCP, the native GUI and the native harness are
//! deferred.

pub mod cli;
mod discovery;
mod impact;
mod inputs;
pub mod maintainer;
mod merge;
mod navigation;
mod project_context;
mod project_diagnostics;
mod project_map;
mod project_trace;
mod projects;
mod registry;
pub mod stage;
