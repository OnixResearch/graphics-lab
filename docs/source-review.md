# Source review

Reviewed references for the initial scope, 2026-11-14. Source inspection is not
an executed benchmark. No Dessn, gpucanvas or browser/GPU performance result is
claimed by the lab bootstrap.

| Source | Evidence and relevance | Boundary |
| --- | --- | --- |
| [Dessn post](https://x.com/eminimnim/status/2121249063576228036) | The author claims roughly 7,000 interactive HTML/CSS frames, over two million elements and 120 fps, with a custom Rust renderer/bundler. This motivates the question. | Unverified author claims; no renderer source, reproducible cohort or independent result was inspected. |
| [Dessn codebase preparation](https://www.dessn.com/blog/how-dessn-connects-to-your-codebase) | Describes real UI components/styles/routing with mocked data, sign-in and network dependencies. | A working preview does not establish actual backend integration. The page is mutable documentation, not an implementation pin. |
| [gpucanvas `338a88d390dfa68ad10e43625d5fbf179f37c38e`](https://github.com/berkantay/gpucanvas/tree/338a88d390dfa68ad10e43625d5fbf179f37c38e) | Public TypeScript/React-or-DOM implementation using browser HTML-in-Canvas capture and WebGPU composition; a concrete candidate for a separate experiment. | It is distinct from Dessn's claimed Rust renderer. Upstream demo claims are not lab measurements. |
| [Rats `6be26efd727611b10232fb6657653ea2b15ff651`](https://github.com/brittonr/rats/tree/6be26efd727611b10232fb6657653ea2b15ff651) | Existing component fixtures, Meteorite browser showcase and bounded performance/evidence conventions. | A private product source, not a required lab dependency; maintain application authority and renderer-specific support. |
| [Systems Lab `19912f1c0e6fab744a11b93b0eb05b94fd19f857`](https://github.com/OnixResearch/systems-lab/tree/19912f1c0e6fab744a11b93b0eb05b94fd19f857) | Pure experiment core, explicit adapters, finite runs, OpenSpec and COMPLETE-last publication. | Its synthetic service model supplies no graphics performance evidence. |

## gpucanvas observations

The pinned [README](https://github.com/berkantay/gpucanvas/blob/338a88d390dfa68ad10e43625d5fbf179f37c38e/README.md)
and [GPU backend](https://github.com/berkantay/gpucanvas/blob/338a88d390dfa68ad10e43625d5fbf179f37c38e/src/gpu-backend.ts)
show DOM content captured into an atlas, page parking, thumbnail/detail levels,
cached tiles and visibility-aware refresh. Small content and thumbnails have
different refresh limits. Therefore camera frame rate and content freshness need
separate observations. Capability checks and a DOM fallback also require the
experiment to retain the backend actually used.

Do not copy the candidate's TypeScript API into a shared lab or Ratcore contract.
Keep any adapter local to the experiment. Before importing source/assets, record
the exact files and applicable license/notices; referencing a project or measuring
its behavior is not a source-copy provenance record.

## Existing consumer decisions

Rats' [scene-intent evaluation](https://github.com/brittonr/rats/blob/6be26efd727611b10232fb6657653ea2b15ff651/docs/scene-intent-evaluation.md)
and [component-inspection evaluation](https://github.com/brittonr/rats/blob/6be26efd727611b10232fb6657653ea2b15ff651/docs/component-inspection-evaluation.md)
explicitly defer general shared abstractions. The lab does not reverse them.
[Rats #14](https://github.com/brittonr/rats/issues/14) remains the product comparison
feature, and [Rats #15](https://github.com/brittonr/rats/issues/15) remains optional
consumer adapter qualification. Graphics Lab owns the research comparison.

Any future experiment must refresh this record with its actually selected full
revisions, builds and compatibility evidence. A newer branch tip is not covered
by an earlier source review.
