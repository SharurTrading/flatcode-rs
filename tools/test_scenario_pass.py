"""Only approved references determine expected values for scenario tests."""

import json
from pathlib import Path
import unittest
from unittest.mock import Mock, patch

if __package__:
    from . import scenario_pass as scenarios
else:
    import scenario_pass as scenarios


def handoff(output="Vec<(u64, u64)>"):
    return scenarios.WorkflowHandoff(
        "compute",
        "private starter",
        f"pub fn credits(records: Vec<Reading>, minimum: u64) -> {output}",
        "Reading { site: u64, units: u64 }",
        "private signature",
        "internal details",
        {"record": "Reading", "fields": {"site": "u64", "units": "u64"}},
        "credits",
        {"minimum": "u64"},
        output,
    )


class ScenarioTests(unittest.TestCase):
    def setUp(self):
        self.plan = scenarios.ScenarioPlan.from_step(handoff())

    def test_reference_owns_answers_at_the_credit_cutoff_and_across_tiers(self):
        def reference(rows, minimum):
            site = rows[0][0]
            units = sum(row[1] for row in rows)
            credit = min(10, units) * 4 + min(20, max(0, units - 10)) * 2
            if len(rows) > 1:
                credit += 9
            return [(site, credit)] if credit >= minimum else []

        source = self.plan.render('[["cutoff", [[20,11]],42],["bonus",[[9,5],[9,6]],50]]', reference)
        self.assertIn("super::credits(records, 42), vec![(20, 42)]", source)
        self.assertIn("super::credits(records, 50), vec![(9, 51)]", source)

    def test_equivalent_inputs_are_coalesced_but_order_and_repetition_matter(self):
        rows = [[1, 2], [3, 4]]
        cases = [
            ["first", rows, 1],
            ["duplicate", rows, 1],
            ["reverse", rows[::-1], 1],
            ["twice", rows * 2, 1],
            ["other_minimum", rows, 2],
        ]
        source = self.plan.render(json.dumps(cases), lambda rows, n: list(rows))
        self.assertEqual(source.count("#[test]"), 4)
        self.assertNotIn("duplicate", source)
        self.assertIn("vec![(3, 4), (1, 2)]", source)

    def test_rejects_model_answers_code_and_invalid_numbers(self):
        for case in [
            ["bad", [], 0, 42],
            ["bad() {}", [], 0],
            ["bad", [[1]], 0],
            *[["bad", [[1, n]], 0] for n in [-1, 2**64, True, 1.5, None, "1"]],
        ]:
            reference = Mock()
            with self.subTest(case=case), self.assertRaises(ValueError):
                self.plan.render(json.dumps([case]), reference)
            reference.assert_not_called()

    def test_duplicate_names_and_empty_batches_are_rejected(self):
        for answer in ['[["one",[],0],["one",[],1]]', "[]", "{}"]:
            with self.assertRaises(ValueError):
                self.plan.render(answer, lambda *_: [])

    def test_fallible_or_inconsistent_reference_never_produces_a_suite(self):
        for reference in [
            Mock(side_effect=[[(1, 1)], [(1, 2)]]),
            Mock(return_value=[(0, 2**64)]),
            Mock(return_value="unsafe"),
            Mock(side_effect=ValueError("reference failed")),
        ]:
            with self.assertRaises(ValueError):
                self.plan.render('[["case",[],1]]', reference)

    def test_scalar_and_vector_literals_are_typed(self):
        for kind, value, expected in [
            ("bool", False, "assert!(!super::credits"),
            ("u64", 2**64 - 1, "u64::MAX"),
            ("Vec<u64>", [1, 2], "vec![1, 2]"),
        ]:
            plan = scenarios.ScenarioPlan.from_step(handoff(kind))
            self.assertIn(expected, plan.render('[["empty",[],0]]', lambda *_: value))

    def test_unsupported_interfaces_require_a_different_test_pass(self):
        with self.assertRaises(ValueError):
            scenarios.ScenarioPlan.from_step(handoff("String"))

    def test_fresh_worker_receives_only_the_rules_and_input_shape(self):
        worker = Mock(return_value='[["example",[],0]]')
        approve = Mock(return_value=False)
        view = Mock(path="src/credits.rs")
        with (
            patch.object(scenarios, "inspect_tests", return_value=view),
            self.assertRaises(PermissionError),
        ):
            scenarios.run_scenario_pass(
                Path("flatcode"),
                Path("app"),
                view.path,
                "Count units",
                handoff(),
                reference=lambda *_: [],
                generate=worker,
                approve=approve,
            )
        prompt = worker.call_args.args[0]
        self.assertIn("[site, units]", prompt)
        self.assertIn("minimum", prompt)
        self.assertNotIn("private", prompt)
        self.assertNotIn("internal", prompt)
        self.assertIn("assert_eq!", approve.call_args.args[1])
        view.apply_approved.assert_not_called()


class GroupedRatesTests(unittest.TestCase):
    def setUp(self):
        self.step = handoff()
        self.rule = dict(
            entry="credits",
            selection="current",
            group="site",
            quantity="units",
            bands=[dict(through=10, rate=4), dict(through=30, rate=2)],
            bonus=dict(at=2, amount=9),
        )
        self.step.schema.update(
            fields=dict.fromkeys(["key", "version", "site", "units"], "u64"),
            outputs=[dict(name="current", key="key", revision="version")],
            grouped_rates={"rebates": self.rule},
        )
        self.calculate = scenarios.grouped_reference(self.step, "src/rebates.rs")

    def test_first_tie_wins_and_zero_replacement_removes_prior_usage(self):
        rows = [(1, 1, 2, 5), (1, 1, 9, 20), (2, 1, 2, 8), (2, 2, 2, 0)]
        self.assertEqual(self.calculate(rows, 0), [(2, 20)])

    def test_tiers_and_bonus_apply_once_per_group_before_inclusive_cutoff(self):
        rows = [(1, 0, 5, 6), (2, 0, 5, 5), (3, 0, 2, 11), (4, 0, 1, 11), (5, 0, 3, 100)]
        self.assertEqual(self.calculate(rows, 42), [(3, 80), (5, 51), (1, 42), (2, 42)])
        self.assertEqual(self.calculate(rows, 52), [(3, 80)])

    def test_rate_overflow_saturates_without_bonus(self):
        self.rule.update(bands=[dict(through=30, rate=2**63)], bonus=None)
        calculate = scenarios.grouped_reference(self.step, "src/rebates/tests.rs")
        self.assertEqual(calculate([(1, 1, 9, 3)], 0), [(9, 2**64 - 1)])

    def test_unrelated_export_or_entry_cannot_supply_expected_values(self):
        with self.assertRaises(ValueError):
            scenarios.grouped_reference(self.step, "src/other.rs")
        self.rule["entry"] = "other"
        with self.assertRaises(ValueError):
            scenarios.grouped_reference(self.step, "src/rebates.rs")
