# Research roadmap

## 1. Keep the CPU correctness seed useful

Maintain complete-versus-damaged repaint equality on bounded real pixel fixtures.
Add a case only for a concrete invalidation, clipping or geometry question. Keep
the result separate from GPU, browser, text-engine and throughput claims.

## 2. Compare browser preview strategies

Implement the [planned browser experiment](../openspec/changes/compare-browser-preview-renderers/proposal.md):
native DOM baseline, explicit gpucanvas candidate and separately identified DOM
fallback. Freeze correctness gates and workload populations before timing. The
first result may be adopt, defer, reject or insufficient evidence.

## 3. Extend only for named consumers

| Area | First useful question |
| --- | --- |
| Compositing and damage | Which invalidation or caching policy preserves output while reducing measured work? |
| Layout and text | Where do geometry, shaping, font fallback or pixel differences arise under identical inputs? |
| Images | Which decode, scale, upload and residency choices meet fixed quality and memory bounds? |
| GPU graphics | Which backend or submission strategy helps the actual workload, including initialization and cleanup? |

Each new lane needs a named consumer, pinned baseline, independent correctness
conditions and finite resource limits. Shader/compiler correctness belongs with
Compiler Lab when compilation is the research subject. Distributed contention
belongs with Systems Lab; model-serving measurements belong with Inference Lab.

No roadmap item creates a production dependency or qualification automatically.
