-- Deferred mock: commands are committed only after a callback batch.
local state, calls, pending = {}, {}, {}
local function data(id) state[id]=state[id] or {};return state[id] end
local function log(name,...) calls[#calls+1]={name,...} end
local function events(name) local r={};for _,v in ipairs(calls) do if v[1]==name then r[#r+1]=v end end;return r end
local function reset()
    state,calls,pending={},{},{}
    engine.scene_state={tick_hz=30,resources={plant_food={amount=1,capacity=5}},placement={columns=9,rows=5,left=0,top=0,cell_width=64,cell_height=64,layers={structures={blocked={{column=0,row=0}}}},objects={[1]={layer='structures',column=1,row=1,width=1,height=1}}}}
    engine.object_state={[1]={alive=true,x=96,y=96,damage=25,animation_state='idle',faction='defenders'}}
end
engine={}
function engine.state_get(id,k)return data(id)[k] end
function engine.state_set(id,k,v) pending[#pending+1]=function() data(id)[k]=v end end
function engine.scene_spend(k,n) log('spend',k,n);pending[#pending+1]=function() local b=engine.scene_state.resources[k];assert(b.amount>=n);b.amount=b.amount-n end end
for _,name in ipairs({'spawn','interaction_configure','set_animation_state','fire_projectile','equip_armor','set_sprite_visible','deal_damage_from','apply_speed_effect','despawn','scene_credit','placement_place'}) do engine[name]=function(...)log(name,...)end end
local function commit()for _,f in ipairs(pending)do f()end;pending={};engine.scene_state._plant_food_reserved=nil;engine.scene_state._plant_food_cells=nil;engine.scene_state._plant_food_activating=nil end
local function load(n)return assert(loadfile('projects/pvz_playtest/components/'..n..'.lua'))()end
local food=load('plant_food');local function use(a,t)a.on_interaction({accepted=true,key='plant_food',tick=t})end
local function finish(a,n)for t=11,n do a.on_update({tick=t});commit()end end
reset();local a=food(1,{mode='burst',shots=60,duration_seconds=2,animation_state='plant_food'});a.on_spawn({});use(a,10);use(a,10);commit();assert(#events('spend')==1 and engine.scene_state.resources.plant_food.amount==0);finish(a,70);assert(#events('fire_projectile')==60 and not data(1).plant_food_active);use(a,71);assert(#events('spend')==1)
reset();a=food(1,{mode='burst',shots=90,giant_damage=400});use(a,10);commit();finish(a,70);assert(#events('fire_projectile')==91 and events('fire_projectile')[91][5]==400)
reset();a=food(1,{mode='sun',sun_count=10});use(a,10);commit();assert(#events('spawn')==10)
reset();a=food(1,{mode='armor',armor=1200});use(a,10);commit();assert(events('equip_armor')[1][4]==1200 and data(1).plant_food_armor_stage==1);engine.object_state[1].armor={key='plant_food_shell',current=300,max=1200};a.on_update({tick=11});commit();assert(data(1).plant_food_armor_stage==3);engine.object_state[1].armor.current=0;a.on_update({tick=12});commit();assert(data(1).plant_food_armor_stage==0)
reset();a=food(1,{mode='mine'});use(a,10);commit();assert(#events('spawn')==2 and data(1).explosive_armed);local seen={};for _,v in ipairs(events('spawn'))do assert(v[2]=='plant_food_mine' and not(v[3]==96 and v[4]==96) and not(v[3]==32 and v[4]==32));local k=v[3]..':'..v[4];assert(not seen[k]);seen[k]=true end
reset();engine.object_state[2]={alive=true,x=300,y=96,faction='attackers'};engine.object_state[3]={alive=true,x=300,y=160,faction='attackers'};engine.object_state[4]={alive=true,x=32,y=96,faction='attackers'};a=food(1,{mode='laser',damage=1800});use(a,10);commit();assert(#events('deal_damage_from')==1 and events('deal_damage_from')[1][3]==2)
reset();engine.object_state[2]={alive=true,x=300,y=96,faction='attackers'};a=food(1,{mode='burst',shots=60,projectile_definition='snow_bolt',chill_seconds=5});use(a,10);commit();finish(a,70);assert(#events('spawn')==60 and #events('apply_speed_effect')==1)
-- Two different placed targets in one deferred batch share a single charge.
reset();engine.object_state[2]={alive=true,x=160,y=96,animation_state='idle',faction='defenders'};engine.scene_state.placement.objects[2]={layer='structures',column=2,row=1,width=1,height=1};a=food(1,{mode='sun'});local b=food(2,{mode='sun'});use(a,10);use(b,10);commit();assert(#events('spend')==1)
reset();engine.scene_state.placement.objects={};a=food(1,{mode='sun'});use(a,10);assert(#events('spend')==0)
reset();local drop=load('drop_collectible')(1,{});drop.on_spawn({tick=1});commit();drop.on_death({});drop.on_death({});assert(#events('spawn')==1 and events('spawn')[1][2]=='plant_food_pickup')
reset();local pickup=load('collect_resource')(1,{resource='plant_food',amount=1,require_capacity=true});pickup.on_spawn({tick=1});commit();engine.scene_state.resources.plant_food.amount=5;pickup.on_interaction({accepted=true,key='click',tick=2});assert(#events('despawn')==0);engine.scene_state.resources.plant_food.amount=4;pickup.on_interaction({accepted=true,key='click',tick=3});pickup.on_interaction({accepted=true,key='click',tick=3});assert(#events('scene_credit')==1 and #events('despawn')==1)
reset();local claim=load('claim_grid_cell')(1,{});engine.scene_state.placement.objects={};claim.on_spawn();assert(#events('placement_place')==1);engine.object_state[1].x=32;engine.object_state[1].y=32;claim.on_spawn();assert(#events('despawn')==1)
print('Plant Food: payment, shared reservation, eight abilities, armor stages, clone selection, pickup/drop and invalid targets passed')
