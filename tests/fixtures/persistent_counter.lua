-- Pure behavior factory. All persistent mutable data belongs to the Game.
return function(id)
    return {
        on_spawn = function(ctx)
            engine.state_set(id, 'spawned', true)
        end,
        on_update = function(ctx)
            local count = engine.state_get(id, 'count') or 0
            engine.state_set(id, 'count', count + 1)
        end
    }
end
