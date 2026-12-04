-- Mock deferred Engine API: assertions cover data-authored mechanics, not Core physics.
local stored, queued, calls = {}, {}, {}
engine = { object_state={}, scene_state={tick_hz=30} }
local function state(id) stored[id]=stored[id] or {}; return stored[id] end
local function log(name,...) calls[#calls+1]={name,...} end
function engine.state_get(id,key) return state(id)[key] end
function engine.state_set(id,key,value) queued[#queued+1]=function() state(id)[key]=value end end
function engine.fire_projectile(...) log('fire',...) end
function engine.set_animation_state(...) log('animation',...) end
function engine.apply_speed_effect(...) log('speed',...) end
function engine.remove_speed_effect(...) log('remove_speed',...) end
function engine.spawn(...) log('spawn',...) end
function engine.set_direction(...) log('direction',...) end
function engine.equip_armor(...) log('armor',...) end
function engine.set_sprite_visible(...) log('sprite',...) end
local function commit() for _,fn in ipairs(queued) do fn() end; queued={} end
local function reset() stored={}; queued={}; calls={}; engine.object_state={} end
local function events(name) local result={}; for _,v in ipairs(calls) do if v[1]==name then result[#result+1]=v end end;return result end
local base='projects/pvz_playtest/components/'
local function load(name) return assert(loadfile(base..name..'.lua'))() end
local burst,health,producer,walk,armor=load('burst_attack'),load('health_speed'),load('produce_object'),load('walk'),load('armor')
reset();engine.object_state={[1]={alive=true,animation_state='idle',target=2,damage=25},[2]={alive=true}}
local b=burst(1,{shots=2,spacing_seconds=0.18,interval_seconds=1.5})
b.on_update({tick=1});commit();assert(#events('animation')==1 and #events('fire')==0)
engine.object_state[1].animation_state='attack'
b.on_animation({tick=10,name='wrong'});assert(#events('fire')==0)
b.on_animation({tick=10,name='use_action'});b.on_animation({tick=10,name='use_action'});commit();assert(#events('fire')==1)
engine.object_state[2].alive=false;engine.object_state[1].target=nil
b.on_update({tick=15});commit();assert(#events('fire')==1)
b.on_update({tick=16});commit();assert(#events('fire')==2 and events('fire')[2][5]==25)
b.on_update({tick=17});commit();assert(#events('fire')==2)
-- Death suppresses a queued follow-up shot.
reset();engine.object_state={[1]={alive=true,animation_state='idle',target=2,damage=25},[2]={alive=true}}
b=burst(1,{});b.on_update({tick=1});commit();engine.object_state[1].animation_state='attack';b.on_animation({tick=10,name='use_action'});commit()
engine.object_state[1].alive=false;b.on_update({tick=16});assert(#events('fire')==1)
-- Rage activates at threshold, refreshes its own key, stops after healing.
reset();engine.object_state[1]={alive=true,health=200,max_health=200};local h=health(1,{threshold=.5,multiplier=2.5})
h.on_update({tick=1});commit();assert(#events('speed')==0)
engine.object_state[1].health=100;h.on_update({tick=2});commit();assert(#events('speed')==1 and events('speed')[1][3]=='rage' and events('speed')[1][4]==2.5)
h.on_update({tick=16});commit();assert(#events('speed')==1);h.on_update({tick=17});commit();assert(#events('speed')==2)
engine.object_state[1].health=101;h.on_update({tick=18});commit();assert(#events('remove_speed')==1)
-- Two suns, separate positions, one animation; single producer remains unchanged.
reset();engine.object_state[1]={alive=true,x=100,y=100,animation_state='idle'};local p=producer(1,{interval_ticks=2,count=2,spacing=32,offset_x=0,animation_state='produce'})
p.on_update({tick=1});commit();assert(#events('spawn')==0);p.on_update({tick=2});commit()
assert(#events('spawn')==2 and events('spawn')[1][3]==84 and events('spawn')[2][3]==116 and #events('animation')==1)
reset();engine.object_state[1]={alive=true,x=100,y=100};p=producer(1,{interval_ticks=1});p.on_update({tick=1});commit();assert(#events('spawn')==1 and events('spawn')[1][3]==116)
-- Initial walk clip is opt-in.
reset();engine.object_state[1]={alive=true,animation_state='idle'};walk(1,{animation_state='walk'}).on_spawn({});assert(#events('direction')==1 and #events('animation')==1)
reset();engine.object_state[1]={alive=true,animation_state='idle'};walk(1,{}).on_spawn({});assert(#events('animation')==0)
-- Existing armor behavior with both new equipment keys.
for _,key in ipairs({'bucket','brick'}) do
 reset();engine.object_state[1]={alive=true,animation_state='walk'};local a=armor(1,{key=key,durability=250,intact='full',damaged='mid',critical='low'})
 a.on_spawn({});commit();assert(events('armor')[1][3]==key and state(1)['armor_stage:'..key]==1)
 engine.object_state[1].armor={key=key,current=100,max=250};a.on_update({});commit();assert(state(1)['armor_stage:'..key]==2)
 engine.object_state[1].armor.current=25;a.on_update({});commit();assert(state(1)['armor_stage:'..key]==3)
 engine.object_state[1].armor.current=0;a.on_update({});commit();assert(state(1)['armor_stage:'..key]==0)
end
print('Gameplay Pack 2 mock checks passed')
