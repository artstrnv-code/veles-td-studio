-- Reusable AABB; dimensions are half extents in world units.
-- @param half_width = 20.0
-- @param half_height = 20.0
-- @param sensor = false
return function(id, params)
    return {
        on_spawn = function(ctx)
            engine.set_collider(id, params.half_width or 20, params.half_height or 20, params.sensor or false)
        end
    }
end
