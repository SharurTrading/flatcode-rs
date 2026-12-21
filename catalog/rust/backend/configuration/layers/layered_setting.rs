//! Represent explicit configuration inheritance, assignment and clearing as distinct generic owned states.

/// One layer's instruction for an optional setting.
#[derive(Debug, PartialEq, Eq)]
pub enum LayeredSetting<T> {
    /// Preserve the lower-priority setting.
    Inherit,
    /// Replace with an explicitly supplied value.
    Set(T),
    /// Explicitly remove the setting.
    Clear,
}

impl<T> LayeredSetting<T> {
    /// Compose a higher-priority layer over this layer.
    #[must_use]
    pub fn overlay(self, higher: Self) -> Self {
        match higher {
            Self::Inherit => self,
            explicit => explicit,
        }
    }

    /// Resolve the setting against an inherited owned value.
    #[must_use]
    pub fn resolve(self, parent: Option<T>) -> Option<T> {
        match self {
            Self::Inherit => parent,
            Self::Set(value) => Some(value),
            Self::Clear => None,
        }
    }

    /// Borrow an assigned value, preserving the three-state semantics.
    #[must_use]
    pub const fn as_ref(&self) -> LayeredSetting<&T> {
        match self {
            Self::Inherit => LayeredSetting::Inherit,
            Self::Set(value) => LayeredSetting::Set(value),
            Self::Clear => LayeredSetting::Clear,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_inheritance_clear_and_explicit_assignment() {
        assert_eq!(
            LayeredSetting::Set(4)
                .overlay(LayeredSetting::Inherit)
                .resolve(Some(2)),
            Some(4)
        );
        assert_eq!(
            LayeredSetting::Set(4)
                .overlay(LayeredSetting::Clear)
                .resolve(Some(2)),
            None
        );
        assert_eq!(
            LayeredSetting::Clear
                .overlay(LayeredSetting::Set(8))
                .resolve(Some(2)),
            Some(8)
        );
    }

    #[test]
    fn preserves_nested_option_as_explicit_value() {
        let explicit = LayeredSetting::Set(None::<u8>);
        assert_eq!(explicit.as_ref(), LayeredSetting::Set(&None));
        assert_eq!(explicit.resolve(Some(Some(3))), Some(None));
        assert_eq!(LayeredSetting::Clear.resolve(Some(Some(3_u8))), None);
    }
}
