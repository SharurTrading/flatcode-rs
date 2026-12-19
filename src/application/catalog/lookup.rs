//! Resolve a discovery query once. A match never establishes a type or behavior guarantee.

use std::{cmp::Ordering, collections::BTreeSet};

use super::{
    Attribute, Catalog, Compatibility, Constraint, Item, Package, PackageKind, PackagePin,
    SearchRequest, SearchResult, Variant, index, library,
};

pub(super) fn identifiers(text: &str) -> impl Iterator<Item = &str> {
    text.split(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .filter(|word| !word.is_empty())
}

fn mentions(variant: &Variant, name: &str) -> bool {
    variant.facts.iter().any(|fact| {
        matches!(fact, Constraint::Attribute {attribute: Attribute::Interface, value}
            if identifiers(value).any(|word| word == name))
    })
}

fn names_function(package: &Package, variant: &Variant, name: &str, alias: &str) -> bool {
    package.pin.id.rsplit('.').next() == Some(name)
        || package.aliases.iter().any(|entry| entry == alias)
        || variant.facts.iter().any(|fact| {
            matches!(fact, Constraint::Attribute {attribute: Attribute::Interface, value}
                if identifiers(value).next() == Some(name))
        })
}

fn within(folder: &str, prefix: &str) -> bool {
    folder == prefix
        || folder
            .strip_prefix(prefix)
            .is_some_and(|tail| tail.starts_with('/'))
}

fn topic(folder: &str, query: &str) -> bool {
    within(folder, query) || folder.split('/').any(|part| part == query)
}

pub(super) enum Lookup<'a> {
    Browse,
    Identity(&'a str),
    Function(&'a str, String),
    Topic(&'a str),
    Interface(&'a str),
    Text(&'a str, BTreeSet<&'a str>),
}

impl<'a> Lookup<'a> {
    pub(super) fn new(catalog: &Catalog, request: &'a SearchRequest, normalized: &'a str) -> Self {
        let query = request.query.trim();
        if query.is_empty() {
            return Self::Browse;
        }
        if query.contains('@')
            || (query.contains('.') && !query.contains(char::is_whitespace))
            || catalog.packages.keys().any(|pin| pin.id == query)
        {
            return Self::Identity(query);
        }
        if query.contains('/') && !query.contains(char::is_whitespace) {
            return Self::Topic(query);
        }
        let normalized = index::request_subject(normalized);
        // A slot can be implemented by a package outside the module tree.
        if request.target().is_some() || !request.requirements().is_empty() {
            return Self::Text(normalized, index::query_words(normalized));
        }
        let name = query.strip_suffix("()").unwrap_or(query);
        if !name.contains(char::is_whitespace)
            && let Some(owner) = library::declaring_module(name)
            && catalog.packages.get(&owner.package_pin()) == Some(&owner.package())
        {
            return Self::Identity(owner.pin);
        }
        if !name.contains(char::is_whitespace) && (name.contains('_') || name != query) {
            let alias = name.replace('_', " ");
            if catalog.packages.values().any(|package| {
                package
                    .variants
                    .iter()
                    .any(|v| names_function(package, v, name, &alias))
            }) {
                return Self::Function(name, alias);
            }
        }
        if !query.contains(char::is_whitespace)
            && library::FOLDERS.iter().any(|(path, items)| {
                topic(path, query)
                    && items
                        .iter()
                        .any(|item| catalog.packages.contains_key(&item.package_pin()))
            })
        {
            return Self::Topic(query);
        }
        if query.starts_with(char::is_uppercase)
            && !query.contains(char::is_whitespace)
            && catalog
                .packages
                .values()
                .any(|package| package.variants.iter().any(|v| mentions(v, query)))
        {
            return Self::Interface(query);
        }
        Self::Text(normalized, index::query_words(normalized))
    }

    pub(super) fn relevance(&self, catalog: &Catalog, pin: &PackagePin) -> usize {
        match self {
            Self::Browse | Self::Interface(_) => 1,
            Self::Function(..) => 1000,
            Self::Identity(query) => {
                if pin.id == *query || pin.to_string() == *query {
                    1000
                } else {
                    0
                }
            }
            Self::Topic(query) => {
                usize::from(Item::folder(&pin.to_string()).is_some_and(|path| topic(path, query)))
            }
            Self::Text(query, terms) => catalog
                .terms
                .get(pin)
                .map_or(0, |index| index.relevance(query, terms)),
        }
    }

    pub(super) fn composition_bonus(&self, catalog: &Catalog, hit: &SearchResult<'_>) -> usize {
        let Self::Text(_, terms) = self else {
            return 0;
        };
        if hit.package.kind != PackageKind::Shape
            || terms.len() < 3
            || hit.required_children.is_empty()
            || hit.compatibility != Compatibility::Compatible
            || !hit.open_slots.is_empty()
        {
            return 0;
        }
        let Some(root) = catalog.terms.get(&hit.package.pin) else {
            return 0;
        };
        root.combined_weight(terms, |term| {
            hit.required_children.iter().any(|part| {
                catalog
                    .terms
                    .get(&part.child.pin)
                    .is_some_and(|child| child.names(term))
            })
        })
    }

    // Surface larger building blocks when browsing, then the closest enclosing
    // component once the agent has selected specific parts.
    pub(super) fn compare_scope(
        &self,
        request: &SearchRequest,
        left: &SearchResult<'_>,
        right: &SearchResult<'_>,
    ) -> Ordering {
        let size = left
            .required_children
            .len()
            .cmp(&right.required_children.len());
        if !request.includes.is_empty() {
            size
        } else if matches!(self, Self::Topic(_) | Self::Interface(_))
            || request.interface_name.is_some()
        {
            let shape = |hit: &SearchResult<'_>| hit.package.kind == PackageKind::Shape;
            shape(right).cmp(&shape(left)).then(size.reverse())
        } else if let Self::Text(_, terms) = self {
            let names_area = |hit: &SearchResult<'_>| {
                hit.package
                    .pin
                    .id
                    .split_once('.')
                    .is_some_and(|(area, _)| terms.contains(area))
            };
            names_area(right).cmp(&names_area(left))
        } else {
            Ordering::Equal
        }
    }

    pub(super) fn matches_variant(&self, package: &Package, variant: &Variant) -> bool {
        match self {
            Self::Interface(name) => mentions(variant, name),
            Self::Function(name, alias) => names_function(package, variant, name, alias),
            _ => true,
        }
    }
}

impl SearchRequest {
    pub(super) fn accepts_package(&self, package: &Package) -> bool {
        if self.architectures_only && package.kind != PackageKind::Shape {
            return false;
        }
        if !self.modules_only && self.folder.is_none() {
            return true;
        }
        Item::folder(&package.pin.to_string()).is_some_and(|path| {
            self.folder
                .as_deref()
                .is_none_or(|prefix| within(path, prefix))
        })
    }

    pub(super) fn accepts_variant(&self, pin: &PackagePin, variant: &Variant) -> bool {
        (!self.proof_only || Item::proof_for(pin, variant).is_some())
            && self
                .interface_name
                .as_deref()
                .is_none_or(|name| mentions(variant, name))
            && self
                .completion
                .is_none_or(|mode| variant.facts.contains(&Constraint::Completion(mode)))
            && self
                .boundary
                .is_none_or(|rule| variant.facts.contains(&Constraint::Boundary(rule)))
            && self
                .overflow
                .is_none_or(|rule| variant.facts.contains(&Constraint::Overflow(rule)))
    }
}

impl SearchResult<'_> {
    pub(super) fn covers(&self, parts: &BTreeSet<(PackagePin, String)>) -> bool {
        self.compatibility == Compatibility::Compatible
            && self.open_slots.is_empty()
            && parts
                .iter()
                .all(|(pin, variant)| self.requires(pin, variant))
    }

    pub(super) fn requires(&self, pin: &PackagePin, variant: &str) -> bool {
        self.required_children.iter().any(|part| {
            part.child.pin == *pin && part.child.variant == variant && part.variant.is_some()
        })
    }
}
