-- Focused pre86 mock checks: no external dependencies beyond Lua 5.4.
local states, calls = {}, {}
engine = {object_state={},scene_state={tick_hz=30,resources={plant_food={amount=1}},placement={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,layers={structures={blocked={}}},objects={}}}}
local function state(id) states[id]=states[id] or {};return states[id] end
function engine.state_get(id,k) return state(id)[k] end
function engine.state_set(id,k,v) state(id)[k]=v end
for _,n in ipairs({'spawn','despawn','set_direction','deal_damage_from','set_animation_state','interaction_configure','scene_spend'}) do engine[n]=function(...)calls[#calls+1]={n,...}end end
local function load(n) return assert(loadfile('projects/pvz_playtest/components/'..n..'.lua'))() end
local function events(n) local a={};for _,v in ipairs(calls) do if v[1]==n then a[#a+1]=v end end;return a end
local function reset(objects) states={};calls={};engine.object_state=objects;local s=engine.scene_state;s._plant_food_reserved=nil;s._plant_food_activating=nil;s._plant_food_cells=nil;s.placement.objects={};s.resources.plant_food.amount=1 end
local function obj(f,x,y) return {faction=f,x=x,y=y,alive=true,damage=50,animation_state='idle'} end
-- Swept rock damage occurs once, and impact is opt-in and ground-only.
for _,mode in ipairs({'ground','airborne','carried','unsupported','chance_zero'}) do
 reset({[1]=obj('friendly_projectiles',32,32),[2]=obj('attackers',65,32),[3]=obj('attackers',65,96)})
 state(2).lane_shift_supported=mode~='unsupported';state(2).airborne=mode=='airborne';state(2).dino_carried=mode=='carried'
 local a=load('elemental_projectile')(1,{impact_distance=64,impact_stun=.5,impact_percent=mode=='chance_zero' and 0 or 100,effect='primal_rock_hit'})
 a.on_spawn({tick=0});engine.object_state[1].x=70;a.on_update({tick=1});a.on_update({tick=2})
 assert(#events('deal_damage_from')==1 and events('deal_damage_from')[1][3]==2 and #events('despawn')==1)
 assert((state(2).impact_request~=nil)==(mode=='ground'))
 if mode=='ground' then assert(state(2).impact_request.distance==64 and state(2).impact_request.stun==.5) end
 assert(events('spawn')[1][2]=='primal_rock_hit')
end
-- Three suns on the authored marker, not at animation start or duplicate events.
reset({[1]=obj('defenders',96,96)});local a=load('produce_object')(1,{count=3,interval_ticks=1,animation_state='produce',marker='use_action'});a.on_update({tick=1});assert(#events('spawn')==0);engine.object_state[1].animation_state='produce';a.on_animation({name='use_action'});a.on_animation({name='use_action'});assert(#events('spawn')==3)
-- Both normal and primal mines preserve distinct clone definitions.
for _,definition in ipairs({'plant_food_mine','primal_food_mine'}) do
 reset({[1]=obj('defenders',96,96)});engine.scene_state.placement.objects[1]={layer='structures',column=1,row=1,width=1,height=1};local a=load('plant_food')(1,{mode='mine',clone_definition=definition,clone_count=2});a.on_interaction({accepted=true,key='plant_food',tick=10});a.on_interaction({accepted=true,key='plant_food',tick=10});assert(#events('scene_spend')==1 and #events('spawn')==2);local s=events('spawn');assert(s[1][2]==definition and s[2][2]==definition and (s[1][3]~=s[2][3] or s[1][4]~=s[2][4]))
end
-- Armed mine damages neighboring rows once; outside blast extent is safe.
reset({[1]=obj('defenders',96,96),[2]=obj('attackers',100,96),[3]=obj('attackers',120,160),[4]=obj('attackers',96,224)});a=load('explosive')(1,{arm_seconds=5,trigger='proximity',trigger_radius=30,half_width=96,half_height=96,effect='primal_mine_blast'});a.on_spawn({tick=0});a.on_update({tick=149});assert(#events('deal_damage_from')==0);a.on_update({tick=150});a.on_update({tick=151});assert(#events('deal_damage_from')==2 and #events('despawn')==1 and events('spawn')[1][2]=='primal_mine_blast')
print('Primal Pack: swept rock, opt-in impact, sun marker, mine clones and blast bounds passed')
