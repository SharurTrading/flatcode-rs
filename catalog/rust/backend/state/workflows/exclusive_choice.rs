//! First-choice-wins selection among mutually exclusive branches.

/// Records the single branch chosen at an exclusive decision point.
#[derive(Debug, Default)]
pub struct ExclusiveChoice<K> {
    chosen: Option<K>,
}

impl<K> ExclusiveChoice<K> {
    /// Creates a choice with no branch selected yet.
    #[must_use]
    pub fn new() -> Self {
        Self { chosen: None }
    }

    /// Selects a branch if none has been chosen yet.
    ///
    /// # Errors
    /// Returns the rejected branch unchanged when a choice already exists;
    /// the earlier choice stays selected.
    pub fn choose(&mut self, branch: K) -> Result<(), K> {
        if self.chosen.is_some() {
            return Err(branch);
        }
        self.chosen = Some(branch);
        Ok(())
    }

    /// Returns the chosen branch, if one was selected.
    #[must_use]
    pub fn chosen(&self) -> Option<&K> {
        self.chosen.as_ref()
    }

    /// Consumes the choice and returns the selected branch, if any.
    #[must_use]
    pub fn into_chosen(self) -> Option<K> {
        self.chosen
    }
}

impl<K: PartialEq> ExclusiveChoice<K> {
    /// Returns whether the given branch is the selected one.
    #[must_use]
    pub fn is_chosen(&self, branch: &K) -> bool {
        self.chosen.as_ref() == Some(branch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_choice_has_no_selection() {
        let choice: ExclusiveChoice<&str> = ExclusiveChoice::new();
        assert_eq!(choice.chosen(), None);
        assert!(!choice.is_chosen(&"left"));
        assert_eq!(choice.into_chosen(), None);
    }

    #[test]
    fn first_choice_is_recorded() {
        let mut choice = ExclusiveChoice::new();
        assert_eq!(choice.choose("left"), Ok(()));
        assert_eq!(choice.chosen(), Some(&"left"));
        assert!(choice.is_chosen(&"left"));
        assert!(!choice.is_chosen(&"right"));
    }

    #[test]
    fn later_choice_is_rejected_and_returns_its_branch() {
        let mut choice = ExclusiveChoice::new();
        choice
            .choose(String::from("left"))
            .expect("first choice wins");
        assert_eq!(
            choice.choose(String::from("right")),
            Err(String::from("right"))
        );
        assert_eq!(choice.chosen().map(String::as_str), Some("left"));
        assert!(choice.is_chosen(&String::from("left")));
    }

    #[test]
    fn choosing_same_branch_twice_is_still_rejected() {
        let mut choice = ExclusiveChoice::new();
        choice.choose(7).expect("first choice wins");
        assert_eq!(choice.choose(7), Err(7));
        assert_eq!(choice.chosen(), Some(&7));
    }

    #[test]
    fn into_chosen_returns_the_owned_selection() {
        let mut choice = ExclusiveChoice::new();
        choice
            .choose(String::from("only"))
            .expect("first choice wins");
        assert_eq!(choice.into_chosen(), Some(String::from("only")));
    }

    #[test]
    fn default_matches_new() {
        let choice: ExclusiveChoice<u32> = ExclusiveChoice::default();
        assert_eq!(choice.chosen(), None);
        assert_eq!(choice.into_chosen(), None);
    }
}
