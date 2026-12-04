-- Deferred engine mock for the project-level power mint contract.
local state, calls, pending = {}, {}, {}
engine = {}
local function data(id) state[id]=state[id] or {};return state[id] end
local function log(name,...) calls[#calls+1]={name,...} end
local function count(name) local n=0;for _,c in ipairs(calls) do if c[1]==name then n=n+1 end end;return n end
function engine.state_get(id,k) return data(id)[k] end
function engine.state_set(id,k,v) pending[#pending+1]=function() data(id)[k]=v end end
function engine.set_mint(id,on) log('mint',id,on);pending[#pending+1]=function() engine.object_state[id].damage=(engine.object_state[id].base or 25)+(on and 120 or 0) end end
for _,k in ipairs({'spawn','set_animation_state','set_sprite_visible','equip_armor','deal_damage_from','apply_speed_effect','fire_projectile','set_direction','placement_remove','set_faction','despawn'}) do engine[k]=function(...)log(k,...)end end
local function commit() for _,f in ipairs(pending) do f() end;pending={};engine.scene_state._mint_cells=nil end
local function reset()
 state,calls,pending={},{},{};engine.object_state={};engine.scene_state={tick_hz=30,resources={plant_food={amount=0,capacity=5}},placement={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,objects={},layers={structures={blocked={}}}}}
end
local function put(id,x,y,faction,placed)
 engine.object_state[id]={alive=true,x=x,y=y,faction=faction,health=100,damage=25,animation_state='idle'}
 if placed then engine.scene_state.placement.objects[id]={column=math.floor(x/64),row=math.floor(y/64),width=1,height=1,layer='structures'} end
end
local function load(name)return assert(loadfile('projects/pvz_playtest/components/'..name..'.lua'))() end
local member,power,aura,food,giant,contact=load('mint_member'),load('power_mint'),load('aura_member'),load('plant_food'),load('mint_giant_pea'),load('contact_damage')
local function tick(c,t)c.on_update({tick=t});commit()end
local function spawn(c,t)c.on_spawn({tick=t});commit()end
-- Inactive source preview cannot activate; actual placement starts the clock.
reset();put(1,96,96,'defenders',false);put(2,160,96,'defenders',true);put(3,224,96,'defenders',true)
local m=power(1,{family='Appeasemint',mode='volley',duration_seconds=6,action_count=3,action_interval=.25})
local a,b=member(2,{family='Appeasemint'}),member(3,{family='Wintermint'})
spawn(m,0);spawn(a,0);spawn(b,0);tick(m,1);assert(count('spawn')==0 and not data(1).mint_source_until)
put(1,96,96,'defenders',true);tick(m,2);tick(a,2);tick(b,2);assert(data(2).mint_active and not data(3).mint_active and engine.object_state[2].damage==145)
tick(m,10);tick(m,18);tick(m,19);assert(count('spawn')==3)
-- Another source extends the same modifier; no stacking and no extra stat writes.
put(4,32,32,'defenders',true);data(4).mint_source_family='Appeasemint';data(4).mint_source_until=220
tick(a,30);assert(count('mint')==1 and engine.object_state[2].damage==145)
tick(m,182);assert(data(1).mint_source_until==0 and count('placement_remove')==1);tick(a,182);assert(data(2).mint_active)
-- A newly placed member or projectile sees the existing source.
put(5,32,96,'defenders',true);local c=member(5,{family='Appeasemint'});spawn(c,185);assert(data(5).mint_active)
put(6,32,160,'friendly_projectiles');local bolt=member(6,{family='Appeasemint',source_faction='defenders',latch=true});spawn(bolt,185);assert(data(6).mint_active)
-- Opposing faction is not affected, and expiry reverses only non-latched stats.
put(7,32,224,'attackers',true);local foe=member(7,{family='Appeasemint'});spawn(foe,185);assert(not data(7).mint_active)
tick(a,220);tick(c,220);tick(bolt,220);assert(data(2).mint_active==false and engine.object_state[2].damage==25 and data(5).mint_active==false and data(6).mint_active==true)
-- Conceal-mint powers an isolated shadow plant without manufacturing Moonflower neighbors.
reset();put(1,96,96,'defenders',true);put(2,500,224,'defenders',true);data(2).mint_source_family='Concealmint';data(2).mint_source_until=30
local shadow=member(1,{family='Concealmint'});local shade=aura(1,{normal_layers={'normal'},powered_layers={'dark'}});spawn(shadow,0);shade.on_spawn();commit();tick(shade,1);assert(data(1).mint_active and data(1).aura_sources==0 and count('set_sprite_visible')==2)
tick(shadow,30);tick(shade,30);assert(data(1).mint_active==false and data(1).aura_sources==0 and count('set_sprite_visible')==4)
-- Reinforce-mint does not spend a plant food charge, even if the reserve is empty.
reset();put(1,96,96,'defenders',true);put(2,160,96,'defenders',true);put(3,400,96,'attackers');data(2).mint_family='Reinforcemint';m=power(1,{family='Reinforcemint',mode='reinforce'});spawn(m,0);tick(m,1);assert(data(2).mint_free_food and data(3).impact_request.distance==90)
local wall=food(2,{mode='armor',armor=1200});tick(wall,2);assert(count('equip_armor')==1 and not data(2).mint_free_food and engine.scene_state.resources.plant_food.amount==0)
-- Spear-mint never spawns into an occupied or blocked tile, and chooses at most five.
reset();put(1,32,32,'defenders',true);put(2,544,32,'defenders',true);engine.scene_state.placement.layers.structures.blocked={{column=8,row=1}}
m=power(1,{family='Spearmint',mode='spikes',spawn_count=5});spawn(m,0);tick(m,1);assert(count('spawn')==5);local used={};for _,v in ipairs(calls) do if v[1]=='spawn' then assert(v[2]=='spikerock');local x,y=v[3],v[4];assert(not (x==544 and (y==32 or y==96)));local k=x..':'..y;assert(not used[k]);used[k]=true end end
-- Other immediate actions affect the board but not unrelated entities.
reset();put(1,96,96,'defenders',true);put(2,300,96,'attackers');put(3,310,96,'defenders',true);m=power(1,{family='Wintermint',mode='chill',chill_seconds=10});spawn(m,0);tick(m,1);assert(count('apply_speed_effect')==1 and data(2).visual_highlight_until==301 and not data(3).visual_highlight_until)
reset();put(1,96,96,'defenders',true);m=power(1,{family='Enlightenmint',mode='sun',sun_count=6});spawn(m,0);tick(m,1);tick(m,2);assert(count('spawn')==6)
reset();put(1,96,96,'defenders',true);for i=2,9 do put(i,200+i,96,'attackers') end;m=power(1,{family='Concealmint',mode='swallow',swallow_count=6});spawn(m,0);tick(m,1);assert(count('deal_damage_from')==6 and count('spawn')==6)
reset();put(1,96,96,'defenders',true);put(2,300,96,'attackers');put(3,330,160,'attackers');put(4,300,288,'attackers');m=power(1,{family='Bombardmint',mode='blast',action_count=3,action_interval=.5});spawn(m,0);tick(m,1);tick(m,16);tick(m,31);assert(count('deal_damage_from')==6 and count('spawn')==3)
-- Giant pea only damages once and creates six child projectiles.
reset();put(1,96,96,'friendly_projectiles');put(2,175,96,'attackers');local pea=giant(1,{children=6,child_damage=100});spawn(pea,0);engine.object_state[1].x=190;tick(pea,1);tick(pea,2);assert(count('deal_damage_from')==1 and count('fire_projectile')==6 and count('despawn')==1)
-- Contact damage is periodic and excludes the next lane.
reset();put(1,96,96,'ground_hazards',true);put(2,100,96,'attackers');put(3,100,160,'attackers');local spike=contact(1,{interval_seconds=.5});tick(spike,1);tick(spike,2);tick(spike,16);assert(count('deal_damage_from')==2)
print('Power Mints: placement, timed expiration, family/faction isolation, overlapping sources, projectile latch, Conceal aura, free armor, safe spikes and giant pea split passed')
