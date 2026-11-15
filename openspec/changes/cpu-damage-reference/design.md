# Design

`cpu-damage-v1` uses a fixed 48 by 32 RGBA framebuffer with an opaque background
and three ordered solid rectangles with RGBA colors. Rasterization clips to the
framebuffer. The straight-alpha integer source-over operation defines
`D = source_alpha*255 + destination_alpha*(255-source_alpha)`. Output alpha is
`round(D/255)` and each color is
`round((source*source_alpha*255 + destination*destination_alpha*(255-source_alpha))/D)`,
with nearest-integer rounding and ties upward. Zero alpha yields transparent black.
The fixture's opaque background keeps its output alpha at 255; captures contain
its RGB channels. This is a byte-channel fixture, not a color-managed browser or
GPU implementation.

Render the initial scene, then move/change a rectangle. The expected result is a
full repaint. For the candidate, clear the clipped bounding union of the old and
new rectangle and redraw all intersecting scene primitives in order. Compare
every pixel, retaining mismatch count and first mismatch. A control repaints only
the new bounds and must produce stale-pixel mismatches.

The shell requires a 40-hex source revision and a fresh output directory. Reports
include the fixed workload and full configuration; PPM images preserve exact
RGB values. Publication ends with `COMPLETE`. Filesystem errors and correctness
failures produce nonzero exit status; incomplete runs must not be treated as
successful evidence. Supplied source identity is not independently verified by
the pure renderer. CI binds it to a clean checkout and records executable hashes.
