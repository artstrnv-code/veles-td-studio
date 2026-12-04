# VelesTDstudio pre23.1 — Rust E0499 hotfix

## Исправлено
- `src/core.rs`: устранено одновременное заимствование `&mut local.x` и `&mut local.y` из Bevy `Mut<LocalPosition>` в `movement_tick`.
- Для `WaypointPath::advance` используются отдельные переменные `x` и `y`, после вызова значения записываются обратно в компонент. Расчёт движения и выбор маршрута не изменены.

## Проверка
- Проверена целостность ZIP и наличие изменённого вызова.
- `cargo test` и графический запуск не выполнялись: Cargo отсутствует в среде сборки.

## Windows
```powershell
cargo test
cargo run --features graphics --example zombie_pam_visual
```
