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
