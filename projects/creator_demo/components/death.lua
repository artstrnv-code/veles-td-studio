-- Optional terminal state. Without a death clip, remove immediately.
-- The persistent flag prevents a completion signal from the previous action
-- (possibly delivered in the same tick as death) from removing the new clip.
return function(id, params)
    local key = params.key or "death_started"
    return {
        on_death = function(ctx)
            local actor = engine.object_state[id]
            if not actor then return end
            if params.state and actor.animation_state then
                engine.set_animation_state(id, params.state, false)
                engine.state_set(id, key, true)
            else
                engine.despawn(id)
            end
        end,
        on_animation = function(ctx)
            local actor = engine.object_state[id]
            if ctx.name == "__finished" and actor and not actor.alive
                and actor.animation_state == params.state and engine.state_get(id, key) then
                engine.despawn(id)
            end
        end
    }
end
