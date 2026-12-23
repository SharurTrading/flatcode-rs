"""Bound resident specialists for one trusted local inference worker."""

from collections import OrderedDict
from collections.abc import Callable, Mapping
from contextlib import AbstractContextManager, ExitStack
import os
from threading import Lock
from typing import Self

Predict = Callable[..., object]
Loader = Callable[[], AbstractContextManager[Predict]]


class SpecialistPool:
    """Keep at most max_loaded heads open, excluding the shared encoder.

    Loaders own their resources until context exit. Predictions must return
    detached results, and must not call back into this single-device worker.
    """

    def __init__(self, loaders: Mapping[str, Loader], *, max_loaded: int | None = None):
        if max_loaded is None:
            max_loaded = int(os.environ.get("FLATCODE_MAX_SPECIALISTS", "3"))
        if type(max_loaded) is not int or max_loaded < 1:
            raise ValueError("max_loaded must be a positive integer")
        self._loaders = dict(loaders)
        self._limit = max_loaded
        self._resident: OrderedDict[str, tuple[ExitStack, Predict]] = OrderedDict()
        self._device = Lock()
        self._closed = False

    @property
    def resident(self) -> tuple[str, ...]:
        """Return loaded names from least to most recently used."""
        with self._device:
            return tuple(self._resident)

    def _evict(self) -> None:
        name = next(iter(self._resident))
        resource, _ = self._resident.pop(name)
        try:
            resource.close()
        except BaseException:
            # Failure to release a slot makes further capacity accounting unsafe.
            self._closed = True
            raise

    def predict(self, name: str, *args, **kwargs):
        # Serialize the shared device including inference, not just cache access.
        with self._device:
            if self._closed:
                raise RuntimeError("specialist pool is closed")
            load = self._loaders[name]
            if name in self._resident:
                self._resident.move_to_end(name)
            else:
                if len(self._resident) == self._limit:
                    self._evict()
                resource = ExitStack()
                predict = resource.enter_context(load())
                self._resident[name] = resource, predict
            return self._resident[name][1](*args, **kwargs)

    def close(self) -> None:
        with self._device:
            self._closed = True
            failures = []
            while self._resident:
                try:
                    self._evict()
                except Exception as error:
                    failures.append(error)
            if failures:
                raise ExceptionGroup("failed to release specialists", failures)

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_):
        self.close()
