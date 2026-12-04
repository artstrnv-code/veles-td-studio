# pre23 — Animation State Controller and graphical zombie fixture

Generic animation state controller. Mapping logical state names to existing PAM labels is declared in TOML (`[animation.states]`). `idle` is required; `walk` optional; `attack` and `death` are manual action states in this release.

On each fixed tick, controllers inspect actual movement. If moving and `walk` is mapped, play walk; otherwise idle. A one-shot action plays to the end of its clip and transitions to idle or walk. No hard-coded Plant/Zombie logic.

The bundled `zombie_fixture.pam.json` is a SYNTHETIC multilayer test fixture — not a PvZ2 zombie animation. Its corresponding Bevy visualization draws colored body-part rectangles with per-frame transforms from the PAM draw list. Replace the fixture with a genuine decoded Browncoat PAM + verified atlas to validate the real art; those resources are not included.

Run `cargo test --test animation_controller` and `cargo run --features graphics --example zombie_pam_visual`. Visual keys: W walk toggle, A attack, D death, R reset, Esc quit. For now death is one-shot and returns to movement, not a gameplay death/despawn event. Gameplay death mechanics must be specified separately.

Limitations: Bevy graphic preview intentionally uses debug geometry instead of real zombie texture; actual PAM image atlas integration is future work. Existing peashooter visual demo remains intact.
