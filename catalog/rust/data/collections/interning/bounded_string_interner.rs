//! Intern owned strings into stable compact symbol identities with explicit retained-symbol and UTF-8 byte budgets.

use std::{collections::BTreeMap, sync::Arc};

/// Stable symbol identity within its originating interner.
///
/// Supply symbols only to the interner that issued them; identities are not globally unique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Symbol(usize);

/// Reason a new symbol could not be interned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternIssue {
    /// Retained symbol count would exceed configured maximum.
    Symbols,
    /// Retained UTF-8 byte count would exceed configured maximum.
    Bytes,
    /// Symbol position storage allocation failed.
    Capacity,
}

/// Interning failure retaining original owned string.
#[derive(Debug, PartialEq, Eq)]
pub struct InternError {
    /// Rejected string.
    pub value: String,
    /// Why insertion failed.
    pub issue: InternIssue,
}

/// Append-only string interner with shared immutable string allocations.
pub struct BoundedStringInterner {
    max_symbols: usize,
    max_bytes: usize,
    bytes: usize,
    values: Vec<Arc<str>>,
    symbols: BTreeMap<Arc<str>, Symbol>,
}

impl BoundedStringInterner {
    /// Construct an empty interner without preallocating declared budgets.
    #[must_use]
    pub fn new(max_symbols: usize, max_bytes: usize) -> Self {
        Self {
            max_symbols,
            max_bytes,
            bytes: 0,
            values: Vec::new(),
            symbols: BTreeMap::new(),
        }
    }

    /// Lookup an existing symbol without inserting or cloning text.
    #[must_use]
    pub fn lookup(&self, value: &str) -> Option<Symbol> {
        self.symbols.get(value).copied()
    }

    /// Intern a new value or reuse an existing equal value.
    ///
    /// # Errors
    /// Returns original owned input if a logical budget or symbol storage reservation is exceeded.
    pub fn intern(&mut self, value: String) -> Result<Symbol, InternError> {
        if let Some(symbol) = self.lookup(&value) {
            return Ok(symbol);
        }
        if self.values.len() >= self.max_symbols {
            return Err(InternError {
                value,
                issue: InternIssue::Symbols,
            });
        }
        let Some(bytes) = self
            .bytes
            .checked_add(value.len())
            .filter(|&bytes| bytes <= self.max_bytes)
        else {
            return Err(InternError {
                value,
                issue: InternIssue::Bytes,
            });
        };
        if self.values.try_reserve(1).is_err() {
            return Err(InternError {
                value,
                issue: InternIssue::Capacity,
            });
        }
        let symbol = Symbol(self.values.len());
        let value = Arc::<str>::from(value);
        self.values.push(Arc::clone(&value));
        self.symbols.insert(value, symbol);
        self.bytes = bytes;
        Ok(symbol)
    }

    /// Borrow the canonical string for a known symbol.
    #[must_use]
    pub fn resolve(&self, symbol: Symbol) -> Option<&str> {
        self.values.get(symbol.0).map(AsRef::as_ref)
    }

    /// Return number of distinct retained symbols.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Return whether no symbol has been retained.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Return retained UTF-8 byte count, counting each canonical string once.
    #[must_use]
    pub const fn bytes(&self) -> usize {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_equal_text_reuses_symbol_and_budget() {
        let mut interner = BoundedStringInterner::new(1, 3);
        let first = interner.intern(String::from("abc")).expect("fits");
        let second = interner.intern(String::from("abc")).expect("existing");
        assert_eq!(first, second);
        assert_eq!(interner.resolve(first), Some("abc"));
        assert_eq!(interner.lookup("abc"), Some(first));
        assert_eq!((interner.len(), interner.bytes()), (1, 3));
        assert!(Arc::ptr_eq(
            &interner.values[0],
            interner.symbols.keys().next().expect("exists")
        ));
    }

    #[test]
    fn returns_original_values_on_symbol_or_byte_limit() {
        let mut interner = BoundedStringInterner::new(2, 4);
        let existing = interner.intern(String::from("日")).expect("fits");
        assert_eq!(
            interner.intern(String::from("é")),
            Err(InternError {
                value: String::from("é"),
                issue: InternIssue::Bytes
            })
        );
        assert_eq!((interner.len(), interner.bytes()), (1, 3));
        assert_eq!(interner.resolve(existing), Some("日"));
        assert!(interner.intern(String::from("a")).is_ok());
        assert_eq!(
            interner.intern(String::from("b")),
            Err(InternError {
                value: String::from("b"),
                issue: InternIssue::Symbols
            })
        );
    }
}
