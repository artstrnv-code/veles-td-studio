# pre59 — Entity Editor

Open an entity, select **Entity settings**. Edit name, faction, health, damage,
speed, texture, visual scale/origin, inventory and Lua component instances.
The entity ID is read-only in the form to avoid breaking scene references.
Use **Attach component** to choose a project Lua file and an instance key. Scalar
parameters have typed controls. Add a parameter with a TOML value; edit complex
arrays/tables in the original source. Remove only detaches an instance, not the Lua file.
**Validate entity** checks the draft against the existing entity schema and
PreparedDefinition, verifies asset and component paths, and compiles saved Lua
chunks without executing them. It is not a complete runtime test.
**Apply to entity TOML** edits the tab; **Save**, then **Preview** reloads it.
If the source changed after opening the form, Apply is rejected. TOML comments
and formatting are normalized, unedited values are preserved.

The optional `[visual] animation_profile = "shooter"` copies an existing
catalog profile (clips, states, frame markers, visibility). References are resolved
against the original catalog; no alias chains. Existing per-ID catalog entries
remain the default, and PAM takes precedence over a static texture. A project must
already have a catalog and atlas. Raw PAM registration remains a catalog operation.
Both runtime and animation editor use the same resolution method.

`collider.lua` in creator_demo calls the existing Core `set_collider` API. Its
`half_width`, `half_height` and `sensor` parameters are editable in the form.
Walker now attaches this component instead of setting a hardcoded collider in
walk.lua. Default dimensions remain 20/20. No new collision mechanism is added.
