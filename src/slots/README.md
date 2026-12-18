# slots

Reserved module boundary. Not wired into the crate yet.

This area owns typed implementation slots: the places where application-specific
work remains after a snippet or architectural pattern has been instantiated. It
tracks each slot's location, contract, status, dependencies, and readiness.

A slot is not a source file and not an empty function body. It is the unit of
work that can be scheduled, given context, filled, and verified.
