//! Extract declared Rust items without running build scripts, expanding macros or loading imports.
use crate::application::navigation::{ProjectIndex, Symbol};
use proc_macro2::{TokenStream, TokenTree};
use std::collections::BTreeSet;
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
};

pub(super) fn parse(path: &str, bytes: &[u8]) -> Result<Vec<Symbol>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let file = syn::parse_file(text).map_err(|e| format!("line {}: {e}", e.span().start().line))?;
    let mut reader = Reader {
        text,
        module: std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default(),
        symbols: Vec::new(),
    };
    reader.visit_file(&file);
    Ok(reader.symbols)
}

struct Reader<'a> {
    text: &'a str,
    module: &'a str,
    symbols: Vec<Symbol>,
}

impl Reader<'_> {
    fn item(&mut self, id: &syn::Ident, kind: &str, references: References) {
        self.symbols.push(Symbol {
            name: id.to_string(),
            qualified: format!("{}::{id}", self.module),
            line: id.span().start().line,
            signature: format!("{kind} {id}"),
            test: false,
            references: references.0,
        });
    }

    fn function(&mut self, attrs: &[syn::Attribute], sig: &syn::Signature, block: &syn::Block) {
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
            test: attrs
                .iter()
                .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test")),
            signature,
            references: refs.0,
        });
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.function(&f.attrs, &f.sig, &f.block);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.function(&f.attrs, &f.sig, &f.block);
    }
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let mut refs = References::default();
        refs.visit_fields(&item.fields);
        self.item(&item.ident, "struct", refs);
    }
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let mut refs = References::default();
        refs.visit_item_enum(item);
        self.item(&item.ident, "enum", refs);
    }
    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let mut refs = References::default();
        refs.visit_item_trait(item);
        self.item(&item.ident, "trait", refs);
    }
    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        let mut refs = References::default();
        refs.visit_type(&item.ty);
        self.item(&item.ident, "type", refs);
    }
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        let mut refs = References::default();
        refs.visit_item_const(item);
        self.item(&item.ident, "const", refs);
    }
}

#[derive(Default)]
struct References(BTreeSet<String>);

impl References {
    // Assertion macros can contain the only reference to a function under test.
    fn arguments(&mut self, tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Ident(id) => {
                    self.0.insert(id.to_string());
                }
                TokenTree::Group(group) => self.arguments(group.stream()),
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for References {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let mut names = path.segments.iter().rev().map(|s| &s.ident);
        if let Some(name) = names.next() {
            if let Some(parent) = names.next() {
                self.0.insert(format!("{parent}::{name}"));
            } else {
                self.0.insert(name.to_string());
            }
        }
        visit::visit_path(self, path);
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.0.insert(call.method.to_string());
        visit::visit_expr_method_call(self, call);
    }
    fn visit_macro(&mut self, invocation: &'ast syn::Macro) {
        self.arguments(invocation.tokens.clone());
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
        let local: std::collections::BTreeMap<_, _> = source
            .symbols
            .iter()
            .map(|s| (s.name.clone(), s.qualified.clone()))
            .collect();
        for symbol in &mut source.symbols {
            symbol.references = std::mem::take(&mut symbol.references)
                .into_iter()
                .map(|reference| {
                    if known.contains(&reference) {
                        return reference;
                    }
                    if let Some((_, name)) = reference.rsplit_once("::") {
                        return name.to_owned();
                    }
                    local.get(&reference).cloned().unwrap_or(reference)
                })
                .collect();
        }
    }
}
