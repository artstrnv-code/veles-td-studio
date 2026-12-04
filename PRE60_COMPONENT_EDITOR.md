# pre60 — Component Editor

Component source is still Lua only. The editor highlights common Lua/TOML tokens;
this is a lightweight lexer, not a language server or a full parser. Use
**Validate code** to compile a Lua text chunk without running it or parse TOML.
Entity documents additionally check the core definition and saved dependencies;
scene documents check the scene schema. Errors are shown in Console with the
parser's location where available. Preview remains the authoritative runtime test.

Optional editor hints are Lua comments containing one TOML assignment each:

```lua
-- @param amount = 25
-- @param resource = "sun"
-- @param enabled = true
return function(id, params)
    return {
        on_spawn = function(ctx)
            if params.enabled ~= false then
                engine.scene_credit(params.resource or "sun", params.amount or 25)
            end
        end
    }
end
```

Attach copies the declared defaults into the entity TOML. Existing components can
add missing defaults explicitly; current values are never replaced. These hints
do not change runtime default handling. Invalid or duplicate declarations are
reported; no Lua code runs while reading hints. The sample scripts have hints for
common parameters. Lua API opens a searchable reference of 67 registered calls;
this is a signature reference, with explanations for commonly used calls.
No extra dependency, no new editor file format, no change to checkpoint format.
