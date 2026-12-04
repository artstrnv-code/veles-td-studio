-- Pure Lua checks for the authored gameplay. Commands are captured, not simulated by ECS.
local states,calls={},{}
local g={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,objects={},layers={structures={blocked={}}}}
engine={object_state={},scene_state={tick_hz=30,placement=g,resources={plant_food={amount=2}}}}
local function data(id) states[id]=states[id] or {};return states[id] end
function engine.state_get(id,k)return data(id)[k]end
function engine.state_set(id,k,v)data(id)[k]=v end
for _,n in ipairs({'spawn','despawn','adjust_health','set_animation_state','interaction_configure','scene_credit','scene_spend','interact','placement_place','placement_remove','set_path','set_direction','deal_damage_from','apply_speed_effect','remove_speed_effect','clear_path','set_faction','configure_targeting'}) do engine[n]=function(...)calls[#calls+1]={n,...}end end
local function load(n)return assert(loadfile('projects/pvz_playtest/components/'..n..'.lua'))()end
local function count(k)local n=0;for _,v in ipairs(calls)do if v[1]==k then n=n+1 end end;return n end
local function last(k)for i=#calls,1,-1 do if calls[i][1]==k then return calls[i]end end end
local function obj(f,x,y,h,d)return {alive=true,faction=f,x=x,y=y,health=h or 100,max_health=300,damage=d or 25,animation_state='idle'}end
local function place(id,r,c)g.objects[id]={row=r,column=c,layer='structures',width=1,height=1}end
local function reset()states={};calls={};g.objects={};engine.object_state={};engine.scene_state._revive_reserved=nil;engine.scene_state._plant_food_reserved=nil end
local record,support,launcher,impact,cran,mint=load('revival_record'),load('support_plant'),load('manual_launcher'),load('targeted_impact'),load('cranberry'),load('power_mint')
-- Only actual death records a planted object, then a carrot consumes that record once.
reset();engine.object_state[1]=obj('defenders',96,32);place(1,0,1)
local r=record(1,{definition='peashooter'});r.on_spawn();assert(data(0).cell_marker_0_1==nil);g.objects[1]=nil;r.on_death();assert(data(0).cell_marker_0_1=='peashooter')
engine.object_state[2]=obj('defenders',96,32);place(2,0,1);local c=support(2,{mode='carrot',fraction=.5});c.on_spawn({tick=1});c.on_animation({tick=47,name='use_action'});c.on_animation({tick=48,name='use_action'});assert(count('spawn')==1 and last('spawn')[2]=='peashooter' and data(0).cell_marker_0_1==nil and data(0).revive_request_0_1.fraction==.5)
g.objects[2]=nil;engine.object_state[3]=obj('defenders',96,32,300);r=record(3,{definition='peashooter'});r.on_spawn();assert(last('placement_place')[2]==3 and last('adjust_health')[3]==-150 and data(0).revive_request_0_1==nil)
-- Invalid scripted carrot is refunded; inventory host rejects before placement.
reset();engine.object_state[1]=obj('defenders',32,32);place(1,0,0);c=support(1,{mode='carrot',cost=100});c.on_spawn({tick=0});assert(last('scene_credit')[3]==100 and count('spawn')==0)
-- Lemonaid heals the selected damaged ally only at its animation event.
reset();engine.object_state={[1]=obj('defenders',32,32,300),[2]=obj('defenders',96,32,50),[3]=obj('defenders',96,96,10)};place(1,0,0);place(2,0,1);place(3,1,1);data(2).revivable=true;data(3).revivable=true
local l=support(1,{mode='healer',food_chance=0});l.on_spawn({tick=0});l.on_update({tick=1});assert(last('set_animation_state')[3]=='heal' and count('adjust_health')==0);engine.object_state[1].animation_state='heal';l.on_animation({tick=20,name='use_action'});l.on_animation({tick=21,name='use_action'});assert(count('adjust_health')==1 and last('adjust_health')[2]==2 and last('adjust_health')[3]==100)
-- Manual aim consumes one ready charge and launches a single rocket at the selected cell.
reset();engine.object_state[1]=obj('defenders',32,32,300);local b=launcher(1,{projectile='rocket',mint_projectile='mint_rocket'});b.on_spawn({tick=0});b.on_interaction({tick=1,key='aim',accepted=true});assert(data(0).pointer_aim==1);data(1).pointer_target={x=288,y=160};b.on_interaction({tick=2,key='aim_target',accepted=true});b.on_interaction({tick=2,key='aim_target',accepted=true});assert(data(0).pointer_aim==nil and count('spawn')==0);b.on_animation({tick=26,name='banana_launch'});b.on_animation({tick=27,name='banana_launch'});assert(count('spawn')==1 and last('spawn')[3]==288 and last('spawn')[4]==-20);b.on_update({tick=626});b.on_interaction({tick=627,key='aim',accepted=true});assert(data(0).pointer_aim==1)
-- Plant Food bypasses reload, but costs one charge for four rockets.
b.on_interaction({tick=628,key='plant_food',accepted=true});b.on_interaction({tick=628,key='plant_food',accepted=true});for i=1,4 do b.on_animation({tick=628+i*7,name='banana_food_launch'})end;b.on_update({tick=712});assert(count('scene_spend')==1 and count('spawn')==5)
-- One impact damages only targets in the configured area.
reset();engine.object_state={[1]=obj('friendly_projectiles',288,-20,1,1200),[2]=obj('attackers',288,160),[3]=obj('attackers',500,32)};local p=impact(1,{effect='blast'});p.on_spawn({tick=0});p.on_update({tick=19});assert(count('deal_damage_from')==0);p.on_update({tick=20});p.on_update({tick=21});assert(count('deal_damage_from')==1 and last('deal_damage_from')[3]==2 and last('spawn')[2]=='blast')
-- Rolling cranberry leaves slowing goo on a kill, then goo pulses independently.
reset();engine.object_state={[1]=obj('friendly_projectiles',32,32,1,65),[2]=obj('attackers',50,32)};local j=cran(1,{mode='projectile',goo='goo'});j.on_spawn({tick=0});engine.object_state[1].x=48;j.on_update({tick=1});assert(count('deal_damage_from')==1);engine.object_state[2].alive=false;j.on_update({tick=2});assert(last('spawn')[2]=='goo');engine.object_state[3]=obj('attackers',50,32);engine.object_state[4]=obj('ground_hazards',50,32,1,20);local goo=cran(4,{mode='goo'});goo.on_spawn({tick=3});goo.on_update({tick=3});assert(last('apply_speed_effect')[2]==3 and last('apply_speed_effect')[4]==.7)
-- Contain-mint stuns, Enchant-mint changes allegiance instead of respawning targets.
reset();engine.object_state={[1]=obj('defenders',32,32),[2]=obj('attackers',128,32),[3]=obj('attackers',192,96)};place(1,0,0);local m=mint(1,{family='Containmint',mode='stun',duration_seconds=10});m.on_spawn({tick=0});m.on_update({tick=1});assert(data(2).impact_request.stun==4 and data(3).impact_request.stun==4)
m=mint(1,{family='Enchantmint',mode='hypnotize',duration_seconds=11});m.on_spawn({tick=0});m.on_update({tick=1});assert(count('adjust_health')==2 and count('configure_targeting')==2 and data(2).hypnotized and data(3).hypnotized)
print('Utility Pack: grave records, healing, manual targeting, rocket impact, goo, and mints passed')
