use std::collections::BTreeSet;

use super::{
    Availability, Blocking, Catalog, CatalogError, Compatibility, Completion, Constraint, Finding,
    PackagePin, Requirement, SearchRequest, SlotKind, pilot,
};

fn pilot_catalog() -> Catalog {
    Catalog::pilot().expect("valid local fixture metadata")
}

#[test]
fn exact_pin_resolves_only_that_version_and_never_claims_publication() {
    let catalog = pilot_catalog();
    let report = catalog.search(&SearchRequest::new("numeric.floor_div@1.0.0"));
    assert_eq!(report.total_matches, 1);
    assert_eq!(
        report.results[0].variant.availability,
        Availability::LocalFixture
    );
    assert_eq!(report.results[0].variant.required_checks.len(), 3);
    assert!(report.to_string().contains("unpublished"));
    assert_eq!(
        catalog
            .search(&SearchRequest::new("numeric.floor_div@9.9.9"))
            .results,
        []
    );
    assert_eq!(
        catalog
            .search(&SearchRequest::new("job.nonexistent"))
            .results,
        []
    );
}

#[test]
fn completion_and_blocking_are_independent_hard_requirements() {
    let catalog = pilot_catalog();
    let request =
        SearchRequest::for_slot("job.command_sender", "job_runner.scheduler.command_sender")
            .expect("known scheduler target");
    let report = catalog.search(&request);
    assert_eq!(report.total_matches, 3);
    let by_name = |name| {
        report
            .results
            .iter()
            .find(|result| result.variant.name == name)
            .expect("sender variant")
    };
    assert_eq!(by_name("immediate").compatibility, Compatibility::Rejected);
    assert!(by_name("immediate").findings.iter().any(|finding| matches!(
        finding,
        Finding::Mismatch {
            actual: Constraint::Completion(Completion::Synchronous),
            ..
        }
    )));
    assert_eq!(by_name("blocking").compatibility, Compatibility::Rejected);
    assert!(by_name("blocking").findings.iter().any(|finding| matches!(
        finding,
        Finding::Mismatch {
            actual: Constraint::Blocking(Blocking::MayBlock),
            ..
        }
    )));
    assert_eq!(by_name("async").compatibility, Compatibility::Unsupported);
    assert!(
        by_name("async")
            .findings
            .iter()
            .all(|finding| !matches!(finding, Finding::Mismatch { .. }))
    );

    let request = SearchRequest::for_slot(
        "job.command_sender",
        "job_runner.scheduler.immediate_sender",
    )
    .expect("known local immediate target");
    let report = catalog.search(&request);
    assert_eq!(report.results[0].variant.name, "immediate");
    assert_eq!(report.results[0].compatibility, Compatibility::Compatible);
}

#[test]
fn one_available_match_does_not_choose_completion_for_the_architect() {
    let catalog = pilot_catalog();
    let request = SearchRequest::for_slot("job.command_sender", "job_runner.command_sender")
        .expect("known undecided target");
    let report = catalog.search(&request);
    assert_eq!(report.results[0].variant.name, "immediate");
    assert_eq!(
        report.results[0].compatibility,
        Compatibility::NeedsDecision
    );
    assert!(
        report.results[0]
            .findings
            .contains(&Finding::CompletionUndecided)
    );
    assert!(
        !report
            .results
            .iter()
            .any(|result| result.compatibility == Compatibility::Compatible)
    );
}

#[test]
fn contradictory_requirements_report_both_origins_and_block_all_selection() {
    let catalog = pilot_catalog();
    let mut request = SearchRequest::for_slot("sender", "job_runner.scheduler.command_sender")
        .expect("known target");
    request.add_requirement(Requirement::new(
        "project architecture decision",
        Constraint::Completion(Completion::Synchronous),
    ));
    let report = catalog.search(&request);
    assert_eq!(report.results, []);
    assert!(
        matches!(report.conflicts.as_slice(), [Finding::Conflict(left, right)] if left.source == "job_runner.scheduler.command_sender" && right.source == "project architecture decision")
    );
}

#[test]
fn desktop_expands_shared_runner_parts_and_preserves_business_slot() {
    let catalog = pilot_catalog();
    let report = catalog.search(&SearchRequest::new("job.egui"));
    let desktop = &report.results[0];
    let required: BTreeSet<_> = desktop
        .required_children
        .iter()
        .map(|preview| preview.child.pin.id.as_str())
        .collect();
    assert_eq!(
        required,
        BTreeSet::from([
            "job.service",
            "job.runner",
            "job.store",
            "job.lifecycle",
            "job.scheduler",
            "job.command_sender",
            "job.command_queue",
            "job.worker",
            "job.worker_supervisor",
            "ui.egui.actions",
            "ui.egui.chrome"
        ])
    );
    assert_eq!(required.len(), desktop.required_children.len());
    let worker = desktop
        .required_children
        .iter()
        .find(|preview| preview.child.pin.id == "job.worker")
        .expect("shared worker");
    assert_eq!(worker.shared_roles, ["job_runner.supervisor.worker"]);
    assert_eq!(desktop.optional_parts[0].child.pin.id, "numeric.floor_div");
    assert!(
        desktop
            .open_slots
            .iter()
            .any(|slot| slot.kind == SlotKind::Implementation
                && slot.address == "job_runner.scheduler.is_due")
    );
    assert_eq!(desktop.compatibility, Compatibility::Compatible);
}

#[test]
fn changed_child_and_ancestors_reindex_and_clean_rebuild_matches_incremental() {
    let mut catalog = pilot_catalog();
    let mut packages = pilot::packages();
    let queue = packages
        .iter_mut()
        .find(|package| package.pin.id == "job.command_queue")
        .expect("queue metadata");
    queue.aliases.push("serialized mailbox".into());
    queue.aliases.push("queuealiasprobe".into());
    let report = catalog.refresh(&packages).expect("valid changed metadata");
    assert_eq!(
        report
            .reindexed
            .iter()
            .map(|pin| pin.id.as_str())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["job.command_queue", "job.runner", "job.service", "job.egui"])
    );
    assert!(report.removed.is_empty());
    let probe = SearchRequest::new("queuealiasprobe");
    assert_eq!(catalog.search(&probe).total_matches, 4);
    let rebuilt = Catalog::new(&packages).expect("clean rebuild");
    for query in [
        "serialized mailbox",
        "job.egui",
        "schedule jobs",
        "job.command_sender",
        "full pages",
        "missing capability",
    ] {
        assert_eq!(
            catalog.search(&SearchRequest::new(query)),
            rebuilt.search(&SearchRequest::new(query))
        );
    }
    packages.retain(|package| package.pin.id != "job.command_queue");
    let report = catalog
        .refresh(&packages)
        .expect("missing child reported during search");
    assert_eq!(
        report.removed,
        BTreeSet::from([PackagePin::new("job.command_queue", "0.1.0")])
    );
    let rebuilt = Catalog::new(&packages).expect("clean rebuild after removal");
    assert_eq!(
        catalog.search(&SearchRequest::new("job.egui")),
        rebuilt.search(&SearchRequest::new("job.egui"))
    );
    assert_eq!(
        catalog.search(&SearchRequest::new("job.egui")).results[0].compatibility,
        Compatibility::Unsupported
    );
    // Other packages also advertise mailboxes. Only the injected term must vanish.
    assert_eq!(catalog.search(&probe).results, []);
    let shared = SearchRequest::new("serialized mailbox");
    assert_eq!(catalog.search(&shared), rebuilt.search(&shared));
    assert!(
        catalog
            .search(&shared)
            .results
            .iter()
            .all(|r| !r.package.pin.id.starts_with("job."))
    );
}

#[test]
fn duplicate_snapshot_is_rejected_without_changing_the_index() {
    let mut catalog = pilot_catalog();
    let mut packages = pilot::packages();
    packages.push(packages[0].clone());
    assert!(matches!(
        catalog.refresh(&packages),
        Err(CatalogError::DuplicatePin(_))
    ));
    assert_eq!(
        catalog
            .search(&SearchRequest::new("numeric.floor_div"))
            .total_matches,
        1
    );
}

#[test]
fn lexical_retrieval_evaluation_covers_id_plain_language_service_and_absence() {
    let catalog = pilot_catalog();
    let cases = [
        ("numeric.floor_div", "numeric.floor_div"),
        (
            "count complete groups with a positive divisor",
            "numeric.floor_div",
        ),
        (
            "queue of accepted jobs in order when full",
            "job.command_queue",
        ),
        ("headless service submit and monitor jobs", "job.service"),
        ("desktop progress egui service", "job.egui"),
        ("editor header chrome", "ui.egui.chrome"),
        ("egui button keyboard focus", "ui.egui.actions"),
    ];
    for (query, expected) in cases {
        let report = catalog.search(&SearchRequest::new(query));
        assert!(
            report
                .results
                .iter()
                .take(3)
                .any(|result| result.package.pin.id == expected),
            "{query}: {report}"
        );
    }
    assert_eq!(
        catalog
            .search(&SearchRequest::new("geospatial geodesic triangulation"))
            .results,
        []
    );
    assert_eq!(
        catalog.search(&SearchRequest::new("job.egui")).results[0]
            .required_children
            .len(),
        11
    );
}

#[test]
fn alternate_variants_cannot_inherit_the_embedded_functions_proof() {
    let item = super::Item::lookup("data.page_range").unwrap();
    let mut package = item.package();
    let mut alternate = package.variants[0].clone();
    alternate.name = "unavailable".into();
    alternate.availability = Availability::Unsupported;
    package.variants.push(alternate);
    let mut catalog = Catalog::new(std::slice::from_ref(&package)).unwrap();
    let mut request = SearchRequest::new(item.pin);
    let all = catalog.search(&request);
    assert_eq!(all.total_matches, 2);
    for result in all.results {
        assert_eq!(
            result.proof_available().is_some(),
            result.variant.name == "default"
        );
    }
    request.proof_only = true;
    let offered = catalog.search(&request);
    assert_eq!(offered.total_matches, 1);
    assert_eq!(offered.results[0].variant.name, "default");
    package.variants[0].required_checks.clear();
    catalog.refresh(&[package]).unwrap();
    assert_eq!(catalog.search(&request).total_matches, 0);
    request.proof_only = false;
    assert!(
        catalog
            .search(&request)
            .results
            .iter()
            .all(|result| result.proof_available().is_none())
    );
}

#[test]
fn interface_names_match_whole_identifiers_on_the_requested_variant() {
    use super::Attribute;
    let mut package = super::Item::lookup("data.page_range").unwrap().package();
    let mut alternate = package.variants[0].clone();
    alternate.name = "other".into();
    alternate.facts.retain(|fact| {
        !matches!(
            fact,
            Constraint::Attribute {
                attribute: Attribute::Interface,
                ..
            }
        )
    });
    alternate.facts.push(Constraint::attribute(
        Attribute::Interface,
        "read(values: RangeSet)",
    ));
    package.variants.push(alternate);
    let mut catalog = Catalog::new(std::slice::from_ref(&package)).unwrap();
    let mut request = SearchRequest::new("");
    request.interface_name = Some("RangeSet".into());
    let report = catalog.search(&request);
    assert_eq!(report.total_matches, 1);
    assert_eq!(report.results[0].variant.name, "other");
    assert_eq!(report, catalog.search(&SearchRequest::new("RangeSet")));
    let function = catalog.search(&SearchRequest::new("read()"));
    assert_eq!(function.total_matches, 1);
    assert_eq!(function.results[0].variant.name, "other");
    request.interface_name = Some("RangeSe".into());
    assert_eq!(catalog.search(&request).total_matches, 0);
    package.variants.pop();
    catalog.refresh(&[package]).unwrap();
    request.interface_name = Some("RangeSet".into());
    assert_eq!(catalog.search(&request).total_matches, 0);
}

#[test]
fn compositions_require_the_exact_variant_and_complete_required_graph() {
    let make = |id| super::Item::lookup(id).unwrap().package();
    let page = make("data.page_range");
    let mut ranked = make("data.ranked_page");
    let mut request = SearchRequest::new("");
    request
        .includes
        .insert((page.pin.clone(), "default".into()));
    let mut catalog = Catalog::new(&[ranked.clone(), page.clone()]).unwrap();
    assert_eq!(catalog.search(&request).total_matches, 1);

    for other in [
        (PackagePin::new("data.page_range", "0.0.9"), "default"),
        (page.pin.clone(), "other"),
    ] {
        let mut wrong = request.clone();
        wrong.includes = BTreeSet::from([(other.0, other.1.into())]);
        assert_eq!(catalog.search(&wrong).results, []);
    }
    catalog.refresh(std::slice::from_ref(&ranked)).unwrap();
    assert_eq!(catalog.search(&request).results, []);
    let mut incomplete = page.clone();
    incomplete.variants[0]
        .open_slots
        .push(ranked.variants[0].required_children[0].slot.clone());
    catalog.refresh(&[ranked.clone(), incomplete]).unwrap();
    assert_eq!(catalog.search(&request).results, []);

    let mut incompatible = page.clone();
    incompatible.variants[0].availability = Availability::Unsupported;
    catalog.refresh(&[ranked.clone(), incompatible]).unwrap();
    assert_eq!(catalog.search(&request).results, []);
    let root = &mut ranked.variants[0];
    root.optional_parts.append(&mut root.required_children);
    catalog.refresh(&[ranked, page]).unwrap();
    assert_eq!(catalog.search(&request).results, []);
}

#[test]
fn a_component_cannot_require_a_second_release_of_itself() {
    let mut root = super::Item::lookup("data.ranked_page").unwrap().package();
    let mut earlier = super::Item::lookup("data.page_range").unwrap().package();
    earlier.pin = PackagePin::new(&root.pin.id, "0.0.9");
    root.variants[0].required_children[0].pin = earlier.pin.clone();
    let query = SearchRequest::new(&root.pin.to_string());
    let catalog = Catalog::new(&[root, earlier]).unwrap();
    let result = catalog.search(&query);
    assert_eq!(result.results[0].compatibility, Compatibility::Rejected);
    assert!(
        result.results[0].required_children[0]
            .findings
            .iter()
            .any(|reason| matches!(reason, Finding::CompositionConflict(_)))
    );
}

#[test]
fn roots_that_work_in_isolation_must_agree_on_their_shared_dependency() {
    let make = |name| super::Item::lookup(name).unwrap().package();
    let first = make("data.ranked_page");
    let mut second = first.clone();
    second.pin = PackagePin::new("another.view", "1");
    let page = make("data.page_range");
    let mut old_page = page.clone();
    old_page.pin.version = "0.0.9".into();
    second.variants[0].required_children[0].pin = old_page.pin.clone();
    let roots = [first.pin.clone(), second.pin.clone()];
    let catalog = Catalog::new(&[first, second, page, old_page]).unwrap();
    for pin in &roots {
        assert!(catalog.module_graph(std::iter::once(pin.clone())).is_some());
    }
    assert!(catalog.module_graph(roots.iter().cloned()).is_none());
    assert!(catalog.module_graph(roots.into_iter().rev()).is_none());
}

#[test]
fn only_required_operations_in_a_complete_architecture_boost_a_combined_request() {
    let mut page = super::Item::lookup("data.page_range").unwrap().package();
    page.aliases.push("clipped boundaries".into());
    let mut ranking = super::Item::lookup("data.ranked_page").unwrap().package();
    ranking.kind = super::PackageKind::Shape;
    ranking.aliases.push("leaderboard".into());

    let relevance = |package: &super::Package, child: &super::Package, query: &str| {
        let catalog = Catalog::new(&[package.clone(), child.clone()]).unwrap();
        catalog
            .search(&SearchRequest::new(query))
            .results
            .iter()
            .find(|hit| hit.package.pin == package.pin)
            .unwrap()
            .relevance
    };
    let combined = "leaderboard clipped boundaries";
    let required = relevance(&ranking, &page, combined);
    let single = relevance(&ranking, &page, "clipped boundaries");

    let mut unsupported = page.clone();
    unsupported.variants[0].availability = Availability::Unsupported;
    assert!(relevance(&ranking, &unsupported, combined) < required);

    let variant = &mut ranking.variants[0];
    variant
        .optional_parts
        .append(&mut variant.required_children);
    assert!(relevance(&ranking, &page, combined) < required);
    assert_eq!(relevance(&ranking, &page, "clipped boundaries"), single);
}

#[test]
fn an_ordinary_component_needs_its_own_outcome_to_benefit_from_a_helper() {
    let mut page = super::Item::lookup("data.page_range").unwrap().package();
    page.aliases.push("clipping".into());
    let mut ranking = super::Item::lookup("data.ranked_page").unwrap().package();
    ranking.kind = super::PackageKind::Component;
    ranking.aliases.push("player standings".into());
    ranking.purpose = "Return winners and medals".into();
    let score = |package: &super::Package, query: &str| {
        let catalog = Catalog::new(&[package.clone(), page.clone()]).unwrap();
        catalog
            .search(&SearchRequest::new(query))
            .results
            .iter()
            .find(|hit| hit.package.pin == package.pin)
            .unwrap()
            .relevance
    };
    let mut optional = ranking.clone();
    let variant = &mut optional.variants[0];
    variant
        .optional_parts
        .append(&mut variant.required_children);
    let complete = "player standings winners medals clipping";
    assert!(score(&ranking, complete) > score(&optional, complete));
    for partial in [
        "standings winners medals clipping",
        "player standings winners clipping",
    ] {
        assert_eq!(score(&ranking, partial), score(&optional, partial));
    }
}

#[test]
fn saved_briefs_select_the_expected_component_or_ask_for_clarification() {
    let catalog = pilot_catalog();
    let mut selected = 0;
    let mut wrong = Vec::new();
    for line in include_str!("../../../tests/fixtures/discovery.tsv").lines() {
        let (expected, query) = line.split_once('\t').expect("target and query");
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        request.limit = 3;
        if let Ok(item) = catalog.select_brief(&request) {
            if item.id() == expected {
                selected += 1;
            } else {
                wrong.push((expected, item.id(), query));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{selected} selected correctly, {wrong:#?}"
    );
    assert!(selected >= 61, "{selected} selected");
}

#[test]
fn engineering_names_resolve_to_the_declaring_component() {
    let catalog = pilot_catalog();
    for (query, expected) in [
        (
            "abstract factory design pattern",
            "backend.component_family",
        ),
        (
            "implement a factory method pattern",
            "backend.factory_registry",
        ),
        ("observer", "backend.event_observers"),
        ("chain-of-responsibility pattern", "backend.handler_chain"),
        ("typestate builder", "backend.request_service_builder"),
        ("union-find", "data.disjoint_sets"),
        ("DSU", "data.disjoint_sets"),
        ("A* search", "data.heuristic_route"),
        ("I need A* search", "data.heuristic_route"),
        ("A* pathfinding", "data.heuristic_route"),
        ("Kahn’s algorithm", "data.dependency_layers"),
        ("Kruskal's algorithm", "data.minimum_spanning_forest"),
        ("SCC", "data.strong_components"),
        (
            "iterative SCC for dependency graphs",
            "data.strong_components",
        ),
        ("LRU cache", "backend.lru_cache"),
        ("I need a bounded FIFO queue", "backend.bounded_queue"),
        ("RecordIndex", "search.record_index"),
        ("schedule_records()", "data.change_schedule"),
        ("window_actions()", "ui.egui.window_chrome"),
        ("decode_snapshot", "storage.snapshot_codec"),
        ("format_scaled_decimal()", "data.scaled_decimal"),
        ("give me a topological sort", "data.dependency_layers"),
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        assert_eq!(
            catalog.addition(&request).map(super::Item::id),
            Ok(expected),
            "{query}"
        );
    }
}

#[test]
fn engineering_names_do_not_override_ambiguity_or_requirements() {
    let catalog = pilot_catalog();
    for query in [
        "a search",
        "column chooser",
        "Dijkstra",
        "distributed observer pattern",
        "async SCC",
        "Kosaraju and topological sort",
        "data.strong_components@99",
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        assert!(catalog.addition(&request).is_err(), "{query}");
    }
    let mut request = SearchRequest::new("schedule_records()");
    request.completion = Some(Completion::Asynchronous);
    assert!(catalog.addition(&request).is_err());
}

#[test]
fn requested_outcomes_distinguish_a_workflow_from_its_helpers() {
    let catalog = pilot_catalog();
    for (query, expected) in [
        ("inverted index", "search.term_postings"),
        (
            "inverted index with ranked search and pagination",
            "search.record_index",
        ),
        (
            "faceted search and filter tagged records with counts",
            "search.faceted_record_index",
        ),
        ("exponential backoff", "backend.backoff"),
        ("exponential backoff timestamps", "backend.retry_times"),
        (
            "retry timestamps with exponential backoff and quiet periods",
            "backend.unblocked_retries",
        ),
        (
            "cancellable background worker with job progress",
            "backend.tracked_worker",
        ),
        ("strong_components()", "data.strong_components"),
        (
            "dependency graph missing references cycle groups blocked dependents",
            "data.dependency_issues",
        ),
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        assert_eq!(
            catalog.addition(&request).map(super::Item::id),
            Ok(expected),
            "{query}"
        );
    }
}

#[test]
fn ranked_ids_and_a_total_need_more_than_term_scores() {
    let catalog = pilot_catalog();
    for query in [
        "ticket word index postings with ranked matching ticket IDs and total count",
        "word index with ranked matching IDs and total count",
        "ranked search with IDs and total count",
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        let report = catalog.search(&request);
        assert_eq!(
            report.results[0].package.pin.id, "search.record_index",
            "{query}"
        );
        let advice = catalog.addition(&request).unwrap_err();
        assert!(
            advice
                .lines()
                .nth(1)
                .unwrap()
                .starts_with("search.record_index ·"),
            "{advice}"
        );
    }
}

#[test]
fn targeted_search_helpers_are_still_available_without_the_enclosing_index() {
    let catalog = pilot_catalog();
    for (query, expected) in [
        ("term_scores()", "search.term_scores"),
        ("word frequency ranking", "search.term_scores"),
        ("inverted index", "search.term_postings"),
        ("ranked local search page", "search.search_page"),
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        assert_eq!(
            catalog.addition(&request).map(super::Item::id),
            Ok(expected),
            "{query}"
        );
    }
}

#[test]
fn unrelated_compositions_do_not_compete_with_a_search_index() {
    let catalog = pilot_catalog();
    let mut request =
        SearchRequest::new("ranked record search with pagination for a customer directory");
    request.modules_only = true;
    let advice = catalog.addition(&request).unwrap_err();
    assert!(advice.contains("search.record_index"), "{advice}");
    assert!(!advice.contains("ui.egui"), "{advice}");
}

#[test]
fn a_filtered_out_workflow_cannot_return_as_a_suggestion() {
    let catalog = pilot_catalog();
    let mut request = SearchRequest::new("strongly connected components and missing dependencies");
    request.modules_only = true;
    let advice = catalog.addition(&request).unwrap_err();
    assert!(advice.contains("data.dependency_issues"), "{advice}");
    request.folder = Some("data/graphs/cycles".into());
    let filtered = catalog.addition(&request).unwrap_err();
    assert!(filtered.contains("data.strong_components"), "{filtered}");
    assert!(!filtered.contains("data.dependency_issues"), "{filtered}");
}

#[test]
fn a_mutable_faceted_search_index_owns_more_than_a_posting_list() {
    let catalog = pilot_catalog();
    for (query, expected) in [
        ("faceted search index", "search.faceted_record_index"),
        (
            "mutable text search with grouped filters counts and pagination",
            "search.faceted_record_index",
        ),
        ("filtered word search with counts", "search.faceted_search"),
        ("faceted document index", "search.facet_index"),
        ("inverted index", "search.term_postings"),
    ] {
        let mut request = SearchRequest::new(query);
        request.modules_only = true;
        assert_eq!(
            catalog.addition(&request).map(super::Item::id),
            Ok(expected),
            "{query}"
        );
    }

    let mut request = SearchRequest::new("inventory word search");
    request.modules_only = true;
    assert!(catalog.addition(&request).is_err());
}

#[test]
fn exact_queries_skip_keyword_indexing_and_catalog_updates_invalidate_postings() {
    let mut packages = pilot::packages();
    let mut catalog = Catalog::new(&packages).unwrap();
    for name in [
        "backend.bounded_queue@0.1.0",
        "backend.bounded_queue@9.9.9",
        "BoundedQueue",
        "bounded_queue",
    ] {
        let mut request = SearchRequest::new(name);
        request.modules_only = true;
        assert_eq!(catalog.shortlist(&request), catalog.search(&request));
    }
    assert!(catalog.keywords.get().is_none());
    let mut description = SearchRequest::new("Bounded queue that retains rejected work");
    description.modules_only = true;
    description.limit = 6;
    let _ = catalog.shortlist(&description);
    assert!(catalog.keywords.get().is_some());
    packages.retain(|p| p.pin.id != "backend.bounded_queue");
    catalog.refresh(&packages).unwrap();
    assert!(catalog.keywords.get().is_none());
    assert_eq!(
        catalog.shortlist(&description),
        Catalog::new(&packages).unwrap().shortlist(&description)
    );
}
