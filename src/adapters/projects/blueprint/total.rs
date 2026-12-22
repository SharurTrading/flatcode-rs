//! A typed connection between two existing workflow results. Both snapshots stay borrowed.

use super::{fixtures, render::Project};
use crate::domain::{blueprint::Blueprint, scheduled_total::ScheduledTotal};
use std::fmt::Write as _;

pub(super) fn types(project: &mut Project) {
    project.add(
        "src/scheduled_total.rs",
        r"
use crate::patterns::partial_plan::PlanError;
use std::collections::BTreeSet;

/// Sum of accepted lines, and scheduled IDs without an accepted match.
#[derive(Debug, PartialEq, Eq)]
pub struct ScheduledTotal {
    pub total: u64,
    pub missing: BTreeSet<u64>,
}

/// An invalid schedule cannot be reported as an empty total.
#[derive(Debug, PartialEq, Eq)]
pub enum TotalError<'a> {
    Planning(&'a PlanError<u64>),
    MissingRecord(u64),
}
",
    );
}

pub(super) fn signature(total: &ScheduledTotal) -> String {
    format!(
        "pub fn {}({}: u64, {}: u64) -> u64",
        total.rule, total.quantity, total.rate
    )
}

pub(super) fn method(
    plan: &Blueprint,
    module: &str,
    total: &ScheduledTotal,
    selection: &str,
) -> String {
    let work = &total.schedule.workflow;
    let offers = &total.consensus.workflow;
    let schedule = &total.schedule.service;
    let consensus = &total.consensus.service;
    let ScheduledTotal {
        quantity,
        rate,
        accepted,
        ..
    } = total;
    let result = &plan.workflows[work].result;
    let review = &plan.workflows[offers].result;
    format!(
        r"
impl {result}<'_> {{
    /// Sum scheduled lines with agreed, accepted matches. Saturate at u64::MAX.
    /// Missing, disputed and declined matches appear once in ascending ID order.
    ///
    /// # Errors
    /// Returns a planner error or a scheduled ID absent from the selection.
    pub fn {module}(
        &self,
        offers: &crate::workflows::{review}<'_>,
        line_amount: impl Fn(u64, u64) -> u64,
    ) -> Result<crate::scheduled_total::ScheduledTotal, crate::scheduled_total::TotalError<'_>> {{
        use crate::scheduled_total::{{ScheduledTotal, TotalError}};
        let plan = self.{schedule}.as_ref().map_err(TotalError::Planning)?;
        let (agreed, disputed) = &offers.{consensus};
        let mut missing = std::collections::BTreeSet::new();
        let mut total = 0_u64;
        for id in plan.waves.iter().flatten() {{
            let record = self.{selection}.get(id).ok_or(TotalError::MissingRecord(*id))?;
            if let Some(offer) = agreed.get(id).filter(|offer| offer.{accepted} && !disputed.contains(id)) {{
                total = total.saturating_add(line_amount(record.{quantity}, offer.{rate}));
            }} else {{
                missing.insert(*id);
            }}
        }}
        Ok(ScheduledTotal {{ total, missing }})
    }}
}}
"
    )
}

pub(super) fn checks(
    tests: &mut String,
    plan: &Blueprint,
    module: &str,
    total: &ScheduledTotal,
    selection: &str,
) {
    let work = &total.schedule.workflow;
    let offers = &total.consensus.workflow;
    let schedule = &total.schedule.service;
    let consensus = &total.consensus.service;
    let selected = &plan.services[selection];
    let matched = &plan.services[consensus];
    let package = &plan.project;
    let source = &plan.workflows[work].source;
    let feed = &plan.workflows[offers].source;
    let item = fixtures::fixture(
        &plan.records[&selected.record],
        &[(&selected.key, "id"), (&total.quantity, "3")],
    )
    .replace(
        "FixtureRecord",
        &format!("{package}::domain::{}", selected.record),
    );
    let offer = fixtures::fixture(
        &plan.records[&matched.record],
        &[
            (&matched.key, "id"),
            (&total.rate, "rate"),
            (&total.accepted, "accepted"),
        ],
    )
    .replace(
        "FixtureRecord",
        &format!("{package}::domain::{}", matched.record),
    );
    let _ = writeln!(
        tests,
        r"
#[test]
fn {module}_only_totals_scheduled_and_accepted_matches() {{
    let source = {package}::adapters::Memory{source}::default();
    let mut work = {package}::workflows::{work}(&source);
    let items = [1,2,3,4,5].map(|id| {item});
    work.{selection}.extend(items.iter().map(|row| (row.{key},row)));
    work.{schedule}.as_mut().unwrap().waves = vec![vec![4,5],vec![1,2]];

    let offer = |id,rate,accepted| {offer};
    let feed = {package}::adapters::Memory{feed} {{
        records: vec![offer(1,7,true),offer(2,8,false),offer(3,9,true),offer(4,10,true),offer(4,11,true)]
    }};
    let review = {package}::workflows::{offers}(&feed);
    let report = work.{module}(&review, |quantity, rate| quantity + 2 * rate).unwrap();
    assert_eq!(report.total,17);
    assert_eq!(report.missing, std::collections::BTreeSet::from([2,4,5]));
    assert!(review.{consensus}.1.contains(&4));
}}

#[test]
fn {module}_rejects_a_broken_schedule_instead_of_returning_zero() {{
    use {package}::patterns::partial_plan::PlanError;
    use {package}::scheduled_total::TotalError;
    let source = {package}::adapters::Memory{source}::default();
    let feed = {package}::adapters::Memory{feed}::default();
    let review = {package}::workflows::{offers}(&feed);
    let mut work = {package}::workflows::{work}(&source);
    work.{schedule}.as_mut().unwrap().waves = vec![vec![9]];
    assert_eq!(work.{module}(&review, u64::saturating_mul), Err(TotalError::MissingRecord(9)));
    work.{schedule} = Err(PlanError::Blocked(std::collections::BTreeSet::from([9])));
    assert!(matches!(work.{module}(&review, u64::saturating_mul), Err(TotalError::Planning(PlanError::Blocked(ids))) if ids.contains(&9)));
}}",
        key = selected.key
    );
}
