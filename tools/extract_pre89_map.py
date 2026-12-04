"""Extract selected original UI art from the user's RSB; run from project root.
No full-size RSB concatenation is needed. Records the exact source region IDs.
"""
import ctypes
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from PIL import Image
sys.path.insert(0, 'tools/rsb_extract')
from rsb_v4_extract import SplitRSB
from rton_manifest import Rton

OUT = Path('projects/pvz_playtest/assets/textures/campaign')
REFERENCE = Path('projects/pvz_playtest/reference/pre89_map_manifest.json')
SELECTION = [('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND1', 'map_modern_1'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND2', 'map_modern_2'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND3', 'map_modern_3'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND9', 'map_modern_9'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND10', 'map_modern_10'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND24', 'map_modern_24'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND26', 'map_modern_26'), ('WorldMap_Modern_768', 'IMAGE_WORLDMAP_MODERN_ISLAND29', 'map_modern_29'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND2', 'map_special_2'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND5', 'map_special_5'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND10', 'map_special_10'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND24', 'map_special_24'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND27', 'map_special_27'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND34', 'map_special_34'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND39', 'map_special_39'), ('WorldMap_Eighties_768', 'IMAGE_WORLDMAP_EIGHTIES_ISLAND43', 'map_special_43'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND1', 'map_dino_1'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND2', 'map_dino_2'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND3', 'map_dino_3'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND11', 'map_dino_11'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND14', 'map_dino_14'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND18', 'map_dino_18'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND25', 'map_dino_25'), ('WorldMap_Dino_768', 'IMAGE_WORLDMAP_DINO_ISLAND29', 'map_dino_29')]

def main(parts):
    if not parts:
        raise SystemExit('usage: python tools/extract_pre89_map.py PART1 PART2 ...')
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        lib = str(Path(tmp) / 'etc.so')
        subprocess.run(['gcc','-shared','-fPIC','-O2','tools/rsb_extract/etc1_decode.c','-o',lib],check=True)
        decode = ctypes.CDLL(lib).decode_etc1_a8
        decode.argtypes = [ctypes.c_void_p,ctypes.c_int,ctypes.c_int,ctypes.c_void_p]
        decode.restype = None
        rsb = SplitRSB(parts)
        try:
            manifest = next(Rton(d).obj() for p,d,e in rsb.extract('__MANIFESTGROUP__') if p.endswith('.RTON'))
            groups = {g['id']:g for g in manifest['groups'] if g.get('id')}
            atlases = {}
            records = []
            for group, resource, name in SELECTION:
                entries = {x['id']:x for x in groups[group]['resources']}
                item = entries[resource]
                parent = entries[item['parent']]
                path = parent['path'].upper()+'.PTX'
                key = (group,path)
                if key not in atlases:
                    raw, meta = next((d,e) for p,d,e in rsb.extract(group) if p.upper()==path)
                    w,h = meta[-2:]
                    if len(raw)==w*h*3//2:
                        buf = ctypes.create_string_buffer(w*h*4)
                        decode(raw,w,h,buf)
                        atlases[key] = Image.frombytes('RGBA',(w,h),buf.raw)
                    elif len(raw)==w*h*4:
                        # Uncompressed 32-bit atlas, stored in BGRA order.
                        atlases[key] = Image.frombytes('RGBA',(w,h),raw,'raw','BGRA')
                    else:
                        raise ValueError(f'Unsupported PTX size: {group}/{path}: {len(raw)}')
                x,y,w,h = (item[k] for k in ('ax','ay','aw','ah'))
                atlas = atlases[key]
                assert 0<=x<x+w<=atlas.width and 0<=y<y+h<=atlas.height
                file = OUT/(name+'.png')
                atlas.crop((x,y,x+w,y+h)).save(file)
                records.append({'group':group,'resource':resource,'atlas':path,'rect':[x,y,w,h],'file':str(file)})
                print(file.name, resource, w,h)
            REFERENCE.write_text(json.dumps(records,indent=2)+'\n')
        finally:
            rsb.close()

if __name__=='__main__':
    main(sys.argv[1:])
