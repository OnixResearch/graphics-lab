# Observable requirements

## Exact cohort

Given a requested comparison, every trial records full source/adapter revisions,
build hashes, workload identity, exact browser and relevant device/driver facts.
When a required identity is missing or the input build changes, the result cannot
be admitted to that comparison as though it were the requested cohort.

## Backend truth

Given a requested GPU trial with unavailable capability, the result is unsupported
or an explicitly named fallback arm. A DOM fallback never satisfies a GPU trial.
Requested and actual backend remain present in the published report.

## Matched workloads

Given baseline and candidate trials, content, geometry, assets, input sequence,
active/visible/updating populations and declared quality settings are matched or
reported as changed factors. Hidden or throttled work cannot be silently counted
as equivalent continuously updating work.

## Independent correctness observations

Given the same fixture and operation, compare pixels and geometry and inspect the
accepted component state and focus. A passing image cannot stand in for a missing
input/focus observation. Required failures and unsupported behaviors remain
explicit and prevent a wider adoption claim.

## Freshness

Given an accepted content mutation, correlate the expected generation with the
visible result. A cached texture, placeholder or low-detail intermediate is
identified as such until the expected content arrives. Camera frame cadence alone
does not satisfy this requirement.

## Measurement and population

Given physical trials, retain raw samples, units, instruments, warm-up/cache state,
and all planned outcomes. Failed, timed-out, cancelled, unsupported and unresolved
trials remain in their denominators. Unknown GPU or memory measurements are not
zero. A CPU-only seed cannot satisfy a browser/GPU measurement requirement.

## Publication and cleanup

Given a run, create a new output directory and write COMPLETE only after its
artifact set is published. Interrupted publication lacks the marker; a completed
artifact set can still report failed work. Record cleanup of owned resources and
do not infer physical release from a cancellation request.

## Product boundary

Given a comparative report, Rats and Kiln retain their existing behavior,
authorization and acceptance ownership. The report may motivate their changes;
it cannot install a renderer, qualify an adapter or approve a product release.
