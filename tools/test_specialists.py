from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, nullcontext
from functools import partial
from threading import Event
import unittest
from unittest.mock import patch

from tools.architecture_choice import architecture_advice
from tools.specialists import SpecialistPool


class SpecialistTests(unittest.TestCase):
    def setUp(self):
        self.events = []

    @contextmanager
    def load(self, name):
        self.events.append(("load", name))
        try:
            yield lambda: name
        finally:
            self.events.append(("release", name))

    def pool(self, limit):
        return SpecialistPool(
            {k: partial(self.load, k) for k in "abc"}, max_loaded=limit
        )

    def test_reuse_updates_recency_and_releases_before_loading(self):
        with self.pool(2) as pool:
            for name in "abac":
                self.assertEqual(pool.predict(name), name)
            self.assertEqual(pool.resident, ("a", "c"))
            with self.assertRaises(KeyError):
                pool.predict("not registered")
        self.assertEqual(
            self.events,
            [
                ("load", "a"),
                ("load", "b"),
                ("release", "b"),
                ("load", "c"),
                ("release", "a"),
                ("release", "c"),
            ],
        )
        pool.close()
        with self.assertRaises(RuntimeError):
            pool.predict("a")

    def test_invalid_limits_do_not_load_anything(self):
        for limit in (False, 0, -1, 2.5):
            with self.assertRaises(ValueError):
                self.pool(limit)

    @patch.dict("os.environ", FLATCODE_MAX_SPECIALISTS="1")
    def test_environment_limit_and_explicit_override(self):
        for limit, expected in [(None, ("b",)), (2, ("a", "b"))]:
            with self.pool(limit) as pool:
                pool.predict("a")
                pool.predict("b")
                self.assertEqual(pool.resident, expected)

    def test_failed_eviction_never_loads_a_replacement(self):
        @contextmanager
        def broken():
            yield lambda: 1
            raise OSError("release failed")

        loaders = {"a": broken, "b": partial(self.load, "b")}
        with SpecialistPool(loaders, max_loaded=1) as pool:
            pool.predict("a")
            with self.assertRaises(OSError):
                pool.predict("b")
            with self.assertRaises(RuntimeError):
                pool.predict("b")
            self.assertEqual(self.events, [])

    def test_failed_load_leaves_a_free_slot(self):
        def fail():
            raise MemoryError

        with SpecialistPool(
            {"a": fail, "b": partial(self.load, "b")}, max_loaded=1
        ) as pool:
            with self.assertRaises(MemoryError):
                pool.predict("a")
            self.assertEqual(pool.resident, ())
            self.assertEqual(pool.predict("b"), "b")

    def test_uncertain_release_blocks_further_loads_but_still_drains(self):
        @contextmanager
        def broken():
            yield lambda: 1
            raise OSError("release failed")

        pool = SpecialistPool({"a": broken, "b": partial(self.load, "b")}, max_loaded=2)
        pool.predict("a")
        pool.predict("b")
        with self.assertRaises(ExceptionGroup):
            pool.close()
        with self.assertRaises(RuntimeError):
            pool.predict("a")
        self.assertEqual(self.events[-1], ("release", "b"))

    def test_other_request_cannot_evict_an_active_head(self):
        entered, finish, waiting = Event(), Event(), Event()

        def slow():
            entered.set()
            self.assertTrue(finish.wait(5))

        def request(pool):
            waiting.set()
            return pool.predict("b")

        loaders = {"a": lambda: nullcontext(slow), "b": partial(self.load, "b")}
        with (
            SpecialistPool(loaders, max_loaded=1) as pool,
            ThreadPoolExecutor(2) as workers,
        ):
            first = workers.submit(pool.predict, "a")
            self.assertTrue(entered.wait(5))
            second = workers.submit(request, pool)
            self.assertTrue(waiting.wait(5))
            self.assertFalse(self.events)
            finish.set()
            first.result()
            self.assertEqual(second.result(), "b")


class ArchitectureTests(unittest.TestCase):
    def advice(self, votes, family=None, review=None):
        encoded = object()

        def loader(answer):
            def predict(value):
                self.assertIs(value, encoded)
                return answer

            return lambda: nullcontext(predict)

        loaders = {"architecture": loader((*votes, 1.0))}
        if family:
            loaders[family] = loader(review)
        with SpecialistPool(loaders, max_loaded=1) as pool:
            return architecture_advice(pool, encoded)["proposal"]

    def test_low_confidence_skips_loading_the_specialist(self):
        loaders = {
            "architecture": lambda: nullcontext(lambda x: ("latest", "latest", 0.95))
        }
        with SpecialistPool(loaders) as pool:
            result = architecture_advice(pool, None)
            self.assertEqual(result["proposal"], "defer")
            self.assertEqual(result["reason"], "low_confidence")
            self.assertEqual(pool.resident, ("architecture",))

    def test_cutoff_is_inclusive_and_invalid_scores_are_rejected(self):
        def load():
            return nullcontext(lambda score: ("search", "search", score))

        with SpecialistPool({"architecture": load}) as pool:
            self.assertEqual(architecture_advice(pool, 0.96)["proposal"], "search")
            self.assertEqual(
                architecture_advice(pool, 0.8, min_confidence=0.7)["proposal"], "search"
            )
            for invalid in [float("nan"), -0.01, 1.01]:
                with self.assertRaises(ValueError):
                    architecture_advice(pool, invalid)
                with self.assertRaises(ValueError):
                    architecture_advice(pool, 1, min_confidence=invalid)

    def test_only_relevant_heads_see_the_same_encoding(self):
        for pattern, family in [
            ("history", "versions"),
            ("latest", "conflicts"),
            ("consensus", "conflicts"),
            ("schedule", "dependencies"),
        ]:
            self.assertEqual(self.advice((pattern, pattern), family, pattern), pattern)
        self.assertEqual(self.advice(("search", "search")), "search")
        self.assertEqual(self.advice(("none", "clarify")), "defer")
        self.assertEqual(self.advice(("lookup", "schedule")), "defer")

    def test_disagreement_cannot_install_a_pattern(self):
        self.assertEqual(
            self.advice(("history", "none"), "versions", "history"), "defer"
        )
        self.assertEqual(self.advice(("history", "none"), "versions", "none"), "none")
        self.assertEqual(
            self.advice(("latest", "latest"), "conflicts", "consensus"), "defer"
        )
        with self.assertRaises(ValueError):
            self.advice(("latest", "latest"), "conflicts", "search")
        with self.assertRaises(ValueError):
            self.advice(("unknown", "search"))


class ReadoutTests(unittest.TestCase):
    def test_local_weights_follow_the_trained_label_order(self):
        from pathlib import Path
        import tempfile
        from tools.architecture_choice import architecture_loaders

        try:
            import numpy as np
        except ImportError:
            self.skipTest("optional NumPy model adapter")

        labels = [
            "lookup",
            "latest",
            "history",
            "changes",
            "consensus",
            "schedule",
            "search",
            "bounded_queue",
            "none",
            "clarify",
        ]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            size = len(labels)
            np.savez(
                root / "routes.npz", names=labels, mu=np.zeros(size), w=np.eye(size)
            )
            np.save(root / "retrieval.npy", np.zeros(1))
            family = ["lookup", "latest", "consensus", "none", "clarify"]
            np.savez(
                root / "conflicts.npz",
                names=labels,
                mu=np.zeros(size),
                labels=family,
                w=np.eye(size)[:, [labels.index(k) for k in family]],
            )
            keys = labels[::-1]
            scores = np.zeros(size)
            scores[keys.index("latest")] = 12
            with SpecialistPool(architecture_loaders(root, root), max_loaded=1) as pool:
                result = architecture_advice(pool, (scores[:, None], scores, keys))
                self.assertEqual(result["proposal"], "latest")
                self.assertEqual(pool.resident, ("conflicts",))
                with self.assertRaises(ValueError):
                    architecture_advice(
                        pool, (scores[:, None], scores, ["latest"] * size)
                    )
