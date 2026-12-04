-- Exercise new reusable Lua abilities with an explicit host mock.
local states,calls={},{}
local g={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,objects={}}
engine={object_state={},scene_state={tick_hz=30,placement=g,resources={plant_food={amount=2}}}}
function engine.state_get(id,k) return (states[id] or {})[k] end
function engine.state_set(id,k,v) states[id]=states[id] or {};states[id][k]=v end
for _,n in ipairs({'set_direction','spawn','despawn','set_animation_state','set_path','clear_path','deal_damage','deal_damage_from','adjust_health','apply_speed_effect','remove_speed_effect','set_faction','configure_targeting','interaction_configure','scene_spend','set_sprite_visible'}) do engine[n]=function(...) calls[#calls+1]={n,...} end end
local function count(n) local c=0;for _,v in ipairs(calls) do if v[1]==n then c=c+1 end end;return c end
local function last(n) for i=#calls,1,-1 do if calls[i][1]==n then return calls[i] end end end
local function obj(f,x,y,h,m) return {alive=true,faction=f,x=x,y=y,health=h,max_health=m,damage=25,animation_state='walk'} end
local function reset(t) states={};calls={};engine.object_state=t;engine.scene_state._hypno_claimed=nil;engine.scene_state._lane_shift_reserved=nil;engine.scene_state._plant_food_reserved=nil;g.objects={} end
local function load(n) return assert(loadfile('projects/pvz_playtest/components/'..n..'.lua'))() end
local special,melee,bait,impact=load('special_zombie'),load('melee_attack'),load('hypno_bait'),load('impact_receiver')
-- Edge formation: three summons, not four; friendly payload inherits allegiance.
reset({[1]=obj('hypnotized',300,32,2000,2000)})
local a=special(1,{mode='formation',child='disco_jetpack',delay=1,max_summons=1});a.on_spawn({tick=0});a.on_update({tick=30});a.on_update({tick=1000});assert(count('spawn')==3 and last('spawn')[2]=='disco_jetpack_ally')
-- Swarm released only once, including subsequent death.
reset({[1]=obj('hypnotized',300,160,190,190)})
a=special(1,{mode='swarm',child='ice_weasel',count=6,threshold=.5,hide_after_release={'slot'}});a.on_spawn({tick=0});engine.object_state[1].health=90;a.on_update({tick=1});a.on_death({tick=2});assert(count('spawn')==6 and last('spawn')[2]=='ice_weasel_ally');assert(count('set_sprite_visible')==1 and last('set_sprite_visible')[3]=='slot' and last('set_sprite_visible')[4]==false)
-- Carrier creates one passenger on death.
reset({[1]=obj('attackers',300,160,300,300)})
a=special(1,{mode='carrier',child='bug_passenger',airborne=true});a.on_spawn({tick=0});assert(engine.state_get(1,'airborne'));a.on_death({tick=1});assert(last('spawn')[2]=='bug_passenger')
-- Consultant selects a valid neighboring lane and receiver resumes walking.
reset({[1]=obj('attackers',300,32,460,460),[2]=obj('attackers',310,32,190,190)})
local b=impact(2,{});b.on_spawn();a=special(1,{mode='consultant',delay=1});a.on_spawn({tick=0});a.on_update({tick=30});assert(engine.state_get(2,'lane_shift_request')==96);b.on_update({tick=31});assert(last('set_path')[3][1][2]==96);engine.object_state[2].y=96;b.on_update({tick=60});assert(count('clear_path')==1 and not engine.state_get(2,'impact_active'))
-- Laptop action happens only once and speeds up its owner.
reset({[1]=obj('attackers',300,160,500,1200),[2]=obj('defenders',200,160,100,100)})
a=special(1,{mode='laptop',hide_after_release={'laptop'}});a.on_spawn({tick=0});a.on_update({tick=1});a.on_update({tick=2});assert(count('deal_damage_from')==1 and count('apply_speed_effect')==1 and count('set_sprite_visible')==1)
-- Drop destination and correct payload.
reset({[1]=obj('attackers',352,40,1200,1200)})
a=special(1,{mode='drop',child='zcorp_helpdesk',airborne=true,height=120});a.on_spawn({tick=0});engine.object_state[1].y=160;a.on_update({tick=50});assert(last('spawn')[2]=='zcorp_helpdesk')
-- Normal bite converts; Plant Food arms the bait and produces a friendly giant.
for _,powered in ipairs({false,true}) do
 reset({[1]=obj('attackers',300,160,190,190),[2]=obj('defenders',280,160,100,100)})
 engine.object_state[1].target=2;engine.object_state[1].animation_state='attack';g.objects[2]={layer='structures'}
 local c=bait(2,{powered_intro='plant_food_on',powered_idle='plant_food'});c.on_spawn();if powered then c.on_interaction({accepted=true,key='plant_food',tick=1});assert(count('scene_spend')==1 and last('set_animation_state')[3]=='plant_food_on' and last('set_animation_state')[4]==false);c.on_animation({name='__finished'});assert(last('set_animation_state')[3]=='plant_food' and last('set_animation_state')[4]==true) end
 a=melee(1,{});a.on_animation({name='bite',tick=2});a.on_animation({name='bite',tick=2})
 if powered then assert(count('spawn')==1 and last('spawn')[2]=='gargantuar_ally') else assert(count('set_faction')==1 and last('set_faction')[3]=='hypnotized') end
end
print('Special pack: formation, allegiance, swarm, carrier, lane shift, laptop, drop, hypnosis and Plant Food passed')
