"""Review a single assignment using one encoding and bounded, advisory choices."""

from contextlib import contextmanager
from functools import partial
import math
from pathlib import Path

from .specialists import Loader, SpecialistPool

_FAMILIES = {
    "versions": {"history", "changes", "latest"},
    "conflicts": {"lookup", "latest", "consensus"},
    "dependencies": {"schedule", "bounded_queue"},
}
_DECLINE = {"none", "clarify"}
_PATTERNS = {"search"}.union(*_FAMILIES.values())


def architecture_advice(
    pool: SpecialistPool, encoded: object, *, min_confidence: float = 0.96
) -> dict:
    """Ask one relevant specialist to check a proposed architecture pattern.

    The general head returns two votes. A specialist may confirm a shared
    pattern or support declining, but cannot break a tie in favor of code.
    """
    if not 0 <= min_confidence <= 1:
        raise ValueError("confidence threshold must be between zero and one")
    first, second, confidence = pool.predict("architecture", encoded)
    if not 0 <= confidence <= 1:
        raise ValueError("invalid architecture confidence")
    votes = {first, second}
    if not votes <= _PATTERNS | _DECLINE:
        raise ValueError("unknown architecture choice")
    candidates = votes - _DECLINE
    proposal = first if first == second else "defer"
    result = dict(
        classifier=first, option=second, proposal=proposal, confidence=confidence
    )
    if confidence < min_confidence:
        return dict(result, proposal="defer", reason="low_confidence")
    if not candidates:
        return result

    # Latest alone needs a check of how duplicate winners are resolved.
    family = (
        "conflicts"
        if candidates == {"latest"}
        else next(
            (name for name, patterns in _FAMILIES.items() if candidates <= patterns),
            None,
        )
    )
    if family is None:
        return result
    review = pool.predict(family, encoded)
    if review not in _FAMILIES[family] | _DECLINE:
        raise ValueError("specialist returned a choice outside its family")
    if review in votes and review in _DECLINE:
        proposal = review
    elif review != proposal:
        proposal = "defer"
    return dict(result, family=family, specialist=review, proposal=proposal)


def architecture_loaders(general: Path, specialists: Path) -> dict[str, Loader]:
    """Bind trusted local readouts. NumPy is required only when loading weights.

    Pass (centered option vectors, base logits, option names) to architecture_advice.
    The client keeps one encoder and supplies its output once per assignment.
    """
    return {
        "architecture": partial(_general, general),
        **{key: partial(_specialist, specialists, key) for key in _FAMILIES},
    }


def _ordered(vectors, keys, names):
    if len(keys) != len(names) or set(keys) != set(names):
        raise ValueError("architecture menu does not match the training labels")
    return vectors[[keys.index(name) for name in names]].ravel()


def _confidence(scores):
    """Top softmax score, useful for ranking uncertainty, not a correctness probability."""
    peak = max(scores)
    if not all(map(math.isfinite, scores)):
        raise ValueError("non-finite scores")
    return 1.0 / sum(math.exp(score - peak) for score in scores)


@contextmanager
def _general(directory: Path):
    import numpy as np

    with np.load(directory / "routes.npz", allow_pickle=False) as head:
        names = head["names"].tolist()
        center, weights = head["mu"], head["w"]
    if len(names) != len(_PATTERNS | _DECLINE) or set(names) != _PATTERNS | _DECLINE:
        raise ValueError("unexpected architecture labels")
    adapter = np.load(directory / "retrieval.npy", allow_pickle=False)

    def predict(encoded):
        vectors, logits, keys = encoded
        centered = _ordered(vectors, keys, names) - center
        primary = centered @ weights
        secondary = logits + vectors @ adapter
        confidence = min(_confidence(primary), _confidence(secondary))
        return names[primary.argmax()], keys[secondary.argmax()], confidence

    yield predict


@contextmanager
def _specialist(directory: Path, family: str):
    import numpy as np

    with np.load(directory / f"{family}.npz", allow_pickle=False) as head:
        labels = head["labels"].tolist()
        names = head["names"].tolist()
        center, weights = head["mu"], head["w"]
    if len(names) != len(_PATTERNS | _DECLINE) or set(names) != _PATTERNS | _DECLINE:
        raise ValueError("unexpected input menu for specialist")
    if len(labels) != len(set(labels)) or set(labels) != _FAMILIES[family] | _DECLINE:
        raise ValueError("unexpected specialist labels")

    def predict(encoded):
        vectors, _, keys = encoded
        centered = _ordered(vectors, keys, names) - center
        scores = centered @ weights
        if not np.isfinite(scores).all():
            raise ValueError("non-finite specialist scores")
        return labels[scores.argmax()]

    yield predict
