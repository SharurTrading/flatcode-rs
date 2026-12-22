//! Extract declared Rust items without running build scripts, expanding macros or loading imports.
use crate::application::navigation::{Call, ProjectIndex, Symbol};
use proc_macro2::{Span, TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use syn::{
    parse::Parser,
    spanned::Spanned,
    visit::{self, Visit},
};

pub(super) fn parse(path: &str, text: &str) -> Result<Vec<Symbol>, String> {
    let file = syn::parse_file(text).map_err(|e| format!("line {}: {e}", e.span().start().line))?;
    // syn removes these prefixes before computing spans, retaining the shebang's newline.
    let content = text.strip_prefix('\u{feff}').unwrap_or(text);
    let parsed = file
        .shebang
        .as_deref()
        .and_then(|prefix| content.strip_prefix(prefix))
        .unwrap_or(content);
    let prefix_len = text.len().saturating_sub(parsed.len());
    let mut reader = Reader {
        text: parsed,
        module: std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default(),
        symbols: Vec::new(),
    };
    reader.visit_file(&file);
    if prefix_len != 0 {
        for symbol in &mut reader.symbols {
            symbol.range.start = symbol.range.start.saturating_add(prefix_len);
            symbol.range.end = symbol.range.end.saturating_add(prefix_len);
        }
    }
    Ok(reader.symbols)
}

struct Reader<'a> {
    text: &'a str,
    module: &'a str,
    symbols: Vec<Symbol>,
}

impl Reader<'_> {
    fn item(
        &mut self,
        id: &syn::Ident,
        kind: &str,
        attributes: &[syn::Attribute],
        span: Span,
        references: References,
    ) {
        self.symbols.push(Symbol {
            name: id.to_string(),
            qualified: format!("{}::{id}", self.module),
            line: id.span().start().line,
            end_line: span.end().line,
            range: span.byte_range(),
            docs: docs(attributes),
            signature: format!("{kind} {id}"),
            test: false,
            references: references.names,
            calls: references.calls,
        });
    }

    fn function(
        &mut self,
        attrs: &[syn::Attribute],
        sig: &syn::Signature,
        block: &syn::Block,
        span: Span,
    ) {
        let mut refs = References::default();
        refs.visit_signature(sig);
        refs.visit_block(block);
        let signature = self
            .text
            .get(sig.span().byte_range().start..block.brace_token.span.open().byte_range().start)
            .map_or_else(
                || format!("fn {}", sig.ident),
                |s| s.split_whitespace().collect::<Vec<_>>().join(" "),
            );
        self.symbols.push(Symbol {
            name: sig.ident.to_string(),
            qualified: format!("{}::{}", self.module, sig.ident),
            line: sig.ident.span().start().line,
            end_line: span.end().line,
            range: span.byte_range(),
            docs: docs(attrs),
            test: attrs
                .iter()
                .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test")),
            signature,
            references: refs.names,
            calls: refs.calls,
        });
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.function(&f.attrs, &f.sig, &f.block, f.span());
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.function(&f.attrs, &f.sig, &f.block, f.span());
    }
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let mut refs = References::default();
        refs.visit_fields(&item.fields);
        self.item(&item.ident, "struct", &item.attrs, item.span(), refs);
    }
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let mut refs = References::default();
        refs.visit_item_enum(item);
        self.item(&item.ident, "enum", &item.attrs, item.span(), refs);
    }
    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let mut refs = References::default();
        refs.visit_item_trait(item);
        self.item(&item.ident, "trait", &item.attrs, item.span(), refs);
    }
    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        let mut refs = References::default();
        refs.visit_type(&item.ty);
        self.item(&item.ident, "type", &item.attrs, item.span(), refs);
    }
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        let mut refs = References::default();
        refs.visit_item_const(item);
        self.item(&item.ident, "const", &item.attrs, item.span(), refs);
    }
}

fn docs(attributes: &[syn::Attribute]) -> String {
    attributes
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| {
            let syn::Meta::NameValue(value) = &attr.meta else {
                return None;
            };
            let syn::Expr::Lit(expr) = &value.value else {
                return None;
            };
            let syn::Lit::Str(text) = &expr.lit else {
                return None;
            };
            Some(text.value().trim().to_owned())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Default)]
struct References {
    names: BTreeMap<String, Option<usize>>,
    calls: Vec<Call>,
}

impl References {
    fn record(&mut self, name: String, line: Option<usize>) {
        self.names
            .entry(name)
            .and_modify(|previous| {
                if let Some(line) = line {
                    *previous = Some(previous.map_or(line, |old| old.min(line)));
                }
            })
            .or_insert(line);
    }

    // Opaque tokens retain name candidates without claiming an observed use.
    fn opaque_arguments(&mut self, tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Ident(id) => {
                    self.record(id.to_string(), None);
                }
                TokenTree::Group(group) => self.opaque_arguments(group.stream()),
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for References {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(function) = &*call.func {
            let start = function.path.span().start();
            self.calls.push(Call {
                target: function
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect(),
                line: start.line,
                column: start.column.saturating_add(1),
                end_line: call.span().end().line,
            });
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let mut names = path.segments.iter().rev().map(|s| &s.ident);
        if let Some(name) = names.next() {
            let reference = names
                .next()
                .map_or_else(|| name.to_string(), |parent| format!("{parent}::{name}"));
            self.record(reference, Some(name.span().start().line));
        }
        visit::visit_path(self, path);
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.record(
            call.method.to_string(),
            Some(call.method.span().start().line),
        );
        visit::visit_expr_method_call(self, call);
    }
    fn visit_macro(&mut self, invocation: &'ast syn::Macro) {
        let expressions =
            syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        if let Ok(arguments) = expressions.parse2(invocation.tokens.clone()) {
            for argument in &arguments {
                self.visit_expr(argument);
            }
        } else {
            self.opaque_arguments(invocation.tokens.clone());
        }
    }
}

// Prefer explicit module paths and same-file helpers before falling back to a bare name.
pub(super) fn link(index: &mut ProjectIndex) {
    let known: BTreeSet<_> = index
        .files
        .values()
        .flat_map(|f| &f.symbols)
        .map(|s| s.qualified.clone())
        .collect();
    for source in index.files.values_mut() {
        let local: BTreeMap<_, _> = source
            .symbols
            .iter()
            .map(|s| (s.name.clone(), s.qualified.clone()))
            .collect();
        for symbol in &mut source.symbols {
            let mut linked = References::default();
            for (reference, line) in std::mem::take(&mut symbol.references) {
                let name = if known.contains(&reference) {
                    reference
                } else if let Some((_, name)) = reference.rsplit_once("::") {
                    name.to_owned()
                } else {
                    local.get(&reference).cloned().unwrap_or(reference)
                };
                linked.record(name, line);
            }
            symbol.references = linked.names;
        }
    }
}
