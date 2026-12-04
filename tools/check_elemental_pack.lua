-- Pure Lua 5.4 regression tests. The mock captures deferred engine commands.
local states, calls = {}, {}
engine={object_state={},scene_state={tick_hz=30,placement={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,objects={}},resources={plant_food={amount=1}}}}
local function data(id) states[id]=states[id] or {};return states[id] end
local function log(k,...) calls[#calls+1]={k,...} end
function engine.state_get(id,k)return data(id)[k] end
function engine.state_set(id,k,v)data(id)[k]=v end
for _,n in ipairs({'spawn','despawn','set_direction','set_animation_state','interaction_configure','scene_spend','deal_damage_from','remove_speed_effect','apply_speed_effect','set_path','clear_path','placement_remove','set_faction'}) do engine[n]=function(...)log(n,...)end end
local function load(n)return assert(loadfile('projects/pvz_playtest/components/'..n..'.lua'))()end
local function count(k)local n=0;for _,v in ipairs(calls)do if v[1]==k then n=n+1 end end;return n end
local function last(k)for i=#calls,1,-1 do if calls[i][1]==k then return calls[i]end end end
local function object(f,x,y,h,d)return {alive=true,faction=f,x=x,y=y,health=h or 100,damage=d or 25,animation_state='idle'}end
local function reset()states={};calls={};engine.object_state={};engine.scene_state._plant_food_reserved=nil;engine.scene_state.placement.objects={}end
local projectile,attack,torch,cloud,mint=load('elemental_projectile'),load('elemental_attack'),load('torchwood'),load('homing_cloud'),load('power_mint')
-- Torchwood conversion happens at crossing, including high-speed traversal.
for _,blue in ipairs({false,true}) do
 reset();engine.object_state={[1]=object('friendly_projectiles',10,32),[2]=object('defenders',40,32),[3]=object('attackers',100,32)}
 data(2).torch_active=true;data(2).torch_blue=blue
 local p=projectile(1,{convert='fire',blue_convert='blue'});p.on_spawn({tick=0});engine.object_state[1].x=60;p.on_update({tick=1});p.on_update({tick=2})
 assert(count('spawn')==1 and last('spawn')[2]==(blue and 'blue' or 'fire') and count('despawn')==1 and count('deal_damage_from')==0)
end
-- Fire thaws, hits once, and ignores enemies in other lanes.
reset();engine.object_state={[1]=object('friendly_projectiles',10,32,1,40),[2]=object('attackers',40,32),[3]=object('attackers',45,96)}
local p=projectile(1,{kind='fire'});p.on_spawn({tick=0});engine.object_state[1].x=60;p.on_update({tick=1});p.on_update({tick=2});assert(count('deal_damage_from')==1 and last('deal_damage_from')[3]==2 and last('deal_damage_from')[4]==40 and count('remove_speed_effect')==2)
-- Electric projectile pierces and splits only once, with six sub-orbs.
reset();engine.object_state={[1]=object('friendly_projectiles',10,96,1,350),[2]=object('attackers',30,96),[3]=object('attackers',60,96)}
p=projectile(1,{kind='electric',pierce=true,split_projectile='sub',split_count=6});p.on_spawn({tick=0});engine.object_state[1].x=65;p.on_update({tick=1});p.on_update({tick=2});assert(count('deal_damage_from')==2 and count('spawn')==6 and count('despawn')==0)
-- Lightning Reed starts the animation without early damage; chain reaches an adjacent row.
reset();engine.object_state={[1]=object('defenders',10,96,300,10),[2]=object('attackers',40,96),[3]=object('attackers',60,32),[4]=object('attackers',500,288)}
local a=attack(1,{mode='chain',targets=4,chain_range=2});a.on_spawn({tick=0});a.on_update({tick=1});assert(count('deal_damage_from')==0 and last('set_animation_state')[3]=='attack')
engine.object_state[1].animation_state='attack';a.on_animation({tick=5,name='use_action'});a.on_animation({tick=5,name='use_action'});assert(count('deal_damage_from')==2)
-- Plant Food volley is paid once, then launched on the PAM event in three spaced shots.
reset();engine.object_state={[1]=object('defenders',10,96)};engine.scene_state.placement.objects[1]={row=1,column=0};a=attack(1,{mode='projectile',projectile='bolt',food_projectile='charged',food_count=3,food_spacing=.2,food_duration=3});a.on_spawn({tick=0});a.on_interaction({tick=1,key='plant_food',accepted=true});a.on_interaction({tick=1,key='plant_food',accepted=true});assert(count('scene_spend')==1 and count('spawn')==0)
engine.object_state[1].animation_state='plant_food';a.on_animation({tick=30,name='use_action'});assert(count('spawn')==1);a.on_update({tick=35});assert(count('spawn')==1);a.on_update({tick=36});a.on_update({tick=42});assert(count('spawn')==3 and last('spawn')[2]=='charged')
-- Torchwood keeps the blue state and refuses additional charges.
reset();engine.object_state={[1]=object('defenders',32,32,2000,10)};engine.scene_state.placement.objects[1]={row=0,column=0};local t=torch(1,{});t.on_spawn();t.on_interaction({tick=1,key='plant_food',accepted=true});t.on_interaction({tick=2,key='plant_food',accepted=true});assert(data(1).torch_active and data(1).torch_blue and count('scene_spend')==1);t.on_update({tick=3});assert(last('set_animation_state')[3]=='blue')
-- Moving cloud uses existing paths, waits for contact, then terminates once.
reset();engine.object_state={[1]=object('friendly_projectiles',32,32,1,5000),[2]=object('attackers',150,32),[3]=object('attackers',240,32,600)};local c=cloud(1,{strongest=true,max_hits=1,lifetime=5,windup=.1,outro=.5});c.on_spawn({tick=0});c.on_update({tick=1});assert(last('set_path')[3][1][1]==240 and count('deal_damage_from')==0);engine.object_state[1].x=235;c.on_update({tick=5});c.on_update({tick=6});assert(count('deal_damage_from')==1 and last('deal_damage_from')[3]==3);c.on_update({tick=20});assert(count('despawn')==1)
-- Fire mint affects only its three rows; expiration clears the family source.
reset();engine.object_state={[1]=object('defenders',32,96),[2]=object('attackers',128,32),[3]=object('attackers',128,224)};engine.scene_state.placement.objects[1]={row=1,column=0};local m=mint(1,{family='Peppermint',mode='fire',duration_seconds=1,action_count=2,action_interval=.49,fire_damage=100});m.on_spawn({tick=0});m.on_update({tick=1});assert(data(1).mint_source_family=='Peppermint' and count('deal_damage_from')==1 and last('deal_damage_from')[3]==2);m.on_update({tick=16});assert(count('deal_damage_from')==2);m.on_update({tick=31});assert(data(1).mint_source_until==0)
print('Elemental Pack: projectile conversion, fire/ice, piercing, chains, food, cloud pursuit and mint timing passed')
