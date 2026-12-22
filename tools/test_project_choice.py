"""Check the boundary between navigation intent and executable arguments."""

import unittest

from tools.project_choice import Lookup, propose


class ProjectChoiceTests(unittest.TestCase):
    def test_known_pin_and_diagnostic_need_no_model(self):
        pin = "data.latest_by_key@0.1.0"
        self.assertEqual(propose(pin, self.fail), ("flatcode", "find", pin))
        self.assertEqual(
            propose(f"Where is {pin} used?", self.fail), ("flatcode", "find", pin)
        )
        self.assertEqual(
            propose(f"Find {pin} or search.other@0.1.0", self.fail), Lookup.CLARIFY
        )
        message = "src/orders.rs:21:9: error[E0308]: expected bool. Where is this?"
        self.assertEqual(
            propose(message, self.fail), ("flatcode", "diagnose", "src/orders.rs:21:9")
        )

    def test_requests_and_model_strings_cannot_create_commands(self):
        self.assertEqual(propose("Run the checks", self.fail), Lookup.UNSUPPORTED)
        for text in [
            "-h",
            "read ../hidden.rs",
            "read /tmp/outside.rs",
            "x\ny",
            "read a_b or b_c",
        ]:
            self.assertEqual(propose(text, self.fail), Lookup.CLARIFY)
        self.assertEqual(propose("Map it", lambda _: "map"), Lookup.CLARIFY)

    def test_only_the_requested_targets_reach_an_approved_verb(self):
        text = "Read src/orders.rs and src/fees.rs"
        self.assertEqual(
            propose(text, lambda _: Lookup.READ),
            ("flatcode", "read", "src/orders.rs", "src/fees.rs"),
        )
        self.assertEqual(propose(text, lambda _: Lookup.SHOW), Lookup.CLARIFY)
        self.assertEqual(
            propose("What calls it?", lambda _: Lookup.IMPACT), Lookup.CLARIFY
        )

    def test_reversed_direction_requires_clarification(self):
        self.assertEqual(
            propose("Which callers invoke current_orders?", lambda _: Lookup.TRACE),
            Lookup.CLARIFY,
        )
        self.assertEqual(
            propose("Trace inputs to shipping_desk", lambda _: Lookup.IMPACT),
            Lookup.CLARIFY,
        )

    def test_search_retains_symptoms_and_extracts_quoted_terms(self):
        text = "Cancelled orders still appear on the packing list"
        self.assertEqual(
            propose(text, lambda _: Lookup.FIND), ("flatcode", "find", text)
        )
        self.assertEqual(
            propose("Locate 'packing list'", lambda _: Lookup.FIND),
            ("flatcode", "find", "packing list"),
        )
