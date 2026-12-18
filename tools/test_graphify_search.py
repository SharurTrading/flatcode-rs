"""Exercise the optional graph lookup without installing Graphify."""

import unittest

import graphify_search as search


class GraphLookup(unittest.TestCase):
    def setUp(self):
        self.pin = "ui.egui.toolbar@0.1.0"
        self.item = {
            "pin": self.pin, "source_file": "ui/egui/chrome/toolbar.rs", "use": "module",
            "compatibility": "Compatible", "open_slots": [],
        }
        self.node = {
            "_origin": "ast", "_rust_declaration_count": 1,
            "label": "Action", "source_file": "ui/egui/chrome/toolbar.rs",
            "source_location": "L2",
        }
        self.location = ("ui/egui/chrome/toolbar.rs", 2)

    def test_ordinary_phrase_does_not_need_a_graph(self):
        self.assertIsNone(search.lookup(None, None, "I need a fast search"))

    def test_only_an_unambiguous_declaration_yields_a_location(self):
        self.assertEqual(search.declaration({"nodes": [self.node]}, "Action"), self.location)
        for nodes in (
            [], [self.node, self.node], [dict(self.node, source_location="L0")],
            [dict(self.node, _origin="inferred")], [dict(self.node, _rust_declaration_count=2)],
            [dict(self.node, label="Other")],
        ):
            self.assertIsNone(search.declaration({"nodes": nodes}, "Action"))

    def test_preview_checks_the_pinned_source_and_named_line(self):
        def preview(pin):
            self.assertEqual(pin, self.pin)
            return "// Toolbar\npub enum Action { Save }"

        self.assertEqual(search.owner("Action", self.location, [self.item], preview), self.pin)
        for source in (
            "pub enum Action { Save }", "// Toolbar\nenum Action { Save }",
            "// Toolbar\npub enum Actions {}", "#[cfg(test)]\npub struct Action;",
        ):
            self.assertIsNone(search.owner("Action", self.location, [self.item], lambda _: source))

    def test_ambiguous_missing_and_incompatible_owners_are_skipped(self):
        for items in (
            [], [self.item, self.item], [dict(self.item, source_file="other/toolbar.rs")],
            [dict(self.item, use="unresolved")], [dict(self.item, open_slots=["handler"])],
            [dict(self.item, compatibility="NeedsDecision")],
        ):
            self.assertIsNone(search.owner("Action", self.location, items, self.fail))
