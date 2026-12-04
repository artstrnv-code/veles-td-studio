# pre24.4 — PAM matrix ordering and authored stop markers

Reported on Windows in pre24.3: Browncoat and Conehead body parts had incorrect rotations; walking stopped animating after the first cycle.

## Root causes and changes

- In the original binary PAM, a full matrix is stored as `a,c,b,d`, whereas our normalized JSON and `Affine2` accept `a,b,c,d`. The converter now swaps the off-diagonal elements on import for both image matrices and frame-change matrices. The existing scale divisors, translation, rotation-only records, color, UVs and mesh renderer are unchanged. Both JSON assets were regenerated from the bundled originals, consuming every byte. The binary format ordering was cross-checked against public PAM format documentation; no external codec is shipped or linked.
- A named clip ends at the first authored `stop` within the label range (or before the next label if there is no stop). An explicit loop does not stop permanently at that boundary. It displays the final frame and returns to its own start on the next animation frame. One-shots still stop; death still holds its final frame. Full timeline playback with explicit looping now ignores stop markers, as documented in the player.
- Normal and cone profiles, key bindings, muzzle socket, gameplay and Bevy mesh renderer remain unchanged.

## Validation

- Re-decode original `PEASHOOTER.PAM` (45,703 bytes) and `ZOMBIE_TUTORIAL.PAM` (218,754 bytes); all bytes consumed. JSON comparison with pre24.3 verifies that 1,146 plant and 4,397 zombie matrices changed only by swapping the two off-diagonal coefficients, with all other data unchanged.
- Pillow reference rendering: both idle poses, plus 90 frames of the walk clip (63–152 inclusive) with each appearance profile. Includes offline preview GIFs, not a recording of the Bevy runtime. `python tools/rsb_extract/render_pam_reference.py` reproduces the previews (Python 3.11 and Pillow).
- Six new Rust regression tests: named clip stop behavior, three real walk cycles, repeated idle, single attack/death, known original torso matrix, and ECS normal/cone walking.
- Rust/Cargo not available in the build environment. Rust tests and Bevy rendering must be verified on Windows.

```powershell
cargo test --test pam_matrix_loop_regression
cargo test
cargo run --features graphics --example original_pam_combat
```

Use Space to disable shooting so the zombie can walk for at least 9 seconds. C restarts with cone, B restarts without cone, R restarts the current profile. Confirm the zombie walks continuously and the jacket and limbs remain aligned. The cone is visual only. Existing bite damage remains unimplemented in this demo.
