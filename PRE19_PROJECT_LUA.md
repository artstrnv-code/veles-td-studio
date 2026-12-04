# VelesTDstudio / PvZ2 client pre19 — Project-aware Lua Loader

## Delivered

* `Definition.script` is an optional relative Lua file inside the project root.
* `LuaRuntime::load_project_definition(game, project_root, definition_path)` reads a TOML object and preloads its Lua behavior factory. The definition is registered only after the factory evaluates successfully.
* `LuaRuntime::register_project_script(definition_id, project_root, script_path)` supports definitions registered by another loader.
* On a `Spawned` event, `Game::dispatch_script_events` / `step_scripted` resolves the object's authored definition and calls the registered Lua factory, once per spawned instance. This allows isolated state per entity. Explicit manual `engine.bind_behavior` takes priority over the default factory.
* `on_spawn`, `on_update`, `on_despawn` remain part of the existing fixed-tick lifecycle and command-queue API.
* Project paths are canonicalized, must be relative without `..`, must point to regular files inside the project root, and files larger than 1 MiB are rejected. This protects project file loading against traversal; it is **not** a full Lua script sandbox.

## Example object

`content/examples/scripted_dummy.toml`:

```toml
id = "demo:scripted_dummy"
script = "scripts/scripted_dummy.lua"
[stats]
hp = 120.0
```

`scripts/scripted_dummy.lua`:

```lua
return function(object_id)
    local count = 0
    return {
        on_spawn = function(ctx) assert(ctx.id == object_id) end,
        on_update = function(ctx)
            count = count + 1
            engine.set_damage(ctx.id, count)
        end,
        on_despawn = function(ctx) end,
    }
end
```

Game setup:

```rust
let lua = LuaRuntime::new()?;
lua.load_project_definition(&mut game, project_root, Path::new("content/examples/scripted_dummy.toml"))?;
let id = game.spawn("demo:scripted_dummy", position)?;
game.step_scripted(&lua)?;
```

**Lifecycle caveat:** objects created by normal spawning are attached at the next script event dispatch, not in `Game::spawn` itself. This intentionally avoids executing Lua while the ECS is being mutated. The first `on_update` may share the dispatch with `on_spawn`.

## Validation

```powershell
cargo test --test lua_project_loader
cargo run --example lua_project_demo
cargo test
```

The source archive is not a compiled binary. Full Cargo validation must be executed in an environment with a Rust toolchain and dependencies. This release does not yet implement dependency graphs, script hot reload, or per-mod sandbox permissions.
