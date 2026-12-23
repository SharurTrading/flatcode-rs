import json
import unittest
from pathlib import Path
from unittest.mock import patch

from tools.module_choice import Candidate, Choice, advise, assignment_shortlists, design_context


def page(*pins, selected=None):
    return dict(
        selected=selected,
        conflicts=[],
        offset=0,
        results=[
            dict(
                pin=pin,
                purpose=pin,
                compatibility="Compatible",
                use="module",
                open_slots=[],
            )
            for pin in pins
        ],
    )


class ModuleChoice(unittest.TestCase):
    def test_resolved_empty_and_singleton_lists_skip_inference(self):
        def unexpected(*_):
            self.fail("unexpected inference")

        report = page("a", "b", selected="a")
        self.assertEqual(advise("a", report, unexpected), {"selected": "a"})
        for pins in [(), ("a",)]:
            self.assertEqual(
                list(advise("lookup", page(*pins), unexpected)["choices"]),
                list(pins),
            )

    def test_advice_cannot_reorder_results_or_claim_a_selection(self):
        report = page("a", "b", "c", "d")
        report["results"][2]["open_slots"] = ["binding"]
        report["results"][3]["compatibility"] = "Rejected"

        def prefer_second(request, options):
            self.assertEqual(request, "lookup")
            self.assertEqual(
                options, {Choice.A: Candidate("a", "a"), Choice.B: Candidate("b", "b")}
            )
            return Choice.B

        result = advise("lookup", report, prefer_second)
        self.assertEqual(result, {"choices": {"a": "a", "b": "b"}, "suggested": "b"})
        self.assertEqual(list(result["choices"]), ["a", "b"])

    def test_invalid_advice_and_deferral_leave_the_shortlist_intact(self):
        for reply in [
            Choice.CLARIFY,
            Choice.NONE,
            Choice.C,
            "A",
            {"argv": ["write"]},
            None,
        ]:
            result = advise(
                "lookup", page("a", "b"), lambda _, options, reply=reply: reply
            )
            self.assertEqual(result, {"choices": {"a": "a", "b": "b"}})

    def test_no_choice_from_incomplete_or_conflicting_results(self):
        for report in [
            page("a", selected="b"),
            dict(page("a"), offset=1),
            dict(page("a"), conflicts=["x"]),
        ]:
            with self.assertRaises(ValueError):
                advise("a", report)

class AssignmentOffers(unittest.TestCase):
    @patch("tools.module_choice.assignment_shortlists")
    @patch("tools.module_choice.subprocess.check_output", return_value=b'{"patterns":{"lookup":"first row"}}')
    def test_design_starts_with_direct_services_and_keeps_only_nonempty_offers(self, run, shortlist):
        shortlist.return_value = {
            "unmatched": [],
            "pricing": [{"pin": "data.add_band_charge@0.1.0", "evidence": "Catalog snapshot stale"}],
        }
        context = design_context(Path("flatcode-dev"), {"pricing": "tiered price"})
        run.assert_called_once_with([Path("flatcode"), "apply", "--capabilities"])
        self.assertIn('"lookup": "first row"', context)
        self.assertIn("\ncomponents = []\n", context)
        self.assertIn("[services.current_readings]", context)
        self.assertNotIn("[workflows.", context)
        self.assertNotIn("unmatched", context)
        self.assertIn("data.add_band_charge@0.1.0", context)
        self.assertIn("Catalog snapshot stale", context)

    @patch("tools.module_choice.assignment_shortlists", return_value={})
    @patch("tools.module_choice.subprocess.check_output", return_value=b'{"patterns":{}}')
    def test_a_design_without_matches_needs_no_components(self, _run, _shortlist):
        context = design_context(Path("flatcode-dev"), {})
        self.assertNotIn("Optional offers by assignment", context)
        self.assertIn("ordinary Rust", context)


    @staticmethod
    def report(*pins):
        report = page(*pins, selected=pins[0] if len(pins) == 1 else None)
        for row in report["results"]:
            row.update(interfaces=["signature"], assumptions=["precondition"])
        return json.dumps(report).encode()

    @patch("tools.module_choice.subprocess.check_output")
    def test_descriptive_titles_can_disambiguate_short_module_names(self, run):
        report = page("backend.backoff@0.1.0", "backend.retry_plan@0.1.0")
        report["results"][0].update(name="Capped exponential backoff", interfaces=[], assumptions=[],
                                    evidence="Catalog snapshot stale")
        run.return_value = json.dumps(report).encode()
        offers = assignment_shortlists(Path(__file__), {
            "retry": "Retry transient failures with exponential backoff"
        })
        self.assertEqual(offers["retry"][0]["evidence"], "Catalog snapshot stale")
        self.assertEqual([row["pin"] for row in offers["retry"]], ["backend.backoff@0.1.0"])

    @patch("tools.module_choice.subprocess.check_output")
    def test_shared_operation_is_looked_up_once_per_batch(self, run):
        run.side_effect = [
            self.report("data.saturating_totals@0.1.0"), self.report("data.best_fit_pool@0.1.0"),
        ]
        result = assignment_shortlists(Path(__file__), {
            "stock": "Subtract summed amounts per bin. Floor zero.",
            "billing": "Cap the total by account",
            "dispatch": "Use the smallest available room",
        })
        self.assertEqual([c.args[0][-1] for c in run.call_args_list], [
            "saturating totals", "best fit resource pool",
        ])
        self.assertEqual(result["stock"], result["billing"])
        self.assertEqual(result["dispatch"][0]["assumptions"], ["precondition"])
        self.assertEqual(result["dispatch"][0]["interfaces"], ["signature"])

    @patch("tools.module_choice.subprocess.check_output")
    def test_generated_helpers_and_low_confidence_matches_stay_out(self, run):
        run.side_effect = [
            "add src/patterns/group_by_key.rs\n",
            self.report("data.group_by_key@0.1.0"),
            self.report("data.bin_packing@0.1.0", "backend.retry@0.1.0"),
        ]
        offers = assignment_shortlists(Path(__file__), {
            "already": "data.group_by_key@0.1.0",
            "other": "sum negative amounts per person with a floor",
        }, plan=Path(__file__))
        self.assertEqual(offers, {"already": [], "other": []})
        self.assertIn("--preview", run.call_args_list[0].args[0])
        self.assertIn("negative", run.call_args.args[0][-1])

    @patch("tools.module_choice.subprocess.check_output")
    def test_compound_assignment_preserves_both_operations(self, run):
        run.side_effect = [self.report("data.best_fit_pool@0.1.0"), self.report("data.saturating_totals@0.1.0")]
        offers = assignment_shortlists(Path(__file__), {
            "allocate": "Take the tightest eligible slot and sum capped usage per tenant"
        })
        self.assertEqual([r["pin"] for r in offers["allocate"]], [
            "data.best_fit_pool@0.1.0", "data.saturating_totals@0.1.0",
        ])
