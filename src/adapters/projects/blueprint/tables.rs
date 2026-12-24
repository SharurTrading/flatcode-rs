//! Keep the publication boundary private to the generated dispatcher.
use crate::domain::blueprint::{Blueprint, Field, Table};
use std::fmt::Write as _;

pub(super) fn copyable(plan: &Blueprint, record: &str) -> bool {
    plan.records[record]
        .values()
        .all(|kind| matches!(kind, Field::U64 | Field::Bool))
}

/// Keep a key argument distinct from the row that coders usually name after it.
pub(super) fn parameter(plan: &Blueprint, names: &[String], name: &str) -> String {
    let id = format!("{name}_id");
    let is_key = plan
        .tables
        .values()
        .any(|table| table.keys.iter().any(|key| key == name));
    if is_key && name != "id" && !name.ends_with("_id") && !names.contains(&id) {
        id
    } else {
        name.to_owned()
    }
}

pub(super) fn parameters(plan: &Blueprint, names: &[String]) -> Vec<String> {
    names
        .iter()
        .map(|name| parameter(plan, names, name))
        .collect()
}

fn keys(table: &Table) -> (String, String, String) {
    let names = table.keys.join(", ");
    let params = table
        .keys
        .iter()
        .map(|key| format!("{key}: u64"))
        .collect::<Vec<_>>()
        .join(", ");
    if table.keys.len() == 1 {
        ("u64".into(), names, params)
    } else {
        ("(u64, u64)".into(), format!("({names})"), params)
    }
}

pub(super) fn guidance(plan: &Blueprint, query: bool) -> String {
    let mut text = String::new();
    for (name, table) in &plan.tables {
        let params = parameters(plan, &table.keys)
            .iter()
            .map(|key| format!("{key}: u64"))
            .collect::<Vec<_>>()
            .join(", ");
        let record = &table.record;
        let fields = &plan.records[record];
        let fields = fields
            .iter()
            .map(|(key, ty)| format!("{key}: {}", super::render::field_type(*ty)))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(
            text,
            "\ncrate::domain::{record} {{ {fields} }}. state.get_{name}({params}) -> Option<{record}> (owned)."
        );
        if plan.defaults.contains_key(record) {
            text.push_str(" Use .unwrap_or_default() for an absent row.");
        }
        if !query {
            let _ = write!(text, " state.put_{name}({params}, value: {record}) -> ().");
        }
    }
    text
}

pub(super) fn source(plan: &Blueprint) -> String {
    let mut tables = String::new();
    let mut staged = String::new();
    let mut open = String::new();
    let mut publish = String::new();
    let mut access = String::new();
    for (name, table) in &plan.tables {
        let (key_type, key, params) = keys(table);
        let read = if copyable(plan, &table.record) {
            "copied"
        } else {
            "cloned"
        };
        let record = format!("crate::domain::{}", table.record);
        let _ = writeln!(tables, "{name}: HashMap<{key_type}, {record}>,");
        let _ = writeln!(
            staged,
            "{name}: SparseTransaction<'a, {key_type}, {record}, RandomState>,"
        );
        let _ = writeln!(open, "{name}: SparseTransaction::new(&mut tables.{name}),");
        let _ = writeln!(publish, "self.{name}.commit();");
        let _ = writeln!(
            access,
            "
            pub fn get_{name}(&self, {params}) -> Option<{record}> {{
                self.{name}.get(&{key}).{read}()
            }}

            pub fn put_{name}(&mut self, {params}, value: {record}) {{
                self.{name}.put({key}, value);
            }}"
        );
    }
    format!(
        "//! Committed rows and the changes a command stages before they are published.
        use crate::patterns::sparse_transaction::SparseTransaction;
        use std::collections::{{HashMap, hash_map::RandomState}};

        #[derive(Default)]
        pub(crate) struct Tables {{ {tables} }}

        pub struct Changes<'a> {{ {staged} }}

        impl<'a> Changes<'a> {{
            pub(super) fn begin(tables: &'a mut Tables) -> Self {{ Self {{ {open} }} }}
            pub(super) fn publish(self) {{ {publish} }}
            {access}
        }}
    "
    )
}
