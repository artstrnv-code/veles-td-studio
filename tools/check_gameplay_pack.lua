
local persistent = {}
local queued = {}
local hits, spawns, removed, states, slows, directions = {}, {}, {}, {}, {}, {}
engine = {object_state={},scene_state={tick_hz=30}}
local function state(id) persistent[id]=persistent[id] or {}; return persistent[id] end
function engine.state_get(id,key) return state(id)[key] end
function engine.state_set(id,key,value) queued[#queued+1]=function() state(id)[key]=value end end
function engine.deal_damage_from(source,target,damage,kind) hits[#hits+1]={source,target,damage,kind} end
function engine.spawn(def,x,y) spawns[#spawns+1]={def,x,y} end
function engine.despawn(id) removed[#removed+1]=id end
function engine.set_animation_state(id,st,loop) states[#states+1]={id,st,loop} end
function engine.set_direction(id,x,y) directions[#directions+1]={id,x,y} end
function engine.apply_speed_effect(id,key,mult,seconds) slows[#slows+1]={id,key,mult,seconds} end
function engine.fire_projectile(...) error("unexpected built-in projectile") end
local function commit() for _,f in ipairs(queued) do f() end; queued={} end
local function reset()
 persistent={}; queued={}; hits={}; spawns={}; removed={}; states={}; slows={}; directions={}
 engine.object_state={}
end
local function actor(faction,x,y,damage)
 return {alive=true,faction=faction,x=x,y=y,damage=damage or 0}
end

local base = "projects/pvz_playtest/components/"
local explosive=assert(loadfile(base.."explosive.lua"))()
local status_projectile=assert(loadfile(base.."status_projectile.lua"))()
local lifetime=assert(loadfile(base.."lifetime.lua"))()
local ranged=assert(loadfile(base.."ranged_attack.lua"))()
-- Mine: no premature explosion; nearest same-lane target triggers; adjacent lane safe.
reset()
engine.object_state={[1]=actor("defenders",100,100,1800),[2]=actor("attackers",115,100),
 [3]=actor("attackers",115,164),[4]=actor("attackers",141,100),[5]=actor("defenders",105,100)}
local mine=explosive(1,{arm_seconds=12,trigger="proximity",trigger_radius=30,half_width=48,half_height=29,
 armed_state="armed",effect="mine_blast",damage_kind="explosion"})
mine.on_spawn({tick=1});commit()
mine.on_update({tick=360});commit();assert(#hits==0 and #states==0)
mine.on_update({tick=361});mine.on_update({tick=361});commit()
assert(#hits==2 and hits[1][2]==2 and hits[2][2]==4 and hits[1][3]==1800)
assert(#states==1 and states[1][2]=="armed" and #removed==1 and spawns[1][1]=="mine_blast")
-- Mine stays armed with no target; a distant target alone does not detonate.
reset()
engine.object_state={[1]=actor("defenders",100,100,1800),[2]=actor("attackers",140,100)}
mine=explosive(1,{arm_seconds=1,trigger_radius=30,half_width=48,half_height=29,armed_state="armed"})
mine.on_spawn({tick=10});commit();mine.on_update({tick=40});commit()
assert(#hits==0 and #states==1 and #removed==0)
engine.object_state[2].x=120;mine.on_update({tick=41});commit();assert(#hits==1 and #removed==1)
-- Cherry: independent of target presence, finite fuse and rectangular area.
reset()
engine.object_state={[1]=actor("defenders",100,100,1800),[8]=actor("attackers",196,196),
 [2]=actor("attackers",100,164),[3]=actor("attackers",197,100),[4]=actor("neutral",100,100)}
local cherry=explosive(1,{arm_seconds=1,trigger="timer",half_width=96,half_height=96,effect="cherry_blast"})
cherry.on_spawn({tick=1});commit();cherry.on_update({tick=30});commit();assert(#hits==0)
cherry.on_update({tick=31});commit();assert(#hits==2 and hits[1][2]==2 and hits[2][2]==8 and #removed==1)
reset();engine.object_state={[1]=actor("defenders",100,100,1800)}
cherry=explosive(1,{arm_seconds=1,trigger="timer",effect="cherry_blast"});cherry.on_spawn({tick=1});commit();cherry.on_update({tick=31});commit()
assert(#hits==0 and #removed==1 and #spawns==1)
-- Bolt: no double impact; slow and highlight refreshed; expires on miss.
reset()
engine.object_state={[1]=actor("friendly_projectiles",100,100,25),[2]=actor("attackers",112,100)}
local bolt=status_projectile(1,{effect_seconds=5,speed_multiplier=0.5,effect_key="chill",damage_kind="ice"})
bolt.on_spawn({tick=1});commit()
assert(directions[1][2]==1)
engine.object_state[1].target=2
bolt.on_update({tick=6});bolt.on_update({tick=6});commit()
assert(#hits==1 and hits[1][3]==25 and hits[1][4]=="ice")
assert(#slows==1 and slows[1][2]=="chill" and slows[1][3]==0.5 and slows[1][4]==5)
assert(state(2).visual_highlight_until==156 and #removed==1)
reset();engine.object_state={[1]=actor("friendly_projectiles",100,100,25)}
bolt=status_projectile(1,{lifetime_seconds=4});bolt.on_spawn({tick=1});commit()
bolt.on_update({tick=120});assert(#removed==0);bolt.on_update({tick=121});assert(#removed==1 and #hits==0)
-- Ranged uses the actual animation marker to spawn authored bolt.
reset();engine.object_state={[1]=actor("defenders",100,100,25),[2]=actor("attackers",200,100)}
engine.object_state[1].target=2;engine.object_state[1].animation_state="idle"
local pea=ranged(1,{projectile_definition="snow_bolt",state="attack",marker="use_action"})
pea.on_update({tick=1});commit();assert(states[1][2]=="attack" and #spawns==0)
engine.object_state[1].animation_state="attack"
pea.on_animation({name="wrong"});assert(#spawns==0)
pea.on_animation({name="use_action"});assert(#spawns==1 and spawns[1][1]=="snow_bolt")
-- Effect cleanup.
reset();local effect=lifetime(1,{seconds=0.6});effect.on_spawn({tick=1});commit()
effect.on_update({tick=18});assert(#removed==0);effect.on_update({tick=19});assert(#removed==1)
