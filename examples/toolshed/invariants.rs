//! Whatever is asked, the shed never creates or loses money.
use std::collections::BTreeMap;
use toolshed::desk::Session;

fn ask(desk: &mut Session, request: &str) -> String {
    desk.execute(request).unwrap()
}

fn pair(reply: &str) -> Option<(u64, u64)> {
    let (first, second) = reply.split_once(' ')?;
    Some((first.parse().ok()?, second.parse().ok()?))
}

#[test]
fn held_money_matches_the_tools_that_are_out() {
    // Small numbers make requests collide on the same members and tools.
    let request = (0..4_u8, 1..4_u64, 1..4_u64, 0..12_u64);
    bolero::check!()
        .with_iterations(2_000)
        .with_generator(
            bolero::produce::<Vec<_>>()
                .with()
                .len(0..40_usize)
                .values(request),
        )
        .for_each(|requests| {
            let mut desk = Session::default();
            let (mut paid_in, mut fees) = (0, 0);
            for &(command, member, tool, amount) in requests {
                let quote = ask(&mut desk, &format!("QUOTE {tool} {amount}"));
                let line = match command {
                    0 => format!("PAY_IN {member} {amount}"),
                    1 => format!("ADD {tool} {amount}"),
                    2 => format!("LEND {member} {tool}"),
                    _ => format!("TAKE_BACK {tool} {amount}"),
                };
                if ask(&mut desk, &line) == "OK" {
                    match command {
                        0 => paid_in += amount,
                        3 => fees += quote.parse::<u64>().unwrap(),
                        _ => {}
                    }
                }
                let mut out = BTreeMap::new();
                for tool in 1..4 {
                    if let Some((deposit, borrower)) =
                        pair(&ask(&mut desk, &format!("TOOL {tool}")))
                    {
                        *out.entry(borrower).or_insert(0) += deposit;
                    }
                }
                let mut kept = fees;
                for member in 1..4 {
                    let (balance, held) =
                        pair(&ask(&mut desk, &format!("ACCOUNT {member}"))).unwrap();
                    assert_eq!(held, out.get(&member).copied().unwrap_or(0), "after {line}");
                    kept += balance + held;
                }
                assert_eq!(kept, paid_in, "after {line}");
            }
        });
}
