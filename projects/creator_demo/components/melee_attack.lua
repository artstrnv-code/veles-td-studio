-- @param state = "attack"
-- @param marker = "bite"
-- @param walk_state = "walk"
-- @param dx = -1.0
-- @param dy = 0.0
-- Stop movement near a valid target, play the attack loop and apply damage
-- only when an authored marker is crossed. Resume movement when no target remains.
return function(id, params)
    local attack = params.state or "attack"
    local walk = params.walk_state or "walk"
    return {
        on_update = function(ctx)
            local actor = engine.object_state[id]
            if not actor or not actor.alive or not actor.animation_state then return end
            if actor.target and actor.animation_state ~= attack then
                engine.set_direction(id, 0, 0)
                engine.set_animation_state(id, attack, true)
            elseif not actor.target and actor.animation_state == attack then
                engine.set_direction(id, params.dx or -1, params.dy or 0)
                engine.set_animation_state(id, walk, true)
            end
        end,
        on_animation = function(ctx)
            local actor = engine.object_state[id]
            if ctx.name ~= (params.marker or "bite") or not actor or not actor.alive or actor.animation_state ~= attack then return end
            local target = actor.target and engine.object_state[actor.target]
            if target and target.alive then
                engine.deal_damage_from(id, actor.target, actor.damage or 0, params.damage_kind)
            end
        end
    }
end
