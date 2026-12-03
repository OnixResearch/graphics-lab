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

## Cross-Repo Rising-Tide Mandate

- **Never work around upstream bugs locally — fix them upstream:** Whenever an experiment, workflow, or integration uncovers a bug, missing primitive, performance bottleneck, or ergonomic gap in any of our repositories (`OnixResearch/*`, `onixcomputer/*`, `brittonr/*` — including `lattice`, `kiln`, `mneme`, `cairn`, `vein`, `octet`, `noble-lang`, `onix-core`, `OnixOS`, `rsi-lab`, and all `*-lab` repos), spawn a dedicated swarm worker (with a narrow Kiln claim) to fix it upstream in that repository with regression tests and merge to `main`, then immediately update the consuming repository and verify end-to-end.
- **No silent local workarounds:** Do not leave permanent monkey-patches or copy-pasted fallbacks in one repo for defects that belong in another owned repo; every improvement compounds across the entire ecosystem (*rising tides raise all ships*).

## Lattice-First Orchestration Mandate

- **Orchestrate multi-step & multi-lab workflows in Lattice (`*.ncl`), not Python or Bash glue:** Whenever a workflow chains two or more stages, invokes multiple `OnixResearch/*-lab` or fleet binaries, fans out parallel checks/arms, or branches on pass/fail/promotion gates, author and run it as a typed **Lattice Nickel DAG (`*.ncl`)** via `lattice` (calling compiled Rust CLIs directly from Lattice nodes, using native `Condition`, `Merge(All)`, and `Merge(First)` edges) rather than writing sequential Python or Bash orchestrator scripts.
- **Keep leaf helpers thin and atomic:** Python or shell scripts are strictly for single-node atomic compute/adapters (e.g., thin JSON formatting, GPU worker kernels, or single-stage unit logic), never for multi-stage pipeline orchestration, ad-hoc retry loops, or stringing together multiple lab tools.
- **Fix Lattice upstream when orchestration hits a gap:** If a workflow cannot be expressed cleanly in Lattice (e.g., missing node policy, timeout/resume behavior, or conditional merge edge case), apply the **Cross-Repo Rising-Tide Mandate** — fix it upstream in `OnixResearch/lattice` with regression tests and merge to `main` instead of falling back to Python/Bash orchestration.
