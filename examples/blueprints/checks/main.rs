use super::{Job, board};
use std::num::NonZeroUsize;

fn job(id: u64, title: &str) -> Job {
    Job {
        id,
        revision: 1,
        title: title.into(),
        client: "museum".into(),
        parts: Vec::new(),
        approved: true,
        copies: 1,
    }
}

fn browse(query: String) -> Vec<u64> {
    let jobs = vec![job(9, "flyer"), job(1, "poster")];
    let page = board(jobs.clone(), vec![], "!!!", 0, NonZeroUsize::MAX).unwrap();
    assert_eq!(page.total, 0);
    board(jobs, vec![], &query, 0, NonZeroUsize::MAX)
        .unwrap()
        .hits
}

fn revisions() {
    let jobs = vec![
        job(1, "old"),
        Job {
            revision: 2,
            approved: false,
            ..job(1, "ΟΣ")
        },
        Job {
            revision: 2,
            ..job(1, "later")
        },
    ];
    let result = board(jobs, vec![], "ος", 0, NonZeroUsize::MAX).unwrap();
    assert_eq!(result.hits, [1]);
    assert!(result.runs.is_empty());
}

fn pickup() {
    let jobs = vec![
        job(1, "poster"),
        job(2, "museum"),
        Job {
            parts: vec![99],
            ..job(3, "museum")
        },
    ];
    let result = board(jobs, vec![], "museum", 1, NonZeroUsize::MIN).unwrap();
    assert_eq!(result.pickup_total, 2);
    assert_eq!(result.pickup_hits, [3]);
    assert_eq!(result.total, 3);
}
