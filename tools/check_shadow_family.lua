-- Deferred command mock: checks Lua behavior independently of the Rust host.
local state, calls, queued = {}, {}, {}
engine = {}
local function data(id) state[id]=state[id] or {};return state[id] end
local function log(k,...) calls[#calls+1]={k,...} end
local function events(k) local out={};for _,v in ipairs(calls) do if v[1]==k then out[#out+1]=v end end;return out end
function engine.state_get(id,k) return data(id)[k] end
function engine.state_set(id,k,v) queued[#queued+1]=function() data(id)[k]=v end end
function engine.scene_spend(k,n) log('spend',k,n);queued[#queued+1]=function() local r=engine.scene_state.resources[k];assert(r.amount>=n);r.amount=r.amount-n end end
for _,k in ipairs({'spawn','interaction_configure','set_animation_state','set_sprite_visible','equip_armor','deal_damage_from','apply_periodic_damage','apply_speed_effect','set_path','set_direction','despawn'}) do engine[k]=function(...)log(k,...) end end
local function commit() for _,f in ipairs(queued) do f() end;queued={};engine.scene_state._plant_food_reserved=nil;engine.scene_state._poison_spread=nil end
local function reset() state,calls,queued={},{},{};engine.object_state={};engine.scene_state={tick_hz=30,resources={plant_food={amount=1,capacity=5}},placement={columns=9,rows=5,left=0,top=0,cell_width=64,cell_height=64,objects={}}} end
local function put(id,x,y,faction,placed)
 engine.object_state[id]={alive=true,x=x,y=y,faction=faction,health=100,damage=30,animation_state='idle'}
 if placed then engine.scene_state.placement.objects[id]={column=math.floor(x/64),row=math.floor(y/64)} end
end
local function load(name)return assert(loadfile('projects/pvz_playtest/components/'..name..'.lua'))() end
local aura,attack,projectile,contagion,armor=load('aura_member'),load('family_attack'),load('shadow_projectile'),load('contagion'),load('armor_effect')
local function tick(a,t) a.on_update({tick=t});commit() end
local function marker(a,t) a.on_animation({tick=t,name='use_action'});commit() end
local function food(a,t) a.on_interaction({tick=t,key='plant_food',accepted=true}) end
-- Two nearby sources, a diagonal member and a non-member. Aura is removed on death.
reset();put(1,96,96,'defenders',true);put(2,160,160,'defenders',true);put(3,224,160,'defenders',true);put(4,160,96,'defenders',true)
local a,b,c=aura(1,{source=true}),aura(2,{normal_layers={'normal'},powered_layers={'dark'}}),aura(3,{source=true});a.on_spawn();b.on_spawn();c.on_spawn();commit();tick(b,1);assert(data(2).aura_sources==2 and data(2).aura_neighbors==2);engine.object_state[1].alive=false;tick(b,2);assert(data(2).aura_sources==1);engine.object_state[3].alive=false;tick(b,3);assert(data(2).aura_sources==0)
-- Sun scales with adjacent family, capped at four; one shared charge per batch.
reset();put(1,96,96,'defenders',true);put(2,160,96,'defenders',true);data(1).aura_neighbors=7;a=attack(1,{mode='moon'});b=attack(2,{mode='night'});a.on_spawn({tick=0});b.on_spawn({tick=0});tick(a,2);marker(a,30);assert(#events('spawn')==4);food(a,40);food(b,40);commit();assert(#events('spend')==1);marker(a,41);assert(#events('spawn')==9 and #events('equip_armor')==1);marker(a,42);assert(#events('spawn')==9)
-- Nightshade uses leaves; no ordinary melee attack against distant targets.
reset();put(1,96,96,'defenders',true);put(2,125,96,'attackers');a=attack(1,{mode='night',interval_seconds=0.1});a.on_spawn({tick=0});tick(a,1);marker(a,2);assert(data(1).shadow_leaves==2 and #events('deal_damage_from')==1);data(1).aura_sources=1;engine.object_state[2].x=300;tick(a,6);marker(a,7);assert(data(1).shadow_leaves==1 and events('spawn')[1][2]=='nightshade_leaf');tick(a,152);assert(data(1).shadow_leaves==2)
-- Poison spreads to adjacent attacker, not a defender, and does not refresh each tick.
reset();put(1,96,96,'defenders',true);put(2,110,96,'attackers');put(3,135,96,'attackers');put(4,135,96,'defenders');data(1).aura_sources=1;a=attack(1,{mode='shroom'});tick(a,1);assert(#events('apply_periodic_damage')==1 and #events('despawn')==1);b=contagion(2,{});tick(b,2);assert(#events('apply_periodic_damage')==2 and data(3).shadow_poison_spread and not data(4).shadow_poison_spread);tick(b,3);assert(#events('apply_periodic_damage')==2)
-- Dusk Lobber shoots in three rows only while powered.
reset();put(1,96,96,'defenders',true);for i=2,4 do put(i,300,32+(i-2)*64,'attackers') end;data(1).aura_sources=1;a=attack(1,{mode='lob'});a.on_spawn({tick=0});tick(a,1);marker(a,2);assert(#events('spawn')==3)
-- Powered Shadow Pea pierces two targets but not an adjacent lane.
reset();put(1,96,96,'defenders',true);put(2,200,96,'attackers');put(3,300,96,'attackers');put(4,300,160,'attackers');data(1).aura_sources=1;a=attack(1,{mode='pea'});a.on_spawn({tick=0});tick(a,1);marker(a,2);assert(#events('deal_damage_from')==2 and #events('apply_speed_effect')==2);marker(a,3);assert(#events('deal_damage_from')==2)
-- Grimrose cannot consume more than one target without an aura.
reset();put(1,96,96,'defenders',true);put(2,300,96,'attackers');a=attack(1,{mode='grim'});a.on_spawn({tick=0});tick(a,1);marker(a,2);assert(#events('deal_damage_from')==1);tick(a,17);assert(#events('despawn')==1)
-- Swept projectile and timed lob resolve once, despite repeated updates.
reset();put(1,96,96,'friendly_projectiles');put(2,170,96,'attackers');a=projectile(1,{});a.on_spawn({tick=0});engine.object_state[1].x=210;tick(a,1);tick(a,2);assert(#events('deal_damage_from')==1 and #events('despawn')==1)
reset();put(1,96,96,'friendly_projectiles');put(2,300,96,'attackers');put(3,325,96,'attackers');a=projectile(1,{lob=true,flight_seconds=1});a.on_spawn({tick=0});assert(#events('set_path')==1);tick(a,29);assert(#events('deal_damage_from')==0);tick(a,30);tick(a,31);assert(#events('deal_damage_from')==3 and #events('despawn')==1)
print('Shadow family: aura overlap/removal, sun cap, shared food charge, leaf regeneration, poison, three-lane lob, piercing, Grimrose and projectile lifetime passed')

-- A powered attack renders exactly one original ray on the authored marker.
-- Both the local shadow aura and the global mint activate the same branch.
for _,source in ipairs({'aura_sources','mint_active'}) do
 reset();put(1,96,96,'defenders',true);put(2,200,96,'attackers');put(3,300,96,'attackers');put(4,300,160,'attackers')
 data(1)[source]=source=='mint_active' and true or 1
 a=attack(1,{mode='pea',marker_only=true,powered_effect='shadow_pea_beam',powered_effect_offset_x=36,powered_effect_offset_y=-28})
 a.on_spawn({tick=0});tick(a,1)
 assert(events('set_animation_state')[1][3]=='powered_attack')
 assert(#events('spawn')==0 and #events('deal_damage_from')==0)
 engine.object_state[1].animation_state='powered_attack'
 tick(a,2);assert(#events('spawn')==0)
 marker(a,15);marker(a,16)
 local beams=0;for _,e in ipairs(events('spawn')) do if e[2]=='shadow_pea_beam' then beams=beams+1;assert(e[3]==132 and e[4]==68) end end
 assert(beams==1 and #events('deal_damage_from')==2 and #events('apply_speed_effect')==2)
end
-- No ray on normal attacks, and no ray if the powered attack was interrupted.
reset();put(1,96,96,'defenders',true);put(2,200,96,'attackers')
a=attack(1,{mode='pea',marker_only=true,powered_effect='shadow_pea_beam'});a.on_spawn({tick=0});tick(a,1)
engine.object_state[1].animation_state='attack';marker(a,14);assert(#events('spawn')==1 and events('spawn')[1][2]=='shadow_pea_bolt')
reset();put(1,96,96,'defenders',true);put(2,200,96,'attackers');data(1).aura_sources=1
a=attack(1,{mode='pea',marker_only=true,powered_effect='shadow_pea_beam'});a.on_spawn({tick=0});tick(a,1)
engine.object_state[1].animation_state='plant_food';tick(a,2);marker(a,15);assert(#events('spawn')==0 and #events('deal_damage_from')==0)
print('Shadow beam: aura, mint, exact marker, single effect, normal shot and interruption passed')
