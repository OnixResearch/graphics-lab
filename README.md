# Graphics Lab

Reproducible experiments in rendering, compositing, layout, text, images and GPU
graphics. The lab turns bounded workloads into correctness evidence, measurements
and adoption decisions for named consumers.

## Current state

The executable seed, `cpu-damage-v1`, is a dependency-free Rust **CPU correctness
experiment**. It rasterizes clipped, overlapping rectangles with integer
source-over alpha blending, then compares a full repaint with repainting the
damaged region after a change. An intentionally incomplete damage region is a
negative control: the pixel oracle must detect the stale pixels.

The first browser experiment, `browser-preview-v1`, will compare plain DOM with an
optional HTML-in-Canvas/gpucanvas adapter using the same interactive preview
fixtures. Its [protocol](openspec/changes/compare-browser-preview-renderers/design.md)
is specified; the browser harness and GPU measurements are future work.

The CPU seed establishes a small correctness workflow. It does not reproduce the
Dessn demo, exercise a GPU, implement CSS/layout/text, or measure frame rates.

## Run the reference experiment

With the pinned Rust 1.85.1 toolchain:

```sh
mkdir -p runs
cargo test --offline --locked --all-targets
cargo run --offline --locked -- reference \
  --output runs/reference-001 \
  --source-revision "$(git rev-parse HEAD)"
```

With Nix:

```sh
mkdir -p runs
nix flake check --no-update-lock-file
nix run . -- reference \
  --output runs/reference-nix-001 \
  --source-revision "$(git rev-parse HEAD)"
```

The output directory must not already exist. The command writes a JSON report,
portable PPM images and a final `COMPLETE` marker after the experiment's required
checks pass. The report retains mismatch counts and the negative-control result.
Source revision is mandatory; direct CLI runs record the supplied identity and
must not be promoted to comparative evidence without checking the checkout/build.

CI checks formatting, lints and tests, builds the pinned Nix package, executes the
CLI from the checked-out revision, and retains the run with source, executable
and input hashes. The flake declares Linux and macOS on x86_64 and aarch64; CI
executes Linux x86_64 only.

The [bootstrap evidence](evidence/cpu-damage-v1/README.md) retains the verified
initial run: 1,536 compared pixels, zero full/damage mismatches and 186 expected
negative-control mismatches. The complete CI archive is committed alongside its
report and hashes.

## Ownership

| Repository | Owns |
| --- | --- |
| **Graphics Lab** | Graphics fixtures, research adapters, correctness oracles, measurement protocols and comparative reports |
| [Rats](https://github.com/brittonr/rats) | Component semantics, accessibility, input/focus, the story gallery and shipped renderer adapters |
| [Kiln](https://github.com/OnixResearch/kiln) | Exact build/artifact identity, preview admission/lifecycle and code review |
| [Systems Lab](https://github.com/OnixResearch/systems-lab) | Cross-system composition, shared-resource contention, recovery and accounting |
| Inference Lab | Model loading, serving and inference backend evaluation |
| [Compiler Lab](https://github.com/OnixResearch/compiler-lab) | Compiler transformations and compiler correctness experiments |

The lab's renderer research is optional evidence for consumers. It does not gate
the [Rats comparison gallery](https://github.com/brittonr/rats/issues/14) or
[Kiln preview comparison](https://github.com/OnixResearch/kiln/issues/65).

## Start here

The initial browser research queue is:

1. [Bounded runner and plain-DOM baseline](https://github.com/OnixResearch/graphics-lab/issues/1)
2. [gpucanvas correctness and freshness qualification](https://github.com/OnixResearch/graphics-lab/issues/2)
3. [Matched trials and adoption report](https://github.com/OnixResearch/graphics-lab/issues/3)

- [Architecture and boundaries](docs/architecture.md)
- [Experiment and evidence protocol](docs/experiment-protocol.md)
- [Pinned source review](docs/source-review.md)
- [Roadmap](docs/roadmap.md)
- [Browser comparison proposal](openspec/changes/compare-browser-preview-renderers/proposal.md)
- [Contributor instructions](AGENTS.md)

Generated runs belong in ignored `runs/`; compact reviewed records belong in
`evidence/`. New experiments use the [OpenSpec change structure](openspec/README.md).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
