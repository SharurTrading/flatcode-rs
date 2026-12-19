//! Compact, source-derived public declarations of embedded Rust modules.
use proc_macro2::{Span, TokenStream, TokenTree};
use std::{collections::BTreeSet, ops::Range};
use syn::{
    Attribute, Fields, ImplItem, Item, ItemImpl, TraitItem, Type, UseTree, Visibility,
    spanned::Spanned,
};

struct SourceTokens<'a> {
    tokens: Vec<(Range<usize>, &'a str)>,
}

fn token_ranges(tokens: TokenStream, ranges: &mut Vec<Range<usize>>) {
    for token in tokens {
        if let TokenTree::Group(group) = token {
            ranges.push(group.span_open().byte_range());
            token_ranges(group.stream(), ranges);
            ranges.push(group.span_close().byte_range());
        } else {
            ranges.push(token.span().byte_range());
        }
    }
}

impl<'a> SourceTokens<'a> {
    fn new(source: &'a str, tokens: TokenStream) -> Result<Self, &'static str> {
        let mut ranges = Vec::new();
        token_ranges(tokens, &mut ranges);
        ranges.sort_unstable_by_key(|range| (range.start, range.end));
        ranges.dedup();
        let mut tokens = Vec::new();
        for range in ranges {
            let piece = source
                .get(range.clone())
                .ok_or("invalid source token span")?;
            // proc_macro2 represents doc comments as attributes with the comment span.
            if !piece.is_empty() && !piece.starts_with("//") && !piece.starts_with("/*") {
                tokens.push((range, piece));
            }
        }
        Ok(Self { tokens })
    }

    fn fragment(&self, span: Span) -> String {
        let range = span.byte_range();
        self.between(range.start, range.end)
    }

    fn between(&self, start: usize, end: usize) -> String {
        let first = self
            .tokens
            .partition_point(|(range, _)| range.start < start);
        let mut text = String::new();
        let mut previous_end = start;
        let mut previous_piece = "";
        for (range, piece) in self.tokens.iter().skip(first) {
            if range.end > end {
                break;
            }
            if !text.is_empty()
                && previous_end < range.start
                && !matches!(*piece, ")" | "]" | ">" | "," | ";")
                && !matches!(previous_piece, "(" | "[" | "<")
            {
                text.push(' ');
            }
            text.push_str(piece);
            previous_end = range.end;
            previous_piece = piece;
        }
        text
    }

    fn header(&self, start: Span, brace: Span) -> String {
        self.between(start.byte_range().start, brace.byte_range().start)
    }

    fn fields(&self, fields: &Fields, restricted: bool) -> String {
        let mut visible = Vec::new();
        let mut hidden = false;
        for field in fields {
            if (restricted && !public(&field.vis)) || conditional(&field.attrs) {
                hidden = true;
                if matches!(fields, Fields::Unnamed(_)) {
                    visible.push("..".to_owned());
                }
                continue;
            }
            let visibility = if restricted { "pub " } else { "" };
            let ty = self.fragment(field.ty.span());
            let text = field.ident.as_ref().map_or_else(
                || format!("{visibility}{ty}"),
                |name| format!("{visibility}{name}: {ty}"),
            );
            visible.push(text);
        }
        match fields {
            Fields::Named(_) => {
                if hidden {
                    visible.push("..".to_owned());
                }
                format!(" {{ {} }}", visible.join(", "))
            }
            Fields::Unnamed(_) => format!("({})", visible.join(", ")),
            Fields::Unit => String::new(),
        }
    }

    fn structure(&self, item: &syn::ItemStruct) -> String {
        let start = item.vis.span();
        let fields = self.fields(&item.fields, true);
        match &item.fields {
            Fields::Named(named) => format!(
                "{}{fields}",
                self.header(start, named.brace_token.span.open())
            ),
            Fields::Unnamed(unnamed) => {
                let header = self.header(start, unnamed.paren_token.span.open());
                let clause = item
                    .generics
                    .where_clause
                    .as_ref()
                    .map_or_else(String::new, |clause| {
                        format!(" {}", self.fragment(clause.span()).trim_end_matches(','))
                    });
                format!("{header}{fields}{clause};")
            }
            Fields::Unit => self.between(
                start.byte_range().start,
                item.semi_token
                    .as_ref()
                    .map_or(item.ident.span().byte_range().end, |semi| {
                        semi.span.byte_range().end
                    }),
            ),
        }
    }

    fn enumeration(&self, item: &syn::ItemEnum) -> String {
        let header = self.header(item.vis.span(), item.brace_token.span.open());
        let variants: Vec<_> = item
            .variants
            .iter()
            .filter(|variant| !conditional(&variant.attrs))
            .map(|variant| {
                let fields = self.fields(&variant.fields, false);
                let name = &variant.ident;
                format!("{name}{fields}")
            })
            .collect();
        format!("{header} {{ {} }}", variants.join(", "))
    }

    fn trait_item(&self, item: &syn::ItemTrait) -> String {
        let header = self.header(item.vis.span(), item.brace_token.span.open());
        let members: Vec<_> = item
            .items
            .iter()
            .filter_map(|member| match member {
                TraitItem::Fn(method) if !conditional(&method.attrs) => {
                    let signature = self.fragment(method.sig.span());
                    let end = if method.default.is_some() {
                        " { .. }"
                    } else {
                        ";"
                    };
                    Some(format!("{}{end}", signature.trim_end_matches(',')))
                }
                TraitItem::Type(ty) if !conditional(&ty.attrs) => Some(self.between(
                    ty.type_token.span.byte_range().start,
                    ty.semi_token.span.byte_range().end,
                )),
                TraitItem::Const(value) if !conditional(&value.attrs) => Some(self.between(
                    value.const_token.span.byte_range().start,
                    value.ty.span().byte_range().end,
                )),
                _ => None,
            })
            .collect();
        format!("{header} {{\n  {}\n}}", members.join("\n  "))
    }

    fn implementation(&self, item: &ItemImpl) -> Option<String> {
        let header = self.header(item.impl_token.span, item.brace_token.span.open());
        if item.trait_.is_some() {
            return Some(header);
        }
        let methods: Vec<_> = item
            .items
            .iter()
            .filter_map(|member| match member {
                ImplItem::Fn(method) if public(&method.vis) && !conditional(&method.attrs) => {
                    Some(format!(
                        "pub {}",
                        self.fragment(method.sig.span()).trim_end_matches(',')
                    ))
                }
                _ => None,
            })
            .collect();
        (!methods.is_empty()).then(|| format!("{header} {{\n  {}\n}}", methods.join(";\n  ")))
    }
}

fn public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

// A syntax index cannot resolve cfg conditions as they would be in the consumer's build.
fn conditional(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr"))
}

fn public_name(item: &Item) -> Option<String> {
    let (name, visibility, attrs) = match item {
        Item::Struct(item) => (&item.ident, &item.vis, &item.attrs),
        Item::Enum(item) => (&item.ident, &item.vis, &item.attrs),
        Item::Type(item) => (&item.ident, &item.vis, &item.attrs),
        Item::Trait(item) => (&item.ident, &item.vis, &item.attrs),
        _ => return None,
    };
    (public(visibility) && !conditional(attrs)).then(|| name.to_string())
}

fn reexport_names(tree: &UseTree, parent: Option<&syn::Ident>, names: &mut Vec<String>) {
    match tree {
        UseTree::Path(path) => reexport_names(&path.tree, Some(&path.ident), names),
        UseTree::Name(name) if name.ident == "self" => {
            names.extend(parent.map(ToString::to_string));
        }
        UseTree::Name(name) => names.push(name.ident.to_string()),
        UseTree::Rename(rename) => names.push(rename.rename.to_string()),
        UseTree::Glob(_) => names.push("*".to_owned()),
        UseTree::Group(group) => {
            for child in &group.items {
                reexport_names(child, parent, names);
            }
        }
    }
}

pub(super) struct Summary {
    pub text: String,
    pub types: Vec<(String, String)>,
}

pub(super) fn summarize(
    source: &str,
    tokens: TokenStream,
    items: &[Item],
) -> Result<Summary, &'static str> {
    let source = SourceTokens::new(source, tokens)?;
    let names: BTreeSet<_> = items.iter().filter_map(public_name).collect();
    let mut lines = Vec::new();
    let mut types = Vec::new();
    for item in items {
        let (line, attrs) = match item {
            Item::Fn(item) if public(&item.vis) => (
                format!(
                    "pub {}",
                    source.fragment(item.sig.span()).trim_end_matches(',')
                ),
                &item.attrs,
            ),
            Item::Struct(item) if public(&item.vis) => (source.structure(item), &item.attrs),
            Item::Enum(item) if public(&item.vis) => (source.enumeration(item), &item.attrs),
            Item::Trait(item) if public(&item.vis) => (source.trait_item(item), &item.attrs),
            Item::Type(item) if public(&item.vis) => (
                source.between(
                    item.vis.span().byte_range().start,
                    item.semi_token.span.byte_range().end,
                ),
                &item.attrs,
            ),
            Item::Use(item) if public(&item.vis) => {
                let mut exports = Vec::new();
                reexport_names(&item.tree, None, &mut exports);
                (format!("reexports: {}", exports.join(", ")), &item.attrs)
            }
            Item::Impl(item) if matches!(item.self_ty.as_ref(), Type::Path(path) if path.path.segments.last().is_some_and(|segment| names.contains(&segment.ident.to_string()))) =>
            {
                let Some(implementation) = source.implementation(item) else {
                    continue;
                };
                (implementation, &item.attrs)
            }
            _ => continue,
        };
        if !conditional(attrs) {
            lines.extend(
                attrs
                    .iter()
                    .filter(|attr| attr.path().is_ident("derive"))
                    .map(|attr| source.fragment(attr.span())),
            );
            if let Some(name) = public_name(item) {
                types.push((name, line.clone()));
            }
            lines.push(line);
        }
    }
    Ok(Summary {
        text: lines.join("\n"),
        types,
    })
}
