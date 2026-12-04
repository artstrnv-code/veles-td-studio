-- State belongs to this object and participates in the existing checkpoint API.
return function(id)
    return {
        on_update = function(ctx)
            local count = engine.state_get(id, "count") or 0
            engine.state_set(id, "count", count + 1)
        end
    }
end
