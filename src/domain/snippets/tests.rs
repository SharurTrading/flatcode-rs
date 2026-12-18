use super::{Check, Contract, ContractViolation, Guarantee};

fn lower_bound() -> Guarantee {
    Guarantee::new("lower-bound", "q × d ≤ n", &["d > 0"])
}

fn upper_bound() -> Guarantee {
    Guarantee::new("upper-bound", "n < (q + 1) × d", &["d > 0"])
}

fn both_bounds() -> Check {
    Check::new("quotient.proof", &["lower-bound", "upper-bound"])
}

#[test]
fn retains_many_to_many_check_mappings() {
    let guarantees = vec![lower_bound(), upper_bound()];
    let checks = vec![
        both_bounds(),
        Check::new("properties", &["lower-bound", "upper-bound"]),
    ];
    let contract = Contract::new(guarantees.clone(), checks.clone()).expect("valid contract");
    assert_eq!(contract.guarantees(), guarantees);
    assert_eq!(contract.checks(), checks);
    assert_eq!(guarantees[0].statement(), "q × d ≤ n");
    assert_eq!(guarantees[0].assumptions(), ["d > 0"]);
}

#[test]
fn supports_unconditional_guarantees() {
    assert!(
        Contract::new(
            vec![Guarantee::new(
                "identity",
                "identity preserves its input",
                &[]
            )],
            vec![Check::new("proof", &["identity"])]
        )
        .is_ok()
    );
}

#[test]
fn rejects_invalid_guarantee_declarations() {
    let cases = [
        (vec![], ContractViolation::MissingGuarantees),
        (
            vec![Guarantee::new("", "holds", &[])],
            ContractViolation::InvalidGuaranteeId(String::new()),
        ),
        (
            vec![Guarantee::new("not an id", "holds", &[])],
            ContractViolation::InvalidGuaranteeId("not an id".to_owned()),
        ),
        (
            vec![lower_bound(), lower_bound()],
            ContractViolation::DuplicateGuarantee("lower-bound".to_owned()),
        ),
        (
            vec![Guarantee::new("lower-bound", " \n ", &[])],
            ContractViolation::BlankStatement("lower-bound".to_owned()),
        ),
        (
            vec![Guarantee::new("lower-bound", "holds", &["\t"])],
            ContractViolation::BlankAssumption("lower-bound".to_owned()),
        ),
    ];
    for (guarantees, expected) in cases {
        let error = Contract::new(guarantees, vec![both_bounds()]).expect_err("invalid guarantee");
        assert_eq!(error.violation(), &expected);
    }
}

#[test]
fn rejects_invalid_check_mappings() {
    let cases = [
        (
            vec![Check::new(" ", &["lower-bound"])],
            ContractViolation::InvalidCheckId(" ".to_owned()),
        ),
        (
            vec![both_bounds(), both_bounds()],
            ContractViolation::DuplicateCheck("quotient.proof".to_owned()),
        ),
        (
            vec![both_bounds(), Check::new("unrelated", &[])],
            ContractViolation::UnmappedCheck("unrelated".to_owned()),
        ),
        (
            vec![Check::new("proof", &["missing"])],
            ContractViolation::UnknownGuarantee {
                check: "proof".to_owned(),
                guarantee: "missing".to_owned(),
            },
        ),
        (
            vec![Check::new("proof", &["lower-bound", "lower-bound"])],
            ContractViolation::DuplicateMapping {
                check: "proof".to_owned(),
                guarantee: "lower-bound".to_owned(),
            },
        ),
        (
            vec![Check::new("proof", &["lower-bound"])],
            ContractViolation::UncheckedGuarantee("upper-bound".to_owned()),
        ),
        (
            vec![],
            ContractViolation::UncheckedGuarantee("lower-bound".to_owned()),
        ),
    ];
    for (checks, expected) in cases {
        let error = Contract::new(vec![lower_bound(), upper_bound()], checks)
            .expect_err("invalid check mapping");
        assert_eq!(error.violation(), &expected);
    }
}

#[test]
fn recovers_rejected_declarations_for_correction() {
    let guarantees = vec![lower_bound(), upper_bound()];
    let error = Contract::new(guarantees.clone(), vec![]).expect_err("missing checks");
    let (returned_guarantees, checks) = error.into_declarations();
    assert_eq!(guarantees, returned_guarantees);
    assert_eq!(checks, []);
    assert!(Contract::new(returned_guarantees, vec![both_bounds()]).is_ok());
}
