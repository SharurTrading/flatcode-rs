modules! {
    "backend.component_family@0.1.0" => "component_family.rs" {
        binding: stringify!(use app_components::component_family::component_family;),
        interface: "component_family(&mut F, &C) -> Result<ComponentFamily<F::Input,F::Output>,FamilyError<F::Error>> where F: ComponentFactory<C> + ?Sized; ComponentFactory<C: ?Sized>::prepare(&C) -> Result<Context,Error>, input(&Context) -> Result<Input,Error>, output(&Context) -> Result<Output,Error> (each &mut self)",
        name: "Construct a family of related components",
        purpose: "Prepare one common context using a selected factory and construct its input and output components in order. Identify the first failed stage and return the family only on complete success.",
        assumption: "Factory methods run synchronously. The selected implementation owns compatibility rules and constructor effects. Previously constructed values are dropped on failure; external effects may persist.",
        example: "Select a file or in-memory transport adapter and construct its reader and writer from the same prepared context.",
        requires: &[],
        aliases: &["abstract factory", "component family factory", "paired constructors", "related products", "shared construction context"],
    }
    "backend.deferred_resource@0.1.0" => "deferred_resource.rs" {
        binding: stringify!(use app_components::deferred_resource::DeferredResource;),
        interface: "DeferredResource<T,F>::new(F), ready(&self) -> Option<&T>, get(&mut self) -> Result<&mut T,I>, invoke(&mut self, &Q, impl FnOnce(&mut T,&Q) -> Result<R,O>) -> Result<R,DeferredError<I,O>>, take(&mut self) -> Option<T> where F: FnMut() -> Result<T,I>, Q: ?Sized",
        name: "Retrying deferred resource and operation proxy",
        purpose: "Delay resource acquisition until needed, remain uninitialized after a failed attempt, reuse success until explicit release and distinguish initialization errors from operation errors.",
        assumption: "Exclusive synchronous access. Initializer and operation side effects belong to the caller. An operation error retains the resource and its mutations. The caller chooses retries and cleanup.",
        example: "Open an exporter connection only when a report arrives, retry failed connection acquisition on subsequent use and explicitly take a stale connection.",
        requires: &[],
        aliases: &["lazy initialization", "fallible lazy resource", "virtual proxy", "retryable initialization", "retry failed initialization", "lazy connection", "on demand acquisition"],
    }
    "backend.revision_initialization@0.1.0" => "revision_initialization.rs" {
        binding: stringify!(use app_components::revision_initialization::RevisionInitialization;),
        interface: "RevisionInitialization<T,E>::new(), get(&mut self, u64, impl FnOnce() -> Result<T,E>) -> Result<&T,&E>, clear(&mut self) -> Option<(u64,Result<T,E>)>",
        name: "Revision-aware initialization outcome cache",
        purpose: "Reuse successful and failed initialization outcomes at the same revision. Reinitialize at any different revision or after clearing and retain only the latest requested outcome.",
        assumption: "Equal revisions identify equivalent configuration and initializer semantics. Revision equality is the cache key, regardless of numerical ordering. Access is exclusive and synchronous.",
        example: "Compile a report configuration once per revision and show the same compilation diagnostic until the configuration changes or a retry is requested.",
        requires: &[],
        aliases: &["cached initialization error", "lazy error caching", "configuration revision cache", "retry on configuration change", "memoized initialization"],
    }
    "backend.active_resource@0.1.0" => "active_resource.rs" {
        binding: stringify!(use app_components::active_resource::ActiveResource;),
        interface: "ActiveResource<C,R>::try_new(C, impl FnOnce(&C) -> Result<R,E>) -> Result<Self,ActivationError<C,E>>, current(&self) -> (&C,&R), reconfigure(&mut self,C,impl FnOnce(&C) -> Result<R,E>) -> Result<Self,ActivationError<C,E>>, into_parts(self) -> (C,R)",
        name: "Construct-before-swap active resource",
        purpose: "Pair a resource with its configuration, build replacements before switching the pair, return the rejected configuration on failure and return the displaced pair on success.",
        assumption: "Exclusive synchronous construction and access. Constructors honor the supplied configuration. The caller controls external effects, cleanup and coordination with resource users.",
        example: "Connect a replacement exporter before swapping the active connection, preserving the old connection if reconfiguration fails.",
        requires: &[],
        aliases: &["create before replace", "fallible reconfiguration", "transactional resource replacement", "hot swap resource", "preserve active connection", "resource activation"],
    }
    "backend.startup_sequence@0.1.0" => "startup_sequence.rs" {
        binding: stringify!(use app_components::startup_sequence::run_startup;),
        interface: "run_startup(state, steps) -> StartupReport<E>, StartupStep {name, start, stop}",
        name: "Startup sequence with rollback",
        purpose: "Start ordered steps and stop the already-started ones in reverse order on the first failure.",
        assumption: "Stop functions must tolerate the state their start left behind. The report names every started and stopped step.",
        example: "Start storage, then workers, then listeners, unwinding cleanly on failure.",
        requires: &[],
        aliases: &["startup sequence", "ordered startup", "startup rollback"],
    }
}
