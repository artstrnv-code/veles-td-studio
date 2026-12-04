-- Deferred engine mock. This checks authored behavior, not real Core movement.
local stored, queued, calls = {}, {}, {}
local grid = {columns=9,rows=5,left=0,top=0,cell_width=64,cell_height=64}
engine = {object_state={},scene_state={tick_hz=30,placement=grid}}
local function state(id) stored[id]=stored[id] or {}; return stored[id] end
local function log(name,...) calls[#calls+1]={name,...} end
function engine.state_get(id,key) return state(id)[key] end
function engine.state_set(id,key,value) queued[#queued+1]=function() state(id)[key]=value end end
for _,name in ipairs({'set_animation_state','deal_damage_from','spawn','placement_remove','despawn','set_direction','set_faction','set_path','clear_path','apply_speed_effect','remove_speed_effect'}) do
    engine[name]=function(...) log(name,...) end
end
local function commit() for _,fn in ipairs(queued) do fn() end; queued={} end
local function reset() stored={}; queued={}; calls={}; engine.object_state={}; grid.rows=5 end
local function events(name) local result={}; for _,v in ipairs(calls) do if v[1]==name then result[#result+1]=v end end;return result end
local function load(name) return assert(loadfile('projects/pvz_playtest/components/'..name..'.lua'))() end
local line,launch,roll,receive,melee=load('line_attack'),load('launch_once'),load('rolling_impact'),load('impact_receiver'),load('melee_attack')
local function actor(x,y,faction) return {alive=true,x=x,y=y,faction=faction,health=75,damage=40,animation_state='idle'} end
reset()
engine.object_state={[1]=actor(100,96,'defenders'),[2]=actor(200,96,'attackers'),[3]=actor(500,96,'attackers'),[4]=actor(50,96,'attackers'),[5]=actor(200,160,'attackers'),[6]=actor(300,96,'defenders'),[7]=actor(600,96,'attackers')}
local a=line(1,{hit_effect='laser_hit'})
a.on_update({tick=1});commit();assert(#events('set_animation_state')==1 and #events('deal_damage_from')==0)
engine.object_state[1].animation_state='attack';a.on_animation({tick=6,name='wrong'});assert(#events('deal_damage_from')==0)
a.on_animation({tick=6,name='use_action'});commit();assert(#events('deal_damage_from')==2 and events('deal_damage_from')[1][3]==2 and events('deal_damage_from')[2][3]==3 and #events('spawn')==2)
a.on_animation({tick=7,name='use_action'});commit();assert(#events('deal_damage_from')==2)
engine.object_state[1].animation_state='idle';a.on_update({tick=20});assert(#events('set_animation_state')==1);a.on_update({tick=76});commit();assert(#events('set_animation_state')==2)
-- One shot launch releases the placement cell only after the animation marker.
reset();engine.object_state[1]=actor(32,96,'defenders');local l=launch(1,{definition='tumbleweed_roll'})
l.on_spawn({tick=1});commit();assert(#events('set_animation_state')==1 and #events('spawn')==0)
l.on_animation({tick=12,name='use_action'});commit();assert(#events('spawn')==1 and #events('placement_remove')==1 and #events('despawn')==0)
l.on_animation({tick=13,name='use_action'});commit();assert(#events('spawn')==1)
l.on_animation({tick=52,name='__finished'});assert(#events('despawn')==1)
-- Swept collision detects a zombie that the ball completely crosses in one tick.
reset();engine.object_state={[1]=actor(32,160,'friendly_projectiles'),[2]=actor(90,160,'attackers'),[3]=actor(90,224,'attackers'),[4]=actor(90,160,'defenders')};local r=roll(1,{hit_radius=15,knockback_chance=1,stun_chance=1,eject_chance=0,hit_effect='tumbleweed_hit'})
r.on_spawn({tick=0});commit();engine.object_state[1].x=130;r.on_update({tick=1});commit();assert(#events('deal_damage_from')==1 and events('deal_damage_from')[1][3]==2 and #events('spawn')==1)
assert(state(2).impact_request.distance==96 and state(2).impact_request.stun==2 and state(1).roll_slope~=0)
r.on_update({tick=2});commit();assert(#events('deal_damage_from')==1)
engine.object_state[1].x=600;r.on_update({tick=3});assert(#events('despawn')==1)
-- Push uses a waypoint, then releases it before stun; biting is suppressed.
local rec=receive(2,{});local m=melee(2,{})
engine.object_state[2].animation_state='attack';engine.object_state[2].target=4
m.on_animation({tick=3,name='bite'});assert(#events('deal_damage_from')==1)
rec.on_update({tick=3});commit();assert(state(2).impact_request==nil and state(2).impact_active.phase=='push' and events('set_path')[1][3][1][1]==186)
engine.object_state[2].x=186;rec.on_update({tick=20});commit();assert(#events('clear_path')==1 and state(2).impact_active.phase=='stun' and events('apply_speed_effect')[2][4]==0)
m.on_animation({tick=30,name='bite'});assert(#events('deal_damage_from')==1)
rec.on_update({tick=80});commit();assert(state(2).impact_active==nil)
m.on_animation({tick=81,name='bite'});assert(#events('deal_damage_from')==2)
-- No bounce off the field on a one-row grid, and a hit limit ends the projectile.
reset();grid.rows=1;engine.object_state={[1]=actor(32,32,'friendly_projectiles'),[2]=actor(55,32,'attackers')};r=roll(1,{hit_radius=25,max_hits=1,eject_chance=1});r.on_spawn({tick=0});commit();r.on_update({tick=1});commit();assert(#events('despawn')==1 and events('deal_damage_from')[1][4]==76)
print('Gameplay Pack 3: line targeting, marker launch, swept hits, impact lifecycle and melee recovery passed')
