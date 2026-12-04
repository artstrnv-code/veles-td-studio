"""Check original Primal assets and scene links without requiring Rust."""
import contextlib, io, json, tomllib
from pathlib import Path
from PIL import Image, ImageDraw
from check_pre84_1_graphics import validate_pam, labels_and_stops, convert, reference_for, render_frame
ROOT = Path(__file__).resolve().parents[1]
P = ROOT/'projects/pvz_playtest'

def read(p): return tomllib.loads(p.read_text(encoding='utf-8'))

def main():
    atlas = {v['id']:v for v in read(P/'assets/animations/atlas.toml')['region']}
    profiles = {v['definition']:v for v in read(P/'assets/animations/catalog.toml')['animation']}
    entities = {f.stem:read(f) for f in (P/'entities').glob('*.toml')}
    keys = ('primal_peashooter','primal_sunflower','primal_wallnut','primal_potato_mine','primal_food_mine','primal_rock','primal_rock_hit','primal_mine_blast','jurassic_browncoat')
    seen, images, frames = set(), {}, {}
    for key in keys:
        profile=profiles[key]; path=P/profile['pam']; data=json.loads(path.read_text())
        if path not in seen:
            with contextlib.redirect_stdout(io.StringIO()):
                assert convert(P/'source_pam'/(path.name.removesuffix('_original.pam.json').upper()+'.PAM')) == data
            seen.add(path);validate_pam(data,atlas)
        for clip in profile['states'].values():
            start,end=labels_and_stops(data['main_sprite']['frame'],clip);assert start<end
        names={s['name'] for s in data['sprite']};assert set(profile['hidden_sprites'])<=names
        for i in data['image']:
            region=atlas[i['name']];tex=region['texture']
            if tex not in images: images[tex]=Image.open(P/'assets'/tex).convert('RGBA')
            x,y,w,h=region['rect'];tw,th=images[tex].size;assert min(x,y)>=0 and min(w,h)>0 and x+w<=tw and y+h<=th
        if key in ('primal_peashooter','primal_sunflower','primal_wallnut','primal_potato_mine','primal_rock','jurassic_browncoat'):
            ref=reference_for(data,profile,atlas,images);clip=profile['states'].get('armed',profile['initial_clip']);start,_=labels_and_stops(data['main_sprite']['frame'],clip);im=render_frame(ref,start);assert im.getbbox();frames[key]=im.crop(im.getbbox())
    for key in ('jurassic_conehead','jurassic_buckethead'):
        assert entities[key]['visual']['animation_profile']=='jurassic_browncoat'
        armor=entities[key]['components']['armor'];data=json.loads((P/profiles['jurassic_browncoat']['pam']).read_text());names={s['name'] for s in data['sprite']};assert {armor[k] for k in ('intact','damaged','critical')}<=names
    assert entities['primal_wallnut']['resistances']['crush']==80
    assert entities['primal_potato_mine']['components']['plant_food']['clone_definition']=='primal_food_mine'
    assert 'claim_grid_cell' in entities['primal_food_mine']['components']
    assert all(k in entities['dino_pterodactyl']['components']['dinosaur_behavior']['carry_definitions'] for k in ('jurassic_browncoat','jurassic_conehead','jurassic_buckethead'))
    for key,e in entities.items():
        for comp in e.get('components',{}):assert (P/'components'/f'{comp}.lua').is_file(),(key,comp)
        if 'inventory' in e:assert (P/e['inventory']['icon']).is_file(),key
    for n in (29,30):
        s=read(P/'scenes'/f'level_{n}.toml');assert s['rules']['victory'] and s['rules']['defeat'];assert s['visual']['background'];assert s['inventory']['slots']==len(s['inventory']['entities']);assert all(k in entities and 'inventory' in entities[k] for k in s['inventory']['entities']);assert all(o['definition'] in entities for wave in s['waves'] for o in wave['spawns'])
    import sys
    if len(sys.argv)>1:
        sheet=Image.new('RGB',(900,520),(38,49,52));draw=ImageDraw.Draw(sheet)
        for i,(key,im) in enumerate(frames.items()):
            im.thumbnail((250,210));x=i%3*300;y=i//3*260;sheet.paste(im,(x+(300-im.width)//2,y+10+(210-im.height)//2),im);draw.text((x+15,y+230),key,fill='white')
        sheet.save(sys.argv[1])
    print(f'Validated {len(seen)} original PAMs, {len(keys)} profiles, {len(images)} textures, {len(entities)} entities and both new scenes.')
if __name__=='__main__':main()
