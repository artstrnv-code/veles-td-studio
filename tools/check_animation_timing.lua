-- Deferred mock: the real producer waits for its PAM event, not elapsed time.
local base = 'projects/pvz_playtest/components/'
local factory = assert(loadfile(base .. 'produce_object.lua'))()
local state, queue, spawns, animations = {}, {}, {}, {}
engine = {
    object_state = {[1] = {alive=true, x=100, y=100, animation_state='idle'}},
    scene_state = {tick_hz=30},
    state_get = function(_, key) return state[key] end,
    state_set = function(_, key, value) queue[#queue+1] = function() state[key]=value end end,
    set_animation_state = function(_, name, looping)
        animations[#animations+1] = name
        queue[#queue+1] = function() engine.object_state[1].animation_state=name end
    end,
    spawn = function(...) spawns[#spawns+1] = {...} end,
}
local function commit() for _,f in ipairs(queue) do f() end; queue={} end
local function update(p,t) p.on_update({tick=t}); commit() end
local function signal(p,t,name) p.on_animation({tick=t,name=name}); commit() end
local p = factory(1, {interval_ticks=3, animation_state='produce', marker='use_action', count=2, spacing=32, offset_x=0})
update(p,1); update(p,2); update(p,3)
assert(#animations==1 and #spawns==0)
update(p,4); signal(p,5,'unrelated'); assert(#spawns==0)
-- Same dispatch may contain more than one marker; only one batch of suns is produced.
p.on_animation({tick=6,name='use_action'}); p.on_animation({tick=6,name='use_action'}); commit()
assert(#spawns==2 and spawns[1][2]==84 and spawns[2][2]==116)
-- An interrupted clip cannot release the delayed resource during Plant Food.
engine.object_state[1].animation_state='idle'; update(p,7); update(p,8); update(p,9)
assert(#animations==2)
state.plant_food_active=true; signal(p,10,'use_action'); assert(#spawns==2)
state.plant_food_active=nil; engine.object_state[1].animation_state='idle'
update(p,11); update(p,12); update(p,13); assert(#animations==3)
engine.object_state[1].alive=false; signal(p,14,'use_action'); assert(#spawns==2)
print('PAM producer: marker timing, duplicate suppression, Plant Food interruption and death passed')
