-- @param key = "ticks"
-- @param increment = 1
-- Reusable counter. Each object keeps its own state in Core.
return function(id, params)
    return {
        on_update = function(ctx)
            local key = params.key or "ticks"
            local count = engine.state_get(id, key) or 0
            engine.state_set(id, key, count + (params.increment or 1))
        end
    }
end
