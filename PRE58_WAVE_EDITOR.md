# pre58 — Wave editor

Open a scene and click **Waves** (or the Waves tab of Scene settings).
Add/remove wave groups and spawn rows. For each group enter its absolute start
in scene seconds; for each row choose a definition ID, world X/Y, count and
interval in seconds. The form shows the last scheduled time for each row and
total scheduled objects. Existing Core scheduler compiles the data into ticks.

Example: start 5 seconds, count 3, interval 3 seconds gives spawns at 5, 8,
and 11 seconds. Times are quantized by the existing runtime, not by the editor.

Validate, Apply, Save and Preview to test the level. No new wave generator,
combat code, or timing rules were introduced. Definition suggestions list
saved Creator entities; legacy definition IDs can be typed directly.

This is a schedule form, not a graphical timeline or a procedural wave tool.
The original sunflower and sun files were not supplied; no replacement assets
have been invented. Existing pre56 gameplay and assets remain unchanged.
