//! Author-defined private search surfaces. The original assertions still need both inspectors.
use syn::{ImplItem, Item, Type, Visibility};

const RANKED: &str = r#"
mod submission;
pub fn selected_ids() -> Vec<u64> {
    let mut index = submission::RecordIndex::default();
    index.replace(1, (), "apple");
    index.replace(2, (), "apple");
    index.remove(1);
    index.page("apple", 0, std::num::NonZeroUsize::MIN).1
}
"#;

const SCORES: &str = r#"
mod submission;
pub fn selected_ids() -> Vec<u64> {
    let mut index = submission::term_postings::TermPostings::default();
    index.replace(1, "pear");
    index.replace(2, "apple");
    submission::term_scores(&index, "apple").into_keys().collect()
}
"#;

const FACETED: &str = r#"
mod submission;
pub fn selected_ids() -> Vec<u64> {
    let mut index = submission::FacetedRecordIndex::default();
    index.replace(1, (), "apple", ["red"]);
    index.replace(2, (), "apple", ["red"]);
    index.replace(3, (), "apple", ["green"]);
    index.remove(1);
    index.page("apple", &[vec!["red"]], 0, std::num::NonZeroUsize::MIN).ids
}
"#;

fn inspector_visibility<'a>(
    items: &'a [Item],
    owner: &str,
    inspector: &str,
) -> Option<&'a Visibility> {
    let mut found = None;
    for item in items {
        let Item::Impl(block) = item else { continue };
        let Type::Path(path) = block.self_ty.as_ref() else {
            continue;
        };
        let Some(name) = path.path.segments.last() else {
            continue;
        };
        if block.trait_.is_some() || name.ident != owner {
            continue;
        }
        for member in &block.items {
            if let ImplItem::Fn(method) = member
                && method.sig.ident == inspector
            {
                if found.is_some() {
                    return None;
                }
                found = Some(&method.vis);
            }
        }
    }
    found
}

pub(super) struct Projection {
    pub source: String,
    pub caller: Option<&'static str>,
}

pub(super) fn project(
    pin: &str,
    source: &str,
    items: &[Item],
) -> Result<Option<Projection>, String> {
    let (owner, inspector, caller) = match pin {
        "search.record_index@0.1.0" => ("RecordIndex", "get", Some(RANKED)),
        "search.faceted_record_index@0.1.0" => ("FacetedRecordIndex", "get", Some(FACETED)),
        "search.term_scores@0.1.0" => {
            return Ok(Some(Projection {
                source: source.to_owned(),
                caller: Some(SCORES),
            }));
        }
        "search.term_postings@0.1.0" => ("TermPostings", "prefix", None),
        _ => return Ok(None),
    };
    let Some(Visibility::Public(public)) = inspector_visibility(items, owner, inspector) else {
        return Err(format!("{pin}: expected one public {owner}::{inspector}"));
    };
    let mut source = source.to_owned();
    source.replace_range(public.span.byte_range(), "#[cfg(test)]\n");
    Ok(Some(Projection { source, caller }))
}
