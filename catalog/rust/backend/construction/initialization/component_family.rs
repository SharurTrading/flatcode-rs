//! Construct related input and output components through one selected factory.

/// A factory for related components which share one preparation step.
///
/// Implementations supply the compatibility rules for their own components.
/// A caller can select an implementation before building a whole family.
pub trait ComponentFactory<Config: ?Sized> {
    /// Context shared by the two construction steps.
    type Context;
    /// Component that receives input.
    type Input;
    /// Component that sends output.
    type Output;
    /// Error produced by preparation or either constructor.
    type Error;

    /// Prepares a context for both components.
    ///
    /// # Errors
    /// Reports implementation-specific preparation failures.
    fn prepare(&mut self, config: &Config) -> Result<Self::Context, Self::Error>;

    /// Builds the input component from the prepared context.
    ///
    /// # Errors
    /// Reports implementation-specific input construction failures.
    fn input(&mut self, context: &Self::Context) -> Result<Self::Input, Self::Error>;

    /// Builds the output component from the same prepared context.
    ///
    /// # Errors
    /// Reports implementation-specific output construction failures.
    fn output(&mut self, context: &Self::Context) -> Result<Self::Output, Self::Error>;
}

/// The stage that failed and its original error.
#[derive(Debug, PartialEq, Eq)]
pub enum FamilyError<E> {
    /// Context preparation failed.
    Prepare(E),
    /// Input construction failed.
    Input(E),
    /// Output construction failed.
    Output(E),
}

/// Related input and output components constructed together.
pub struct ComponentFamily<I, O> {
    /// Input component.
    pub input: I,
    /// Output component.
    pub output: O,
}

/// Outcome from constructing both products of one factory.
pub type FamilyResult<C, F> = Result<
    ComponentFamily<<F as ComponentFactory<C>>::Input, <F as ComponentFactory<C>>::Output>,
    FamilyError<<F as ComponentFactory<C>>::Error>,
>;

/// Prepares one context and constructs the two components in order using the
/// same selected factory and context.
///
/// # Errors
/// Stops at the first failure and identifies its stage. Drops any context or
/// input component already produced on failure. Caller-defined external side
/// effects may persist.
///
/// # Panics
/// Panics from the supplied factory or destructors propagate.
pub fn component_family<C: ?Sized, F: ComponentFactory<C> + ?Sized>(
    factory: &mut F,
    config: &C,
) -> FamilyResult<C, F> {
    let context = factory.prepare(config).map_err(FamilyError::Prepare)?;
    let input = factory.input(&context).map_err(FamilyError::Input)?;
    let output = factory.output(&context).map_err(FamilyError::Output)?;
    Ok(ComponentFamily { input, output })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    struct Receiver<'a> {
        context: Rc<String>,
        dropped: &'a Cell<bool>,
    }

    impl Drop for Receiver<'_> {
        fn drop(&mut self) {
            self.dropped.set(true);
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Stage {
        Prepare,
        Input,
        Output,
    }

    struct PortFactory<'a> {
        scheme: &'a str,
        calls: Vec<&'static str>,
        fail: Option<Stage>,
        dropped: &'a Cell<bool>,
    }

    impl<'a> ComponentFactory<str> for PortFactory<'a> {
        type Context = Rc<String>;
        type Input = Receiver<'a>;
        type Output = Rc<String>;
        type Error = &'static str;

        fn prepare(&mut self, config: &str) -> Result<Self::Context, Self::Error> {
            self.calls.push("prepare");
            if self.fail == Some(Stage::Prepare) {
                return Err("unsupported host");
            }
            Ok(Rc::new(format!("{}://{config}", self.scheme)))
        }

        fn input(&mut self, context: &Self::Context) -> Result<Self::Input, Self::Error> {
            self.calls.push("input");
            if self.fail == Some(Stage::Input) {
                return Err("receiver closed");
            }
            Ok(Receiver {
                context: Rc::clone(context),
                dropped: self.dropped,
            })
        }

        fn output(&mut self, context: &Self::Context) -> Result<Self::Output, Self::Error> {
            self.calls.push("output");
            if self.fail == Some(Stage::Output) {
                return Err("sender closed");
            }
            Ok(Rc::clone(context))
        }
    }

    #[test]
    fn both_components_share_one_context_from_selected_factory() {
        let dropped = Cell::new(false);
        for scheme in ["memory", "file"] {
            let mut factory = PortFactory {
                scheme,
                calls: Vec::new(),
                fail: None,
                dropped: &dropped,
            };

            let family = component_family(&mut factory, "reports").expect("build ports");
            assert_eq!(factory.calls, ["prepare", "input", "output"]);
            assert_eq!(*family.input.context, format!("{scheme}://reports"));
            assert!(Rc::ptr_eq(&family.input.context, &family.output));
        }
    }

    #[test]
    fn preparation_failure_skips_both_components() {
        let dropped = Cell::new(false);
        let mut factory = PortFactory {
            scheme: "memory",
            calls: Vec::new(),
            fail: Some(Stage::Prepare),
            dropped: &dropped,
        };

        assert!(matches!(
            component_family(&mut factory, "reports"),
            Err(FamilyError::Prepare("unsupported host"))
        ));
        assert_eq!(factory.calls, ["prepare"]);
        assert!(!dropped.get());
    }

    #[test]
    fn input_failure_skips_output_construction() {
        let dropped = Cell::new(false);
        let mut factory = PortFactory {
            scheme: "memory",
            calls: Vec::new(),
            fail: Some(Stage::Input),
            dropped: &dropped,
        };

        assert!(matches!(
            component_family(&mut factory, "reports"),
            Err(FamilyError::Input("receiver closed"))
        ));
        assert_eq!(factory.calls, ["prepare", "input"]);
        assert!(!dropped.get());
    }

    #[test]
    fn output_failure_drops_already_constructed_input() {
        let dropped = Cell::new(false);
        let mut factory = PortFactory {
            scheme: "memory",
            calls: Vec::new(),
            fail: Some(Stage::Output),
            dropped: &dropped,
        };

        assert!(matches!(
            component_family(&mut factory, "reports"),
            Err(FamilyError::Output("sender closed"))
        ));
        assert_eq!(factory.calls, ["prepare", "input", "output"]);
        assert!(dropped.get());
    }
}
