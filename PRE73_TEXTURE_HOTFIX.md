# pre73 texture upload hotfix

All Creator views now share the bounded texture loader. It reads egui's active max_texture_side and resizes only the GPU upload when necessary. PAM UVs use the original atlas dimensions. Original textures, atlas metadata, scene coordinates, Lua and simulation are unchanged. Also fixes explicit f32 Stroke width warnings in the affected views.

Rust compilation and Windows graphical startup have not been tested in the packaging environment.
