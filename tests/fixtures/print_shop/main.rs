mod costing;

use pressroom::{
    adapters::{MemoryJobBook, MemoryQuoteBook},
    domain::{Job, Quote},
    workflows::{plan_production, review_quotes},
};
use std::num::NonZeroUsize;

#[derive(Debug)]
pub struct Board {
    pub total: usize,
    pub hits: Vec<u64>,
    pub pickup_total: usize,
    pub pickup_hits: Vec<u64>,
    pub runs: Vec<Vec<u64>>,
    pub disputed: Vec<u64>,
    pub unpriced: Vec<u64>,
    pub cost_cents: u64,
}

fn board(
    jobs: Vec<Job>,
    quotes: Vec<Quote>,
    query: &str,
    page: usize,
    size: NonZeroUsize,
) -> Board {
    let source = MemoryJobBook { records: jobs };
    let offers = MemoryQuoteBook { records: quotes };
    let result = plan_production(&source);
    let review = review_quotes(&offers);
    let amounts = result
        .costing(&review, costing::price_job)
        .expect("valid fixture schedule");
    let (total, hits) = result.find_jobs.page(query, page, size);
    let (pickup_total, pickup_hits) = result.find_pickups.page(query, page, size);
    Board {
        total,
        hits,
        pickup_total,
        pickup_hits,
        runs: result.press_runs.expect("checked fixture schedule").waves,
        disputed: review.current_quotes.1.into_iter().collect(),
        unpriced: amounts.missing.into_iter().collect(),
        cost_cents: amounts.total,
    }
}

fn main() {
    println!("{:?}", board(vec![], vec![], "", 0, NonZeroUsize::MIN));
}

#[test]
fn a_blocked_job_with_an_accepted_quote_is_not_billed() {
    let job = Job {
        id: 1,
        revision: 1,
        title: "Cover".into(),
        client: "Library".into(),
        approved: true,
        copies: 500,
        parts: vec![9],
    };
    let quote = Quote {
        job: 1,
        revision: 1,
        accepted: true,
        cents_per_pack: 50,
        agent: "Sam".into(),
    };
    let report = board(vec![job], vec![quote], "", 0, NonZeroUsize::MIN);
    assert_eq!(report.cost_cents, 0);
    assert!(report.unpriced.is_empty());
}
