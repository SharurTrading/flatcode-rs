"""The caller owns workflow wiring and the worker receives only the business step."""

import json
import hashlib
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

if __package__:
    from . import workflow_handoff as wiring
else:
    import workflow_handoff as wiring


FLOW = {
    "record": "Bid",
    "fields": {"id": "u64", "revision": "u64", "price": "u64"},
    "project": "growers",
    "source": "Offers",
    "result": "Bidding",
    "borrowed": True,
    "outputs": [
        {
            "name": "current",
            "description": "highest revision, first tie",
            "borrowed_map": True,
            "consensus": False,
        }
    ],
    "bindings": {"workflow.bidding": hashlib.sha256(b"bids").hexdigest()},
}
ANSWER = "{ result.current.len() }"


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(TemporaryDirectory()))
        self.lookup = self.enterContext(patch.object(wiring, "_inspect", return_value=json.dumps(FLOW)))

        self.plan = self.root / "plan.toml"
        self.plan.touch()
        (self.root / ".flatcode.json").write_text(
            json.dumps(
                {
                    "outline": {
                        "project": "growers",
                        "files": {"src/orders.rs": {"name": "workflow.bidding", "detail": "bids"}},
                    }
                }
            )
        )

    def build(self, **options):
        return wiring.workflow_handoff(
            self.root,
            self.root,
            "bidding",
            plan=self.plan,
            entry="count",
            handler="eligible",
            output="usize",
            **options,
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
        for text in ["result.current", "first tie", "price: u64", step.signature]:
            self.assertIn(text, brief)
        for text in ["MemoryOffers", "Possible references", "todo!", "growers::"]:
            self.assertNotIn(text, brief)
        self.assertIn("Bid is already imported", brief)
        self.assertIn("values().copied()", brief)
        self.assertNotIn(step.public, brief)
        interface = step.test_interface()
        self.assertIn("super::Bid", interface)
        self.assertIn("super::count", interface)
        self.assertNotIn("eligible", interface)
        self.assertNotIn("result.current", interface)

    def test_owned_results_need_no_lifetime(self):
        self.lookup.return_value = json.dumps(dict(FLOW, borrowed=False))
        self.assertEqual(
            self.build().signature, "fn eligible(result: crate::workflows::Bidding) -> usize"
        )

    def test_incomplete_index_cannot_silently_fall_back_to_raw_records(self):
        for info in [
            dict(FLOW, bindings={"workflow.bidding": "stale"}),
            dict(FLOW, project="other"),
            dict(FLOW, fields={}),
            dict(FLOW, outputs=[]),
        ]:
            self.lookup.return_value = json.dumps(info)
            with self.assertRaises(ValueError):
                self.build()

    def test_extra_parameters_cannot_shadow_the_generated_result(self):
        with self.assertRaises(ValueError):
            self.build(parameters={"result": "u64"})
        self.lookup.assert_not_called()

    def test_only_a_checked_body_can_replace_the_untouched_starter(self):
        step = self.build()
        file = self.root / "src/orders.rs"
        file.parent.mkdir()
        file.write_text(step.starter)
        with (
            patch.object(wiring, "inspect_function") as inspect,
            patch.object(wiring, "checked_proposal", return_value=ANSWER) as check,
        ):
            step.apply_approved(self.root, self.root, "orders", ANSWER)
            inspect.assert_called_once_with(self.root, self.root, "orders::eligible")
            check.assert_called_once_with(inspect.return_value, "src/orders.rs", ANSWER)
            inspect.return_value.apply_approved_body.assert_called_once_with(ANSWER)
            file.write_text("changed")
            with self.assertRaisesRegex(ValueError, "unchanged"):
                step.apply_approved(self.root, self.root, "orders", ANSWER)
            check.assert_called_once()

    def test_consensus_distinguishes_overrides_from_disputes(self):
        self.lookup.return_value = json.dumps(
            dict(FLOW, outputs=[dict(FLOW["outputs"][0], consensus=True)])
        )
        prompt = self.build().prompt("Count eligible bids")
        self.assertIn("SAME highest revision", prompt)
        self.assertIn("Winners already exclude disputed IDs", prompt)

    def test_unstructured_reply_cannot_replace_the_public_entry(self):
        step = self.build()
        with patch.object(wiring, "inspect_function") as inspect:
            with self.assertRaises(ValueError):
                step.apply_approved(self.root, self.root, "orders", "pub fn count() {}")
            inspect.assert_not_called()

    def test_coder_cannot_submit_a_test_batch_with_the_body(self):
        with self.assertRaisesRegex(ValueError, "braced handler"):
            self.build().apply_approved(
                self.root, self.root, "orders", ANSWER + "\n#[test] fn wrong() { check(); };"
            )
