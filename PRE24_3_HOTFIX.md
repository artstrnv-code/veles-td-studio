# pre24.3 — Bevy 0.20 compatibility hotfix

Fixes E0423, E0596 (two sites), E0308, and the reported deprecated Interaction warnings in `examples/original_pam_combat.rs`.

The Conehead button uses the modern UI widget and runs the same restart function on `Added<Pressed>`; C/B/R shortcuts are unchanged. The optional graphics dependency explicitly enables `bevy_ui_widgets`. No changes to Rust core, PAM assets, socket math, combat, or armor HP.

Reference: https://bevy.org/learn/migration-guides/0-19-to-0-20/

Run from project root:

```powershell
cargo check --features graphics --example original_pam_combat
cargo run --features graphics --example original_pam_combat
cargo test --test pam_affine_socket_cone
```

Validation: source substitutions and archive integrity checked; no Cargo executable is available in the preparation environment. Visual geometry, projectile placement and button interaction are pending Windows validation.
