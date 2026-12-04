-- Lua 5.4 checks with an explicit deferred mock: writes become visible only
-- after each dispatch, as with the actual Engine API. No native runtime claim.
local state,queue,calls={}, {}, {}
local grid={left=0,top=0,columns=9,rows=5,cell_width=64,cell_height=64,objects={}}
engine={object_state={},scene_state={tick_hz=30,placement=grid}}
local function enqueue(name,...)
    local cmd={name=name,args=table.pack(...)};queue[#queue+1]=cmd;calls[#calls+1]=cmd
end
function engine.state_get(id,key) return (state[id] or {})[key] end
for _,name in ipairs({'state_set','set_animation_state','set_position','clear_path','set_direction','apply_speed_effect','remove_speed_effect','adjust_health','placement_shift','spawn','despawn','configure_targeting','deal_damage_from','interaction_configure'}) do
    engine[name]=function(...) enqueue(name,...) end
end
local function flush()
    for _,c in ipairs(queue) do
        local a=c.args;local o=engine.object_state[a[1]]
        if c.name=='state_set' then state[a[1]]=state[a[1]] or {};state[a[1]][a[2]]=a[3]
        elseif c.name=='set_position' then assert(o);o.x=a[2];o.y=a[3]
        elseif c.name=='set_animation_state' then assert(o);o.animation_state=a[2]
        elseif c.name=='set_direction' then assert(o);o.dx=a[2];o.dy=a[3]
        elseif c.name=='adjust_health' then assert(o);o.health=math.max(0,o.health+a[2]);o.alive=o.health>0
        elseif c.name=='despawn' then engine.object_state[a[1]]=nil;grid.objects[a[1]]=nil;state[a[1]]=nil
        elseif c.name=='placement_shift' then local p=assert(grid.objects[a[1]]);p.column=p.column+a[2];p.row=p.row+a[3];o.x=o.x+a[2]*64;o.y=o.y+a[3]*64
        end
    end
    queue={};engine.scene_state._dino_reserved=nil
end
local function count(name) local n=0;for _,c in ipairs(calls) do if c.name==name then n=n+1 end end;return n end
local function load(n) return assert(loadfile('projects/pvz_playtest/components/'..n..'.lua'))() end
local dino,charm,bait,melee,impact=load('dinosaur_behavior'),load('lane_charm'),load('hypno_bait'),load('melee_attack'),load('impact_receiver')
local function obj(f,x,y,def) return {alive=true,faction=f,x=x,y=y,health=100,max_health=100,animation_state='idle',definition=def or 'browncoat'} end
local function setup(y)
    state={[2]={lane_shift_supported=true}};queue={};calls={};grid.objects={};engine.scene_state._dino_reserved=nil
    engine.object_state={[1]=obj('neutral',575,y,'dino'),[2]=obj('attackers',550,y)}
end
local function update(d,tick) d.on_update({tick=tick});flush() end
local function start(mode,p,y)
    setup(y or 160);p=p or {};p.mode=mode;p.delay=1;p.interval=2;p.lifetime=40
    local d=dino(1,p);d.on_spawn({tick=0});flush();return d
end
-- Raptor: same-row advance; then charmed removal instead of assisting.
local d=start('kick',{distance_cells=2});update(d,30);assert(engine.object_state[2].x==422 and engine.object_state[2].y==160)
state[1].dino_charmed=true;engine.object_state[2].x=550;update(d,100);update(d,101);assert(not engine.object_state[2].alive)
-- Stegosaurus: edge-safe adjacent row and forward displacement.
d=start('fling',{distance_cells=3},32);update(d,30);assert(engine.object_state[2].y==96 and engine.object_state[2].x==358)
-- Anky: ordered shift commands for multiple plants, not replacement entities.
d=start('push',{distance_cells=3});engine.object_state[3]=obj('defenders',416,160,'wallnut');engine.object_state[4]=obj('defenders',480,160,'sunflower');grid.objects[3]={column=6,row=2,width=1,height=1};grid.objects[4]={column=7,row=2,width=1,height=1}
update(d,30);assert(grid.objects[3].column==5 and grid.objects[4].column==6 and engine.object_state[3].health==100 and count('placement_shift')==2)
-- Anky uses a fixed-tick slide. The recipient owns it, not the dinosaur.
assert(engine.object_state[2].x==550 and state[2].impact_active.phase=='slide')
local receiver=impact(2,{})
update(receiver,40);assert(engine.object_state[2].x<550 and engine.object_state[2].x>358)
update(receiver,50);assert(engine.object_state[2].x==358 and not state[2].impact_active and engine.object_state[2].dx==-1)
-- Rex: all eligible hostiles in the lane receive speed, no other lane.
d=start('roar');engine.object_state[3]=obj('attackers',200,160);state[3]={lane_shift_supported=true};engine.object_state[4]=obj('attackers',200,96);state[4]={lane_shift_supported=true};update(d,30);assert(count('apply_speed_effect')==2)
-- Charmed Rex uses lethal removal, not a speed buff.
state[1].dino_charmed=true;update(d,100);update(d,101);assert(not engine.object_state[2].alive)
-- Pterodactyl: carried zombie pauses bite and lands facing right.
d=start('carry',{carry_seconds=2,carry_definitions={'browncoat'}});update(d,30);assert(state[2].dino_carried and engine.object_state[2].dx==0)
engine.object_state[2].animation_state='attack';engine.object_state[2].target=3;engine.object_state[3]=obj('defenders',500,160,'wallnut');local m=melee(2,{});m.on_animation({tick=31,name='bite'});assert(count('deal_damage_from')==0);flush()
update(d,60);assert(engine.object_state[2].x<550 and engine.object_state[2].y<160);update(d,90);assert(not state[2].dino_carried and state[2].walk_direction==1 and engine.object_state[2].x==48 and engine.object_state[2].y==160 and engine.object_state[2].dx==1)
-- A perfume activation uses the assigned row even while the flyer is lifted.
d=start('carry',{carry_seconds=2});update(d,30);update(d,50);engine.object_state[3]=obj('defenders',160,160,'perfume_shroom');engine.object_state[4]=obj('neutral',575,96,'dino');state[4]={dino_charmable=true,dino_lane=1}
local c=charm(3,{delay=.1,effect='perfume_cloud'});c.on_spawn({tick=50});flush();c.on_update({tick=53});flush();assert(state[1].dino_charmed and not state[4].dino_charmed and not engine.object_state[3] and count('spawn')==3)
update(d,54);assert(not engine.object_state[2].alive and not state[2].dino_carried and state[1].dino_flight==nil)
-- Duplicate operations and stale lifecycle notifications must not touch a missing bait.
setup(160);local h=bait(99,{});h.on_spawn();h.on_animation({name='__finished'});assert(#queue==0)
state[2].hypno_visual_pending=true;engine.object_state[2].alive=false;h=bait(2,{});h.on_spawn();h.on_animation({name='__finished'});assert(#queue==0)
print('Jurassic: five dinosaur modes, charmed removal, lane isolation, plant shift, carried bite suppression, flight charm and stale Hypno hooks passed')
