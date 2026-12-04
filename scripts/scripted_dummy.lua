-- A factory is called once per object, not once per definition.
-- Local state belongs exclusively to the instance.
return function(object_id)
    local updates = 0
    return {
        on_spawn = function(ctx)
            assert(ctx.id == object_id)
            engine.set_faction(ctx.id, "plants")
        end,
        on_update = function(ctx)
            updates = updates + 1
            -- Each object reports its own counter through a public stat.
            engine.set_damage(ctx.id, updates)
        end,
        on_despawn = function(ctx)
            -- Instance state can be inspected or used for cleanup here.
            assert(ctx.id == object_id)
        end,
    }
end
