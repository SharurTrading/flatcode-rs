"""The caller owns workflow wiring and the worker receives only the business step."""

from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch

if __package__:
    from . import workflow_handoff as wiring
else:
    import workflow_handoff as wiring


FLOW = """generated src/workflows/bidding.rs
src/workflows/bidding.rs:6 fn bidding(source: &impl crate::ports::Offers) -> Bidding<'_>
Applied workflow.bidding | use growers::domain::Bid;
records: Vec<Bid>
let source = growers::adapters::MemoryOffers { records };
let result = growers::workflows::bidding(&source); // Bidding
  result.current BTreeMap<u64, &Bid>, highest revision, first tie | key id
Possible references by name: 10"""
RECORD = "struct Bid\nBid { id: u64, revision: u64, price: u64 }"
ANSWER = "=== body ===\n{ result.current.len() }\n=== tests ===\n#[test] fn empty() { assert_eq!(count(vec![]), 0); }"


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(TemporaryDirectory()))
        self.lookup = self.enterContext(patch.object(wiring, "_inspect", side_effect=[FLOW, RECORD]))

    def build(self, **options):
        return wiring.workflow_handoff(
            self.root, self.root, "bidding", entry="count", handler="eligible", output="usize", **options
        )

    def test_only_the_public_entry_has_access_to_the_incoming_bids(self):
        step = self.build(parameters={"reserve": "u64"})
        self.assertIn("MemoryOffers { records }", step.starter)
        self.assertIn("crate::workflows::bidding(&source)", step.starter)
        self.assertIn("eligible(result, reserve)", step.starter)
        self.assertEqual(
            step.signature, "fn eligible(result: crate::workflows::Bidding<'_>, reserve: u64) -> usize"
        )
        brief = step.prompt("Count eligible bids")
        for text in ["result.current", "first tie", "price: u64", step.signature, step.public]:
            self.assertIn(text, brief)
        for text in ["MemoryOffers", "Possible references", "todo!", "growers::"]:
            self.assertNotIn(text, brief)
        self.assertIn("consumes its input vector", brief)

    def test_owned_results_need_no_lifetime(self):
        self.lookup.side_effect = [FLOW.replace("Bidding<'_>", "Bidding"), RECORD]
        self.assertEqual(
            self.build().signature, "fn eligible(result: crate::workflows::Bidding) -> usize"
        )

    def test_incomplete_index_cannot_silently_fall_back_to_raw_records(self):
        for info in [
            [FLOW.replace("fn bidding", "fn old"), RECORD],
            [FLOW, "struct Bid"],
            [FLOW.replace("result.current", "missing"), RECORD],
        ]:
            self.lookup.side_effect = info
            with self.assertRaises(ValueError):
                self.build()

    def test_extra_parameters_cannot_shadow_the_generated_result(self):
        with self.assertRaises(ValueError):
            self.build(parameters={"result": "u64"})
        self.lookup.assert_not_called()

    def test_reopen_inline_tests_only_after_the_reviewed_body_is_applied(self):
        step = self.build()
        file = self.root / "src/orders.rs"
        file.parent.mkdir()
        file.write_text(step.starter)
        with (
            patch.object(wiring, "inspect_function") as function,
            patch.object(wiring, "inspect_tests") as tests,
        ):
            function.return_value.apply_approved_body.side_effect = lambda body: file.write_text(body)

            def reopen(*_):
                self.assertEqual(file.read_text(), "{ result.current.len() }")
                return tests.return_value

            tests.side_effect = reopen
            step.apply_approved(self.root, self.root, "orders", ANSWER)
            function.assert_called_once_with(self.root, self.root, "orders::eligible")
            tests.return_value.apply_approved.assert_called_once_with(ANSWER.split("=== tests ===\n")[1])
            with self.assertRaisesRegex(ValueError, "unchanged"):
                step.apply_approved(self.root, self.root, "orders", ANSWER)
            function.return_value.apply_approved_body.assert_called_once()

    def test_consensus_distinguishes_overrides_from_disputes(self):
        self.lookup.side_effect = [
            FLOW.replace("highest revision, first tie", "winners and disputed IDs"),
            RECORD,
        ]
        prompt = self.build().prompt("Count eligible bids")
        self.assertIn("SAME highest revision", prompt)
        self.assertIn("Winners already exclude disputed IDs", prompt)

    def test_unstructured_reply_cannot_replace_the_public_entry(self):
        step = self.build()
        with patch.object(wiring, "inspect_function") as inspect:
            with self.assertRaises(ValueError):
                step.apply_approved(self.root, self.root, "orders", "pub fn count() {}")
            inspect.assert_not_called()

    def test_failed_body_does_not_open_the_test_editor(self):
        step = self.build()
        file = self.root / "src/orders.rs"
        file.parent.mkdir()
        file.write_text(step.starter)
        function = Mock()
        function.apply_approved_body.side_effect = ValueError("stale")
        with (
            patch.object(wiring, "inspect_function", return_value=function),
            patch.object(wiring, "inspect_tests") as tests,
        ):
            with self.assertRaisesRegex(ValueError, "stale"):
                step.apply_approved(self.root, self.root, "orders", ANSWER)
            tests.assert_not_called()
