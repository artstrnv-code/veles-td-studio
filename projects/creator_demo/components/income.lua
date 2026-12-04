-- @param resource = "sun"
-- @param amount = 25
-- @param interval_ticks = 90
-- Produce a resource after a fixed number of simulated ticks.
return function(id, params)
    return {
        on_update = function(ctx)
            local ticks = (engine.state_get(id, "income_ticks") or 0) + 1
            if ticks >= (params.interval_ticks or 90) then
                engine.scene_credit(params.resource or "sun", params.amount or 25)
                ticks = 0
            end
            engine.state_set(id, "income_ticks", ticks)
        end
    }
end
