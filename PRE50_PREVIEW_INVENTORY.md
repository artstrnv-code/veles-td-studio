# pre50 — Preview & Inventory

The Preview button starts a separate process of `veles-creator`. It loads saved project files and uses real `ProjectRuntime`, the Lua VM and fixed-tick Core. Restart / reload reads saved files again. It never writes scene changes back to TOML. A component preview creates a transient neutral entity and passes empty/default params; scripts that need a resource, another actor or special scene should be previewed in a configured scene. Entity preview spawns one authored definition. Scene preview starts the selected scene rather than always using the manifest entry.

The initial renderer is deliberately simple: object snapshots, optional PNG/JPEG textures, grid, health bars, resources and projectiles. Optional scene `[visual] background = "assets/textures/board.png"` sets the background. It does not yet draw PAM frames or import animations in the editor. The old Bevy/PAM graphical demo is unchanged. Errors in simulation are shown in the preview window; the editor console reports file operations and preview process exits, not a forwarded Lua stdout stream.

## Inventory

`[metadata] inventory = true` requires `[inventory]` with `cost`, `resource`, `cooldown`, optional `icon`. Set metadata flag false and remove the block to disable. Inventory editor lists all authored entities and opens their TOML with a basic card settings form. The form changes the in-memory TOML and normalizes its formatting, including removing comments. Save writes the changes.

Scene settings:

```toml
[inventory]
entities = ["producer", "shooter"]
choose = true
slots = 2
layer = "structures"
```

Choose is the standard pre-game card selection layout. The simulation does not advance while it is open. Select the configured number of cards, press Start, select a card, click a free cell. `choose = false` starts with the listed cards (limited by `slots`, if specified). Cost is charged from the shared scene resource only after validating the cell, card, cooldown and funds. A successful placement starts cooldown in simulation ticks. No charge or cooldown on ordinary rejected requests. Inventory currently supports one player and single-cell placement, in one configured grid layer. It is a host-session API (`creator::Inventory`) usable without GUI; selection and cooldown are not included in the existing Game checkpoint. Scene restart builds a fresh inventory.

## Example workflow

1. Launch the editor with the default project `projects/creator_demo`.
2. Open `scenes/first_level.toml` and click Preview.
3. Select Producer and Shooter and click Start. Place cards in available cells. Producer's two Lua components run via Core; resource income and cooldown depend on fixed ticks. Wave spawns and combat use the existing runtime. This is a timed demonstration, not a complete PvZ level.
4. Return to the editor, modify the components or entities, save, restart preview.

The original legacy PvZ project does not yet use the new entity/scene format; it is kept unchanged. Legacy CLI and graphics continue to have their previous entry points.
