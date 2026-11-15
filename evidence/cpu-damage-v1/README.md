# CPU damage reference: verified bootstrap

Executed on 2026-11-15 UTC from source
[`f830a6dd3b837cfb56a671d3c1bc84c1e2f44fbd`](https://github.com/OnixResearch/graphics-lab/commit/f830a6dd3b837cfb56a671d3c1bc84c1e2f44fbd).

[CI run 43679260521](https://github.com/OnixResearch/graphics-lab/actions/runs/43679260521)
completed successfully on Linux x86_64. It checked the pinned Nix package,
formatting, Clippy with warnings denied, five unit tests and doctests (none), then
built and executed the reference CLI. The toolchain is Rust 1.85.1; Nix reported
2.35.6. No macOS, ARM, browser or GPU execution is claimed.

## Observations

| Observation | Result |
| --- | ---: |
| Framebuffer | 48 × 32 |
| Compared RGBA pixels | 1,536 |
| Damage-region pixels | 589 |
| Full repaint versus damage repaint mismatches | 0 |
| Incomplete-damage negative-control mismatches | 186 |

The negative control's first mismatch was `(5, 7)`: expected RGBA
`[170, 36, 32, 255]`, observed `[105, 113, 136, 255]`. This establishes the oracle
detects this deliberately omitted old-bounds invalidation. It is one deterministic
fixture transition, not a benchmark, independent proof of all raster semantics,
or evidence for browser/GPU adoption.

## Preserved bytes and provenance

- [bootstrap-ci.zip](bootstrap-ci.zip) is the complete original GitHub Actions
  artifact, including all five PPM captures, report, `COMPLETE` and provenance.
- [report.json](report.json) is an unchanged extracted copy for easy review.
- [artifact-files-sha256.txt](artifact-files-sha256.txt) hashes every archive entry.
- [input-and-executable-sha256.txt](input-and-executable-sha256.txt) records the
  Cargo/Nix/toolchain inputs and the executed binary.
- [source-revision.txt](source-revision.txt), [nix-version.txt](nix-version.txt) and
  [runner-platform.txt](runner-platform.txt) are unchanged shell observations.

Archive SHA-256:

```text
743c89ac3a06903fdbf10ed62e33eb760160f706f811779b720d1782762f0fd0
```

Original artifact ID: `14147588531`. Its remote copy expires on 2026-11-29; the
committed archive preserves the bytes beyond that temporary retention period.
The downloaded archive hash was verified against GitHub's artifact digest.

The renderer honestly records `caller_supplied_unverified` for revision
provenance because it cannot verify a checkout. This CI run supplies the separate
binding: checkout at the above commit, clean tracked/untracked status before the
run, source revision passed by `git rev-parse HEAD`, and executable/input hashes.
The report was not rewritten to invent stronger provenance inside the renderer.

## Reproduce

Check out the exact source commit above, then:

```sh
mkdir -p runs
nix flake check --no-update-lock-file
nix run . -- reference \
  --output runs/bootstrap-replay \
  --source-revision "$(git rev-parse HEAD)"
```

Use a new directory for every execution. Compare the report's correctness fields
and exact PPM bytes; the CPU seed has no timing data to compare. Both render paths
share a rasterizer, so the independent known-pixel unit tests remain relevant.
