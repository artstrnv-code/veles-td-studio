-- Mock the same placement snapshot and command API used by the Lua host.
local commands = {}
engine = {
    object_state = {[1]={alive=true,x=32,y=32},[2]={alive=true,x=32,y=32}},
    scene_state = {placement={left=0,top=0,cell_width=64,cell_height=64,columns=9,rows=5,
        layers={structures={blocked={}}},objects={[1]={layer='structures',column=0,row=0,width=1,height=1}}}},
    despawn=function(id) commands[#commands+1]={'despawn',id} end,
    placement_place=function(...) commands[#commands+1]={'place',...} end,
}
local factory=assert(loadfile('projects/pvz_playtest/components/claim_grid_cell.lua'))()
factory(1,{}).on_spawn()
assert(#commands==0,'an authored placement must not despawn or claim itself twice')
factory(2,{}).on_spawn()
assert(#commands==1 and commands[1][1]=='despawn' and commands[1][2]==2,'a competing clone must not claim an occupied cell')
commands={};engine.object_state[2].x=96
factory(2,{}).on_spawn()
assert(#commands==1 and commands[1][1]=='place' and commands[1][2]==2 and commands[1][4]==1)
print('pre90: existing placement, conflicting clone, and free clone passed')
