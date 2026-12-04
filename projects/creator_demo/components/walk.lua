-- @param x = -1.0
-- @param y = 0.0
-- Direction is configured through Core. Attach collider.lua for a hitbox.
return function(id, params)
    return {
        on_spawn = function(ctx)
            engine.set_direction(id, params.x or -1, params.y or 0)
        end
    }
end
