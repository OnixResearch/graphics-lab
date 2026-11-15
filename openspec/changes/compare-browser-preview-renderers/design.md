# Design

## Cohort and adapters

Freeze `browser-preview-v1` as explicit fixture, operation and resource records.
Use the `preview-static-v1`, `preview-mutation-v1`, `preview-layout-v1`,
`preview-input-v1` and `preview-lifecycle-v1` families in the shared protocol.
The lab fixture implementation owns its authored state; a Rats cohort consumes
an exact exported story and does not create a second canonical component model.

Keep baseline and candidate adapters behind experiment-local entrypoints. Record
the requested and actual backend, capability checks, effective settings, and
reason for unsupported/fallback outcomes. Never retry a GPU test as DOM while
retaining the GPU result label.

Before comparable trials, pin full repository/adapter revisions and bundle hashes,
toolchains, exact browser build and flags, device/driver identities, viewport/DPR,
fonts, images and color conventions. Unknown source or machine identity blocks
qualified comparison; it does not block an explicitly labelled development run.

## Correctness gates

Use a common accepted-state script with independent observations of:

| Gate | Observation |
| --- | --- |
| Pixel output | Settled capture under fixed assets; exact equality or a predeclared justified tolerance |
| Geometry | Frame/control bounds, transform, clipping and hit target at fixed points |
| Input | Accepted component state after pointer, keyboard, text and disabled-action cases |
| Focus | Actual focus owner and traversal through controls, overlays and adjacent frames |
| Freshness | Visible content generation after a mutation, including cached/low-detail transitions |

Record any reduced-resolution or stale presentation explicitly. Correct camera
motion over an old texture cannot pass the mutation/freshness gate. A screenshot
does not pass input or focus gates. Run failures remain visible in the population.

## Measurements and bounds

Freeze instance counts, update rate, warm-up, trial count, trial ordering and
budgets before measuring. Begin with small counts and bounded increases; do not
target an upstream headline count before the actual resource envelope is known.
Separate cold mount/capture from steady composition and accepted interactions.

Retain raw samples with clock/instrument and unit. Report frame-time distributions
only for the measured interval and state; browser callback intervals do not prove
GPU execution time or display latency. Memory reports identify what was measured,
and unknown counters stay unknown. Record teardown and device-loss outcomes.

Use a new output directory, publish provenance, correctness, samples and summary,
then write `COMPLETE`. Incomplete publication cannot replace a prior run. The
marker does not turn unsupported or failed trials into successes.

## Decision and integration

Predeclare practical thresholds for the selected consumer workload. A candidate
that wins composition time but loses a required behavior or freshness gate cannot
be recommended for that workload. A result can support a narrower use such as
overview-only composition, with its limitations stated.

Keep the lab adapter experimental. Product adoption remains a separate Rats
change/qualification, and a renderer result never changes Kiln review evidence.
No new production dependency is introduced by publishing the report.
