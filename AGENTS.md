# Working in Graphics Lab

Graphics Lab owns bounded experiments in rendering, compositing, layout, text,
images, and GPU graphics. Its outputs are reproducible evidence and adoption
recommendations for named consumers.

## Boundaries

- Keep deterministic graphics logic and correctness oracles pure. Put clocks,
  files, browser processes, GPU devices, and measurement tools in explicit shells.
- Rats owns component semantics, accessibility, interaction and shipped renderer
  adapters. Kiln owns artifact identity, preview lifecycle and review decisions.
  Their product work must not depend on an uncompleted lab experiment.
- Inference Lab owns model serving; Systems Lab owns cross-system composition;
  Compiler Lab owns compiler transformations. Coordinate through exact artifacts.
- Do not promote an experiment into a shared scene API, GUI toolkit, browser
  engine or production dependency without separate consumer evidence and review.

## Evidence

- Name every workload and bound dimensions, objects, frames, duration, memory,
  retries and output volume. Record all attempted variants, including failures,
  unavailable capabilities, missing measurements and negative controls.
- Distinguish source review, synthetic correctness runs, replay and live device
  measurements. A working CPU oracle is not GPU performance evidence.
- Record exact source revisions, input/configuration identities, build/toolchain,
  adapter, browser, device and driver where relevant. A user-supplied revision is
  an assertion until the shell verifies a clean matching checkout and build.
- Establish pixel, geometry, interaction, focus, accessibility and freshness
  correctness appropriate to the workload before comparing performance. State
  tolerances before collecting results. Preserve raw observations and samples.
- Count total, mounted/running, visible and changing previews separately. Report
  cached texture composition separately from fresh layout, paint and execution.
- Do not silently rename fallback execution as the requested renderer. Unsupported
  paths and failed correctness gates remain explicit non-success outcomes.
- Write each run into a new directory under ignored `runs/`. Write `COMPLETE`
  last. Publication completeness and experiment success are distinct statuses.
  Never replace an existing run. Keep compact reviewed evidence under `evidence/`.

## Change process

New experiments or semantic changes need an OpenSpec proposal, design, tasks and
observable requirements under `openspec/changes/`. Keep future work unchecked.
Extend existing issues when ownership and acceptance criteria overlap.

Use the pinned Rust/Nix environment. The seed has no external Rust dependencies.
Run formatting, Clippy, tests and the actual CLI before describing it as working.
Run `nix flake check --no-update-lock-file` where Nix is available; otherwise state
the unexecuted check and use CI. Do not hand-edit lock hashes or claim a platform
passed because it is declared in the flake.

Keep changes small and reviewable. Preserve exact source citations and state
limitations near conclusions. Performance claims require actual matched trials,
not estimates from source code or the presence of a GPU API.
