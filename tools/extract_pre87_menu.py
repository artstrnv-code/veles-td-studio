import sys,ctypes,subprocess,pathlib,tempfile
# Run from the project root with all seven RSB parts in original order.
if len(sys.argv)<2: raise SystemExit("usage: python tools/extract_pre87_menu.py PART1 PART2 ...")
from PIL import Image
sys.path.insert(0,'tools/rsb_extract');from rsb_v4_extract import SplitRSB
from rton_manifest import Rton
temp=tempfile.TemporaryDirectory()
lib=str(pathlib.Path(temp.name)/'etc87.so')
subprocess.run(['gcc','-shared','-fPIC','-O2','tools/rsb_extract/etc1_decode.c','-o',lib],check=True)
f=ctypes.CDLL(lib).decode_etc1_a8
f.argtypes=[ctypes.c_void_p,ctypes.c_int,ctypes.c_int,ctypes.c_void_p]
r=SplitRSB(sys.argv[1:])
for p,d,e in r.extract('__MANIFESTGROUP__'):
 if p.endswith('.RTON'): m=Rton(d).obj();break
out=pathlib.Path('projects/pvz_playtest/assets/textures/campaign');out.mkdir(exist_ok=True)
for group,rid,name in [('MainMenu_Background_768','IMAGE_MAINMENU_BACKGROUND','background'),('UI_MainMenuLogo_768','IMAGE_UI_MAINMENU_PVZ2_LOGO_HORIZONTAL','logo'),('UI_MainMenu_768','IMAGE_UI_MAINMENU_BTN_BKGD','button'),('WorldMap_Modern_768','IMAGE_WORLDMAP_MODERN_ISLAND21','laboratory'),('WorldMap_Eighties_768','IMAGE_WORLDMAP_EIGHTIES_ISLAND43','special'),('WorldMap_Dino_768','IMAGE_WORLDMAP_DINO_ISLAND16','jurassic')]:
 g=next(g for g in m['groups'] if g.get('id')==group); item=next(x for x in g['resources'] if x['id']==rid); parent=next(x for x in g['resources'] if x['id']==item['parent']); path=parent['path'].upper()+'.PTX'
 p,d,e=next((p,d,e) for p,d,e in r.extract(group) if p.upper()==path); w,h=e[-2:]; assert len(d)==w*h*3//2; buf=ctypes.create_string_buffer(w*h*4);f(d,w,h,buf); x,y,aw,ah=[item[k] for k in ['ax','ay','aw','ah']];assert x+aw<=w and y+ah<=h; Image.frombytes('RGBA',(w,h),buf.raw).crop((x,y,x+aw,y+ah)).save(out/(name+'.png'));print(name,rid,aw,ah)

r.close()
