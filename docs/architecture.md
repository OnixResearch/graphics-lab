# Architecture and ownership

Graphics Lab runs bounded comparisons of rendering, compositing, layout, text,
images and GPU graphics. It owns experiment definitions and comparative evidence,
not the applications that may adopt a result. The root README is the current
implementation ledger; the browser comparison is planned.

## Experiment path

1. A versioned workload fixes content, dimensions, operations and expected results.
2. Explicit adapters run the baseline and candidate against those same inputs.
3. Correctness checks inspect pixels, geometry and accepted behavior separately.
4. Named instruments acquire measurements with their units and limitations.
5. A report retains every planned trial and links results to exact inputs.

Keep deterministic geometry, fixture generation and comparison logic separate
from browser/GPU objects, clocks, processes and file publication. An adapter owns
only the resources explicitly created for its experiment. Missing capabilities
produce an unsupported result; a permitted fallback names the backend actually
used and is a separate comparison arm.

## Initial correctness seed

The CPU seed compares a complete repaint with an incremental repaint of damaged
regions using real pixel buffers. Exact equality tests the damage path against
the complete path for the selected scenes and updates. If both paths share a
rasterizer, agreement does not independently prove that rasterizer correct.
The seed is neither a GPU implementation nor a performance benchmark.

## Ownership

| Owner | Responsibility retained there |
| --- | --- |
| Graphics Lab | Graphics fixtures, experimental adapters, correctness oracles, measurement protocols and scoped comparisons |
| [Rats](https://github.com/brittonr/rats) | Component behavior, accessibility, input/focus, maintained renderers and the story/comparison product surface |
| [Kiln](https://github.com/OnixResearch/kiln) | Candidate/build identity, preview admission and lifecycle, review and acceptance |
| [Inference Lab](https://github.com/OnixResearch/inference-lab) | Model loading, serving and inference backend measurements |
| [Systems Lab](https://github.com/OnixResearch/systems-lab) | Cross-system composition, admission, contention, recovery and accounting |
| [Compiler Lab](https://github.com/OnixResearch/compiler-lab) | Compiler transformations and correctness when compilation itself is the subject |

Graphics Lab may consume a pinned, exported Rats fixture without importing Rats'
application authority or requiring its private checkout for ordinary lab builds.
[Rats #14](https://github.com/brittonr/rats/issues/14) owns the comparison feature;
[Rats #15](https://github.com/brittonr/rats/issues/15) owns any optional consumer
adapter qualification. Neither depends on a favorable lab result.

## Promotion

An experiment can recommend adopt, defer or reject with explicit scope. Adoption
requires a change and qualification in the consuming repository. A fast trial,
matching image or successful capture cannot grant browser compatibility,
accessibility, application acceptance or production readiness.
