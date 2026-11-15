# CPU damage reference

Establish a small executable graphics correctness workflow before adding browser
or GPU adapters. Moving a translucent overlapping rectangle can leave stale
pixels unless both its old and new bounds are repainted.

Add a dependency-free integer pixel renderer, a full-repaint oracle, a damaged
region repaint and an intentionally incomplete damage control. This experiment
is a correctness seed only; it supplies no performance or browser-parity result.
