# pre68 — Field layout and independent background

Open a scene in Creator, click **Scene settings**, and select **Field layout**.

- Choose an existing PNG/JPEG from Assets or enter an external image path and click **Import background**. Imported images are copied into `assets/textures`; existing files are not overwritten.
- Set rows and columns. In **Align image to existing grid**, drag across the planting area in the image from its upper-left to lower-right corner (either direction works). The background is positioned/scaled so the selected area maps to the existing grid, preserving world geometry and wave coordinates.
- **Move / resize grid** keeps the image fixed, moves/resizes the logical grid, and computes the cell dimensions from the selected rectangle. Existing object positions, spawn positions, defeat boundaries, and component parameters are not automatically moved.
- Exact world coordinates can be edited numerically. Disable **Show grid in game** to hide guide lines without disabling placement.
- Click **Apply to scene TOML**, **Save**, then **Preview**. Changes to scene TOML are not saved before Save. Imported assets are copied immediately.

## TOML

```toml
[visual]
background = "assets/textures/modern_day.png"
show_grid = false

[visual.background_bounds]
left = -160.0
top = -80.0
width = 900.0
height = 480.0
```

Coordinates above are an example, not a measured Modern Day calibration. `[placement.layout]` remains the actual gameplay grid. Omitting the new fields preserves the old background and visible-grid behavior. The preview uses the union of the background bounds and placement grid for its camera, with the same coordinate transform for drawing and picking. Rectangular uniform grids only; no perspective-warped cells.

## Modern Day resource

A Modern Day lawn image was located at https://storage.moegirl.org.cn/moegirl/commons/1/15/PvZ2_Modern_Day_Lawn.png . Its download to the build environment failed, and it is not present in pre67. It is NOT included or claimed to be an original extracted asset in this release. Download the image in your browser (or use your own extracted lawn PNG) and import it via Field layout. For the existing `pvz_playtest` levels, use **Align image to existing grid** to preserve the 9×5 geometry. Select the actual lawn area, not the house or street. Repeat for level_02, or reuse the same visual settings in its TOML. The image may be stretched if its selected grass region has a different aspect ratio from the game grid. No remote download occurs in the application.

The two existing levels and all assets remain unchanged. Core simulation is unchanged. Four headless Rust tests have been added; Rust compilation and UI execution could not be performed in this environment (Cargo/rustc unavailable).
