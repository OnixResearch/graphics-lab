# Experiment protocol

## Evidence classes

Keep source inspection, authored fixtures, pure correctness checks, mounted
behavior, captures and physical measurements distinct. The CPU damage oracle
checks equality of real pixel buffers; it records no GPU or frame-rate result.
Planned browser work has no passing result until its actual adapters execute.

## Exact inputs before comparisons

A comparable run identifies the full source revision, dirty-tree disposition,
build/artifact hashes, adapter revisions, dependency/toolchain identities,
workload version and fixture hashes. Browser runs additionally retain the exact
browser build, effective flags and backend, OS, CPU, GPU/adapter and driver,
viewport, device-pixel ratio, display settings relevant to the instrument, font
and image inputs, and color/alpha conventions. A product version string or moving
branch name alone is insufficient.

Unknown fields stay unknown. A development run with incomplete provenance may
help debugging but cannot become a qualified comparison by adding a label later.
Fields inapplicable to a CPU-only check are explicitly inapplicable, not invented
browser/GPU identities. Identifiers and measurements are different facts.

## Stable workload families

| ID | Workload and held-constant inputs |
| --- | --- |
| `cpu-damage-v1` | Complete versus damaged-region repaint of the same finite scene/update sequence, dimensions and pixel convention |
| `preview-static-v1` | Settled component frames under a fixed camera path; identical content, scale and visibility |
| `preview-mutation-v1` | A fixed subset changes at declared steps; record visible content generations and capture/update delay |
| `preview-layout-v1` | Named width, text and image changes with fixed resources; check geometry and clipping before timing |
| `preview-input-v1` | Named pointer, keyboard, text and overlay operations with accepted state, focus and hit-target assertions |
| `preview-lifecycle-v1` | Bounded mount, replace, hide, reveal and disposal cycles, including unavailable resources and backend loss |

The browser families form the planned `browser-preview-v1` experiment. Their
exact fixtures and budgets must be frozen before execution. Do not call a scene
with thousands of cached frames thousands of simultaneously updating apps.
Record total, mounted/running, visible, changing and focused frame counts.

## Correctness before speed

The CPU seed requires byte-for-byte equality of complete and incremental pixel
buffers after every selected update. Preserve a counterexample on mismatch.
Selected malformed geometry and boundary cases must fail or clip according to
the declared contract; matching output is not universal graphics correctness.

Browser gates are independent:

- **Pixels:** compare settled output under fixed assets and raster conditions.
  Any tolerance is declared before looking at results, with its rationale.
- **Geometry:** bounds, transforms, clipping and hit regions agree at the chosen
  coordinate seam; a screenshot cannot establish hit-testing correctness.
- **Input and focus:** assert the accepted component state and actual focus,
  including disabled actions, overlays, typing and cross-frame navigation.
- **Freshness:** correlate a content generation with the pixels presented.
  Cached or low-detail content remains identifiable until the new generation is
  shown; fast camera motion does not establish fresh component updates.

A failed or unsupported required gate prevents an adoption claim for that
workload. It remains in the report instead of disappearing from timing results.
DOM fallback is reported as DOM, never as a successful GPU observation.

## Physical measurements

Predeclare trial count, warm-up, cold/warm cache conditions, active-frame counts,
update rate, time/resource/output bounds and practical decision thresholds.
Use repeated paired or counterbalanced trials. Keep startup, capture/raster,
compositing, accepted-interaction latency and cleanup separate.

Retain raw samples and their populations before computing median or tail
statistics. Browser animation-frame cadence is not a direct GPU-time or physical
input-to-photon instrument. Record the clock/instrument for each quantity;
unavailable GPU timing or memory is unknown. Do not sum overlapping counters or
substitute allocated texture capacity for measured resident memory.

The planned population includes failures, timeouts, cancellation, device loss,
unsupported configurations and unresolved outcomes. A cancelled request is not
proof of released resources. Record cleanup outcomes for experiment-owned
resources. Timing a failed correctness case is diagnostic, not an accepted win.

## Publication

Write each run to a new caller-selected directory under ignored `runs/`; never
overwrite an earlier trial. Retain inputs/provenance, correctness outcomes,
raw samples when measured, and a human-readable summary. Publish `COMPLETE` last.
Always read the report's outcome separately from the marker. The current CPU
seed is stricter: it publishes `COMPLETE` only after its required correctness and
negative-control checks pass. Future browser runs may publish a complete record
of failed or unsupported trials, with those outcomes explicit in the report.

CPU and browser output formats may differ. Avoid a universal graphics schema
before two real consumers need it. Commit only compact reviewed evidence with
exact provenance and limitations; private inputs and raw browser profiles stay
outside source. Report which commands and cohorts actually ran.
