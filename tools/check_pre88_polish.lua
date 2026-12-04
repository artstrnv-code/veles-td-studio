-- Headless check of the Lua half of world targeting; native input is tested in
-- tests/pre88_polish.rs. Mock commands, never pretend to simulate ECS here.
local states,calls={},{}
local function data(id) states[id]=states[id] or {};return states[id] end
engine={object_state={[1]={alive=true,x=96,y=96,animation_state='idle'}},scene_state={tick_hz=30}}
function engine.state_get(id,k) return data(id)[k] end
function engine.state_set(id,k,v) data(id)[k]=v end
for _,n in ipairs({'spawn','interaction_configure','set_animation_state'}) do
    engine[n]=function(...) calls[#calls+1]={n,...} end
end
local launcher=assert(loadfile('projects/pvz_playtest/components/manual_launcher.lua'))()
local actor=launcher(1,{target_mode='world',projectile='rocket',flight_height=180})
actor.on_spawn({tick=0})
assert(data(1).pointer_target_mode=='world')
actor.on_interaction({tick=1,key='aim',accepted=true})
assert(data(0).pointer_aim==1)
-- A point outside the grid; row/column may be absent.
local x,y=611.25,147.75
data(1).pointer_target={x=x,y=y}
actor.on_interaction({tick=2,key='aim_target',accepted=true})
actor.on_animation({tick=26,name='banana_launch'})
actor.on_animation({tick=27,name='banana_launch'})
local count=0
for _,c in ipairs(calls) do
    if c[1]=='spawn' then
        count=count+1;assert(c[2]=='rocket' and c[3]==x and c[4]==y-180)
    end
end
assert(count==1 and data(0).pointer_aim==nil)
local legacy=launcher(2,{projectile='rocket'})
legacy.on_spawn({tick=0});assert(data(2).pointer_target_mode=='grid')
print('pre88: exact fractional target, one rocket, and default grid mode passed')
