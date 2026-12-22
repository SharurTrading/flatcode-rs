import unittest

from tools.module_choice import Candidate, Choice, advise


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
