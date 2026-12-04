-- VelesTDstudio: generic target filter for a linear-defense turret.
-- Only candidate snapshots are exposed to scripts, never raw ECS entities.
function prefer_near_target(candidate)
    return candidate.x < 60.0
end

-- The demo creates the turret first, making its ObjectId equal to 1.
-- Binding is queued and applied before the simulation tick.
engine.set_target_predicate(1, "prefer_near_target")
