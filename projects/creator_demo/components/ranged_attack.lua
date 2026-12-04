-- @param state = "attack"
-- @param marker = "use_action"
-- @param interval_seconds = 1.0
-- @param projectile_speed = 240.0
-- @param projectile_radius = 4.0
-- @param projectile_lifetime = 4.0
-- A named PAM marker fires the projectile, not the beginning of an attack.
-- The target query and damage stat come from the Core snapshot.
return function(id, params)
    local key = params.key or "ranged_next_tick"
    local state = params.state or "attack"
    local marker = params.marker or "use_action"
    return {
        on_update = function(ctx)
            local actor = engine.object_state[id]
            if not actor or not actor.alive or not actor.target then return end
            if actor.animation_state ~= "idle" then return end
            if ctx.tick < (engine.state_get(id, key) or 0) then return end
            engine.set_animation_state(id, state, false)
            local ticks = math.ceil((params.interval_seconds or 1.0) * engine.scene_state.tick_hz)
            engine.state_set(id, key, ctx.tick + ticks)
        end,
        on_animation = function(ctx)
            local actor = engine.object_state[id]
            if ctx.name ~= marker or not actor or not actor.alive or actor.animation_state ~= state then return end
            local target = actor.target and engine.object_state[actor.target]
            if not target or not target.alive then return end
            local dx, dy = target.x - actor.x, target.y - actor.y
            if dx == 0 and dy == 0 then
                engine.deal_damage_from(id, actor.target, actor.damage or 0, params.damage_kind)
            else
                engine.fire_projectile(id, dx, dy, actor.damage or 0,
                    params.projectile_speed or 240, params.projectile_radius or 4,
                    params.projectile_lifetime or 4, params.damage_kind)
            end
        end
    }
end
