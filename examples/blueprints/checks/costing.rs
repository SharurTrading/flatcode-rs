use super::{Job, Quote, board};
use std::num::NonZeroUsize;

fn order(id: u64, copies: u64) -> Job {
    Job {
        id,
        revision: 1,
        title: "Annual report".into(),
        client: "Museum".into(),
        parts: Vec::new(),
        approved: true,
        copies,
    }
}

fn quote(job: u64, cents_per_pack: u64) -> Quote {
    Quote {
        job,
        revision: 1,
        cents_per_pack,
        accepted: true,
        agent: "Ada".into(),
    }
}

fn unpriced(waves: Vec<Vec<u64>>) -> Vec<u64> {
    let mut jobs = Vec::new();
    let mut previous = Vec::new();
    for wave in &waves {
        jobs.extend(wave.iter().map(|&id| Job {
            parts: previous.clone(),
            ..order(id, 1)
        }));
        previous.clone_from(wave);
    }
    let report = board(jobs, vec![], "", 0, NonZeroUsize::MIN).unwrap();
    assert_eq!(report.runs, waves);
    report.unpriced
}

fn quotes() {
    let jobs = vec![order(1, 1), order(2, 1), order(3, 1)];
    let offers = vec![
        quote(1, 0),
        quote(2, 1),
        quote(2, 2),
        quote(3, 3),
        Quote {
            revision: 2,
            accepted: false,
            ..quote(3, 4)
        },
        quote(99, 2),
        quote(99, 3),
    ];
    let report = board(jobs, offers, "", 0, NonZeroUsize::MIN).unwrap();
    assert_eq!(report.unpriced, [2, 3]);
    assert_eq!(report.disputed, [2, 99]);
    assert_eq!(report.cost_cents, 0);
}

fn packs() {
    for copies in [1, 50, 51, 100, 101, 150, 151] {
        for rate in 0..=20 {
            let report = board(
                vec![order(1, copies)],
                vec![quote(1, rate)],
                "",
                0,
                NonZeroUsize::MIN,
            )
            .unwrap();
            let expected: u64 = (0..copies.div_ceil(50))
                .map(|pack| {
                    if pack < 2 {
                        rate
                    } else {
                        (rate * 3).div_ceil(4)
                    }
                })
                .sum();
            assert_eq!(report.cost_cents, expected);
        }
    }
}

fn saturation() {
    let report = board(
        vec![order(1, 51), order(2, 1)],
        vec![quote(1, u64::MAX / 2), quote(2, 9)],
        "",
        0,
        NonZeroUsize::MIN,
    )
    .unwrap();
    assert_eq!(report.cost_cents, u64::MAX);
}
