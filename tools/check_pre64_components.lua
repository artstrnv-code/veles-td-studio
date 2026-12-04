local base = 'projects/pvz_playtest/components/'
local calls = {}; local state = {}; local function record(name, ...) calls[#calls+1] = {name,...} end
engine = {
  object_state = {}, scene_state = {resources = {sun = {amount=300,capacity=9999}}},
  state_get=function(id,k) return state[id] and state[id][k] end,
  state_set=function(id,k,v) state[id]=state[id] or {}; state[id][k]=v end,
  spawn=function(...) record('spawn',...) end,
  interaction_configure=function(...) record('interaction_configure',...) end,
  scene_credit=function(...) record('scene_credit',...) end,
  despawn=function(...) record('despawn',...) end,
  set_direction=function(...) record('set_direction',...) end,
  deal_damage=function(...) record('deal_damage',...) end,
}
engine.object_state[1]={alive=true,x=32,y=32}
local producer=assert(loadfile(base..'produce_object.lua'))()(1,{interval_ticks=3})
producer.on_update({tick=1}); producer.on_update({tick=2}); assert(#calls==0)
producer.on_update({tick=3}); assert(#calls==1 and calls[1][1]=='spawn' and calls[1][2]=='sun' and calls[1][3]==48 and calls[1][4]==16)
calls={}; engine.object_state[2]={alive=true,x=48,y=16}
local sun=assert(loadfile(base..'collect_resource.lua'))()(2,{lifetime_ticks=3})
sun.on_spawn({tick=3}); assert(calls[1][1]=='interaction_configure')
sun.on_interaction({tick=4,key='click',accepted=false}); assert(#calls==1)
sun.on_interaction({tick=4,key='click',accepted=true}); sun.on_interaction({tick=4,key='click',accepted=true}); sun.on_update({tick=6}); assert(#calls==3 and calls[2][1]=='scene_credit' and calls[2][3]==25 and calls[3][1]=='despawn')
calls={}; local expiry=assert(loadfile(base..'collect_resource.lua'))()(2,{lifetime_ticks=3}); expiry.on_spawn({tick=3}); expiry.on_update({tick=6}); assert(#calls==2 and calls[2][1]=='despawn')
calls={}; state={}; engine.object_state={ [3]={alive=true,x=12,y=32,damage=1000000,faction='neutral'}, [4]={alive=true,x=100,y=32,faction='attackers'}, [5]={alive=true,x=15,y=96,faction='attackers'}, [6]={alive=true,x=15,y=32,faction='defenders'} }
local mower=assert(loadfile(base..'lane_sweeper.lua'))()(3,{})
mower.on_spawn({}); assert(calls[1][1]=='set_direction' and calls[1][3]==0)
mower.on_update({}); assert(#calls==1)
engine.object_state[4].x=35; mower.on_update({}); assert(#calls==3 and calls[2][1]=='set_direction' and calls[2][3]==1 and calls[3][1]=='deal_damage' and calls[3][2]==4)
engine.object_state[3].x=601; mower.on_update({}); assert(calls[#calls][1]=='despawn')
print('Lua mocked API checks: production, accepted/rejected/double click, expiry, mower trigger and lane isolation passed')
