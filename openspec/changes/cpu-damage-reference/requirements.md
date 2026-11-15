# Observable requirements

1. Full and correctly damaged repaint outputs are byte-for-byte equal for the
   fixed scene transition.
2. A deliberately incomplete repaint is detected by the same pixel oracle.
3. Alpha blending, draw order and offscreen clipping have independently specified
   expected pixels, including empty and extreme-coordinate cases.
4. Reported configuration and revision identify the supplied run; no GPU or
   timing measurement is inferred from CPU output.
5. An existing output directory is never overwritten. Invalid revision/CLI inputs
   fail clearly. The shell publishes `COMPLETE` only after required outputs and
   successful checks.
6. The actual CLI and tests run from the pinned toolchain. CI evidence identifies
   the checked-out source and executable and preserves negative-control outcomes.
