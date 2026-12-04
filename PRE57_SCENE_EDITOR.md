# pre57 — Scene settings

Select a `scenes/*.toml` document in Creator and click **Scene settings**.
The form opens a detached draft of the current source, including unsaved changes.

- Edit scene ID, name and kind (`scene`, `level`, `map`). Kind remains metadata.
- Enable/disable placement grid, set columns, rows, world origin, cell size and layers.
- Choose a project-relative PNG/JPEG background from Assets or enter its path.
- Edit initial resource balances and capacities; add/remove resource keys.
- Configure scene inventory, card order, optional slot limit, Choose, placement layer.
- Add/remove initial objects and set their definition IDs and world coordinates.
- `Validate` uses saved project files and the real runtime loader; save edits to related entity files before validating. No ticks are executed.
- `Apply to scene TOML` validates and replaces only the in-memory scene tab; Save persists it. Close without applying discards the form. A changed or closed source tab is protected from stale form writes.

The `creator::scene_edit` module provides `SceneDraft`, `GridDraft` and
`validate_scene_draft`, independent of eframe. Existing rules, flags and timers
are preserved; edit them in the raw TOML. TOML comments and formatting are
normalized on Apply. No change to the existing scene format or simulation.

Initial scene spawns are not automatically registered in the placement grid.
The form is parameter-based: no drag-and-drop canvas or visual rule builder.
