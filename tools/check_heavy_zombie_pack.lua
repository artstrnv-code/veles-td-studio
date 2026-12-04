-- Tests for the authored action state machines; no ECS simulation.
local states, calls = {}, {}
local grid={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,objects={},layers={structures={blocked={}}}}
engine={object_state={},scene_state={tick_hz=30,placement=grid,resources={plant_food={amount=1}}}}
local function state(id) states[id]=states[id] or {};return states[id] end
function engine.state_get(id,key)return state(id)[key]end
function engine.state_set(id,key,value)state(id)[key]=value end
for _,n in ipairs({'set_direction','spawn','despawn','set_animation_state','set_sprite_visible','set_path','clear_path','deal_damage','deal_damage_from','interaction_configure','scene_spend','apply_speed_effect','remove_speed_effect'}) do
    engine[n]=function(...)calls[#calls+1]={n,...} end
end
local function count(name)
    local n=0;for _,c in ipairs(calls) do if c[1]==name then n=n+1 end end;return n
end
local function last(name)for i=#calls,1,-1 do if calls[i][1]==name then return calls[i] end end end
local function obj(f,x,y,h,m,d)return {alive=true,faction=f,x=x,y=y,health=h,max_health=m,damage=d or 0,animation_state="walk"}end
local function load(name)return assert(loadfile("projects/pvz_playtest/components/"..name..".lua"))()end
local function reset()
    calls={};states={};engine.object_state={};grid.objects={}
    engine.scene_state._push_claims=nil;engine.scene_state._plant_food_reserved=nil
end
local heavy,obstacle,flight,spike=load("heavy_zombie"),load("pushable_obstacle"),load("imp_landing"),load("spikerock")
reset();engine.object_state={[1]=obj("attackers",400,32,3600,3600,1500),[2]=obj("defenders",365,32,100,100)}
local a=heavy(1,{smash=true,reach=48});a.on_spawn({tick=0});a.on_update({tick=1})
assert(last("set_animation_state")[3]=="attack" and count("deal_damage_from")==0)
engine.object_state[1].animation_state="attack";a.on_animation({name="smash_left",tick=40});a.on_animation({name="smash_left",tick=41})
assert(count("deal_damage_from")==1 and last("deal_damage_from")[4]==1500)
a.on_animation({name="__finished",tick=90})
engine.object_state[1].health=1700;a.on_update({tick=91})
assert(last("set_animation_state")[3]=="throw")
engine.object_state[1].animation_state="throw";a.on_animation({name="cannon_fire",tick=120});a.on_animation({name="cannon_fire",tick=121})
assert(count("spawn")==1 and last("spawn")[2]=="imp_flight" and last("spawn")[3]==160)
a.on_animation({name="__finished",tick=140});a.on_update({tick=141});assert(last("set_animation_state")[3]~="throw")
-- Ground spikes require three giant strikes, not ordinary zombie targeting.
reset();engine.object_state={[1]=obj("attackers",400,32,3600,3600,1500),[2]=obj("ground_hazards",365,32,300,300)}
a=heavy(1,{smash=true,reach=48});a.on_spawn({tick=0});a.on_update({tick=1})
engine.object_state[1].animation_state="attack";a.on_animation({name="smash_left",tick=40});assert(count("deal_damage")==1 and last("deal_damage")[3]>100 and last("deal_damage")[3]<101)
-- An owned cabinet is pushed only at its PAM marker.
reset();engine.object_state={[1]=obj("attackers",500,32,490,490,25),[2]=obj("attackers",458,32,1100,1100)}
a=heavy(1,{obstacle="arcade_cabinet"});a.on_spawn({tick=0});assert(last("spawn")[2]=="arcade_cabinet")
local b=obstacle(2,{kind="arcade_cabinet",active=true,spawn="eightbit_zombie",spawn_interval=8,max_spawns=1});b.on_spawn({tick=0});b.on_update({tick=1});assert(state(2).push_owner==1)
a.on_update({tick=2});assert(last("set_animation_state")[3]=="push" and count("set_path")==0)
engine.object_state[1].animation_state="push";a.on_animation({name="use_action",tick=61});assert(state(2).push_destination==394 and count("set_path")==1)
engine.object_state[3]=obj("defenders",448,32,100,100);b.on_update({tick=62});assert(count("deal_damage_from")==1)
b.on_update({tick=240});b.on_update({tick=480});assert(last("spawn")[2]=="eightbit_zombie" and count("spawn")==2)
-- Medusa petrifies hostile hypnotized zombies, never ordinary plants.
reset();engine.object_state={[1]=obj("attackers",300,32,750,750),[2]=obj("hypnotized",240,32,100,100),[3]=obj("defenders",280,32,100,100)}
a=heavy(1,{petrify=true});a.on_spawn({tick=0});a.on_update({tick=1});assert(last("set_animation_state")[3]=="petrify")
engine.object_state[1].animation_state="petrify";a.on_animation({name="use_action",tick=7});a.on_animation({name="use_action",tick=8})
assert(count("despawn")==1 and last("despawn")[2]==2 and count("spawn")==2)
-- Landing produces one normal Imp.
reset();engine.object_state[1]=obj("attackers",160,-88,190,190)
local f=flight(1,{});f.on_spawn({tick=0});f.on_update({tick=44});assert(count("spawn")==0)
f.on_update({tick=45});f.on_update({tick=46});assert(count("spawn")==1 and last("spawn")[2]=="tutorial_imp" and last("spawn")[4]==32)
-- Spike contact and food, including reservation shared with existing food code.
reset();engine.object_state={[1]=obj("ground_hazards",160,32,300,300,20),[2]=obj("attackers",180,32,190,190),[3]=obj("attackers",180,96,190,190)}
engine.object_state[1].animation_state="idle";grid.objects[1]={row=0,column=2,layer="structures"}
local c=spike(1,{});c.on_spawn();c.on_update({tick=1});assert(count("deal_damage_from")==1 and last("deal_damage_from")[3]==2)
c.on_interaction({key="plant_food",accepted=true,tick=2});c.on_interaction({key="plant_food",accepted=true,tick=2})
assert(count("scene_spend")==1 and count("set_path")==1 and state(1).plant_food_active)
c.on_update({tick=122});assert(state(1).plant_food_active==nil and count("clear_path")==1)
print("Heavy Zombie Pack: smash, single Imp throw, obstacle push, spawning, petrification, landing, contact damage and food passed")
