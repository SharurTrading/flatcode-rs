//! Regression cases from prior retrieval runs. New wording belongs in held-out trials.
use flatcode::application::catalog::{Catalog, SearchRequest};

#[test]
fn saved_operation_descriptions_keep_their_component_on_the_shortlist() {
    let catalog = Catalog::pilot().expect("valid development catalog");
    let mut misses = Vec::new();
    for line in include_str!("fixtures/discovery.tsv").lines() {
        let (expected, query) = line.split_once('\t').expect("target and query");
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        request.limit = 3;
        let report = catalog.search(&request);
        if !report
            .results
            .iter()
            .any(|result| result.package.pin.id == expected)
        {
            let ids = report
                .results
                .iter()
                .map(|r| r.package.pin.id.as_str())
                .collect::<Vec<_>>();
            misses.push(format!("{query}: need {expected}, found {ids:?}"));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}

#[test]
fn stable_input_order_and_latest_revision_are_different_contracts() {
    let catalog = Catalog::pilot().expect("valid development catalog");
    for (query, pin) in [
        (
            "group entries by category rank by points stable ties select winners",
            "data.top_k_by_group",
        ),
        (
            "group by category and select top entrants by score with stable ties",
            "data.top_k_by_group",
        ),
        (
            "group positive-point entries by category and select top entrant IDs preserving tie order",
            "data.top_k_by_group",
        ),
        (
            "rank festival entrants by category points preserving stable ties and filtering zero scores",
            "data.top_k_by_group",
        ),
        (
            "rank newest revision per team and category",
            "data.current_top_by_group",
        ),
        (
            "latest revision top scores per group",
            "data.current_top_by_group",
        ),
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        assert_eq!(
            catalog
                .search(&request)
                .results
                .first()
                .map(|r| r.package.pin.id.as_str()),
            Some(pin),
            "{query}"
        );
    }
}

#[test]
fn completion_filters_do_not_authorize_a_boundary_change() {
    use flatcode::application::catalog::{Compatibility, Completion};
    let catalog = Catalog::pilot().expect("valid development catalog");
    let mut request =
        SearchRequest::for_slot("job.command_sender", "job_runner.command_sender").expect("slot");
    request.completion = Some(Completion::Synchronous);
    let filtered = catalog.search(&request);
    assert_eq!(filtered.total_matches, 2);
    assert_eq!(filtered.results[0].variant.name, "immediate");
    assert_eq!(
        filtered.results[0].compatibility,
        Compatibility::NeedsDecision
    );
    assert_eq!(filtered.results[1].variant.name, "blocking");
    assert_eq!(filtered.results[1].compatibility, Compatibility::Rejected);
    request.completion = Some(Completion::Asynchronous);
    let filtered = catalog.search(&request);
    assert_eq!(filtered.total_matches, 1);
    assert_eq!(
        filtered.results[0].compatibility,
        Compatibility::Unsupported
    );
}

#[test]
fn filters_only_accept_declared_behavior_before_paging() {
    use flatcode::application::catalog::{Boundary, Completion, Overflow};
    let catalog = Catalog::pilot().unwrap();
    let mut request = SearchRequest::new("");
    request.proof_only = true;
    request.boundary = Some(Boundary::Exclusive);
    request.limit = 1;
    request.offset = 1;
    let page = catalog.search(&request);
    assert_eq!(page.total_matches, 2);
    assert_eq!(page.results[0].package.pin.id, "data.page_range");
    request.overflow = Some(Overflow::ReturnNone);
    request.offset = 0;
    let page = catalog.search(&request);
    assert_eq!(page.total_matches, 1);
    assert_eq!(page.results[0].package.pin.id, "backend.next_periodic_tick");
    request.completion = Some(Completion::Asynchronous);
    assert_eq!(catalog.search(&request).total_matches, 0);
    request.completion = None;
    request.query = "data.current_ranked_page".into();
    request.overflow = None;
    request.boundary = None;
    assert!(
        catalog.search(&request).results.is_empty(),
        "child proof leaked to parent"
    );
    request.proof_only = false;
    request.boundary = Some(Boundary::Exclusive);
    assert!(
        catalog.search(&request).results.is_empty(),
        "unknown cutoff treated as declared"
    );
}

#[test]
fn related_modules_cover_distinct_terms_and_respect_constraints() {
    use flatcode::application::catalog::Boundary;
    let catalog = Catalog::pilot().unwrap();
    let report = catalog.search(&SearchRequest::new("data.current_ranked_page"));
    let selected = &report.results[0];
    let mut request = SearchRequest::new(
        "current ranked page latest by key page range recurring deadline inclusive time window",
    );
    let related = |request: &SearchRequest| {
        catalog
            .related(selected, request)
            .into_iter()
            .map(|hit| hit.package.pin.id.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        related(&request),
        ["backend.time_window", "backend.next_periodic_tick"]
    );
    request.boundary = Some(Boundary::Exclusive);
    assert_eq!(related(&request), ["backend.next_periodic_tick"]);
    request.folder = Some("data".into());
    assert_eq!(related(&request), Vec::<&str>::new());
    assert_eq!(
        related(&SearchRequest::new("page range latest by key")),
        Vec::<&str>::new()
    );
}

#[test]
fn slot_search_keeps_compatible_candidates_outside_a_same_named_folder() {
    use flatcode::application::catalog::Compatibility;

    let catalog = Catalog::pilot().unwrap();
    for (term, slot, expected, folder) in [
        (
            "service",
            "job_desktop.service",
            "job.service",
            "runtime/service",
        ),
        (
            "chrome",
            "job_desktop.chrome",
            "ui.egui.chrome",
            "ui/egui/chrome",
        ),
    ] {
        let mut request = SearchRequest::for_slot(term, slot).unwrap();
        request.limit = 1;
        let report = catalog.search(&request);
        let best = report.results.first().expect("compatible candidate");
        assert_eq!(best.package.pin.id, expected);
        assert_eq!(best.compatibility, Compatibility::Compatible);

        request.folder = Some(folder.into());
        let filtered = catalog.search(&request);
        let first = filtered.results.first().expect("folder candidate");
        assert_ne!(first.package.pin.id, expected);
        assert_eq!(first.compatibility, Compatibility::Rejected);
    }
}

#[test]
fn covered_operations_keep_at_least_one_acceptable_design_on_the_shortlist() {
    let catalog = Catalog::pilot().expect("valid development catalog");
    for line in include_str!("fixtures/coverage.tsv").lines() {
        let (designs, query) = line.split_once('\t').expect("accepted IDs and query");
        if designs == "-" {
            continue;
        }
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        request.limit = 3;
        let report = catalog.search(&request);
        assert!(
            report
                .results
                .iter()
                .any(|hit| designs.split(',').any(|id| id == hit.package.pin.id)),
            "expected one of {designs} for {query}"
        );
    }
}

#[test]
fn planning_shortlists_include_the_workflow_alongside_explicit_graph_operations() {
    let catalog = Catalog::pilot().unwrap();
    for (query, operation) in [
        (
            "iterative graph algorithms for deterministic DAG validation, recheck scheduling, and critical-path slack",
            "data.task_schedule",
        ),
        (
            "directed graph cycle detection topological scheduling",
            "data.cycle_members",
        ),
        (
            "directed graph strongly connected components topological dependency scheduling",
            "data.strong_components",
        ),
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        request.limit = 3;
        let report = catalog.search(&request);
        let shortlist: Vec<_> = report
            .results
            .iter()
            .map(|hit| hit.package.pin.id.as_str())
            .collect();
        assert!(
            shortlist.contains(&"data.change_schedule"),
            "{query}: {shortlist:?}"
        );
        assert!(shortlist.contains(&operation), "{query}: {shortlist:?}");
    }
}

#[test]
fn the_record_entry_point_keeps_map_inputs_and_timing_outputs_discoverable() {
    let catalog = Catalog::pilot().unwrap();
    for name in ["BTreeMap", "BTreeSet", "Vec", "u64", "Schedule", "TaskTime"] {
        let mut request = SearchRequest::new("data.change_schedule");
        request.modules_only = true;
        request.interface_name = Some(name.into());
        assert_eq!(catalog.search(&request).total_matches, 1, "{name}");
    }
}

#[test]
fn description_search_keeps_the_front_of_the_list_and_finds_more_useful_alternatives() {
    let catalog = Catalog::pilot().unwrap();
    let mut baseline = 0;
    let mut enriched = 0;
    for line in include_str!("fixtures/description_lookup.tsv").lines() {
        let (expected, query) = line.split_once('\t').unwrap();
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        request.limit = 6;
        let original = catalog.search(&request);
        let expanded = catalog.shortlist(&request);
        assert!(
            original
                .results
                .iter()
                .take(3)
                .eq(expanded.results.iter().take(3)),
            "{query}"
        );
        baseline += usize::from(
            original
                .results
                .iter()
                .any(|hit| hit.package.pin.id == expected),
        );
        enriched += usize::from(
            expanded
                .results
                .iter()
                .any(|hit| hit.package.pin.id == expected),
        );
    }
    assert!(
        enriched > baseline,
        "expected more than {baseline} intended modules, found {enriched}"
    );
}

#[test]
fn alternative_matches_respect_filters_and_pagination() {
    use flatcode::application::catalog::{Compatibility, Completion};
    use std::collections::BTreeSet;
    let catalog = Catalog::pilot().unwrap();
    let mut request = SearchRequest::new("Limit concurrent work and return items on deadline");
    request.modules_only = true;
    request.folder = Some("runtime".into());
    request.completion = Some(Completion::Asynchronous);
    request.limit = 8;
    let page = catalog.shortlist(&request);
    assert_eq!(page.results.len(), 8);
    let pins = page
        .results
        .iter()
        .map(|hit| &hit.package.pin)
        .collect::<BTreeSet<_>>();
    assert_eq!(pins.len(), page.results.len());
    assert!(
        page.results
            .iter()
            .all(|hit| hit.compatibility == Compatibility::Compatible
                && hit.package.pin.id.starts_with("runtime."))
    );
    request.offset = 3;
    request.limit = 5;
    let next = catalog.shortlist(&request);
    assert_eq!(next.total_matches, page.total_matches);
    assert_eq!(next.results, page.results[3..]);
}
