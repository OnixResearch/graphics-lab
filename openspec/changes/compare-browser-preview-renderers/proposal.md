# Compare browser preview renderers

Status: **planned; no browser comparison executed**.

## Question

For the same bounded set of real interactive UI previews, when does browser-native
GPU compositing improve responsiveness or resource use while preserving pixels,
geometry, input/focus behavior and content freshness?

Dessn's public demo motivates the question. The open gpucanvas project is a
distinct, inspectable candidate; its performance is not evidence for Dessn's
implementation, and neither project's claims are an accepted lab baseline.

## Intended result

A runnable, bounded comparison with exact inputs, raw observations, correctness
outcomes and a scoped adopt/defer/reject recommendation. Start with a small
public fixture cohort; a pinned Rats export may be an additional consumer cohort.
No ordinary lab build requires private Rats source.

Compare an explicit DOM baseline with the requested GPU candidate. An automatic
DOM fallback is a separately named result. Report total, active, visible and
updating frames rather than one ambiguous screen count.

## Ownership and exclusions

Graphics Lab owns experiment adapters, controls and measurements.
[Rats #14](https://github.com/brittonr/rats/issues/14) owns the comparison feature;
[Rats #15](https://github.com/brittonr/rats/issues/15) owns any optional consumer
adapter qualification. Kiln owns candidate/build/review authority.

This work does not implement a browser engine, replace Rats' renderers, add a
general scene/inspector API, or establish universal CSS/accessibility parity.
The existing CPU damage oracle is a separate correctness seed.

See [design](design.md), [tasks](tasks.md), [requirements](requirements.md) and the
shared [experiment protocol](../../../docs/experiment-protocol.md).
