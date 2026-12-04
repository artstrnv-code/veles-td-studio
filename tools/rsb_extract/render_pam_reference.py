"""Offline PAM geometry reference, independent of Bevy (Python 3.11 + Pillow).
Run from any directory: python tools/rsb_extract/render_pam_reference.py
Uses the same normalized affine convention as AnimationPlayer, with Pillow's
inverse affine sampler. Original binary conversion is performed separately.
"""
from pathlib import Path
import json
import tomllib
import math
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2] / "projects/pvz_demo"
IDENTITY = (1, 0, 0, 1, 0, 0)


def compose(p, q):
    a, b, c, d, x, y = p
    e, f, g, h, u, v = q
    return (a*e+c*f, b*e+d*f, a*g+c*h, b*g+d*h, a*u+c*v+x, b*u+d*v+y)


def bake(sprite):
    active, frames = {}, []
    for n, frame in enumerate(sprite['frame']):
        for item in frame['remove']:
            active.pop(item['index'], None)
        for item in frame['append']:
            active[item['index']] = dict(item, transform=IDENTITY, color=[1]*4, start=n)
        for item in frame['change']:
            active[item['index']].update(item)
        frames.append([dict(layer) for _, layer in sorted(active.items())])
    return frames


class Reference:
    def __init__(self, name, hidden):
        self.data = json.loads((ROOT/'content/animations'/f'{name}.pam.json').read_text())
        self.main = self.data['main_sprite']
        self.frames = bake(self.main)
        self.children = [bake(s) for s in self.data['sprite']]
        self.hidden = set(hidden)
        manifest = tomllib.loads((ROOT/'content/atlas_manifest_exact.toml').read_text())
        atlases, self.parts = {}, {}
        for region in manifest['region']:
            key = region['texture']
            if key not in atlases:
                atlases[key] = Image.open(ROOT/'assets'/key).convert('RGBA')
            x,y,w,h = region['rect']
            self.parts[region['id']] = (atlases[key].crop((x,y,x+w,y+h)), region['logical_size'])

    def collect(self, frame, layers, matrix=IDENTITY, color=(1,1,1,1), fps=30):
        for layer in layers:
            m = compose(matrix, layer['transform'])
            tint = tuple(a*b for a,b in zip(color, layer['color']))
            index = layer['resource']
            if layer['sprite']:
                child = self.data['sprite'][index]
                if child['name'] in self.hidden:
                    continue
                n = layer.get('sprite_frame_number', int(max(0,frame-layer['start'])*child['frame_rate']/fps*layer.get('time_scale',1)))
                n %= len(self.children[index])
                yield from self.collect(n, self.children[index][n], m, tint, child['frame_rate'])
            else:
                image = self.data['image'][index]
                yield image['name'], compose(m,image['transform']), tint

    def render(self, n):
        canvas = Image.new('RGBA',(440,440))
        for name,m,color in self.collect(n,self.frames[n],fps=self.main['frame_rate']):
            part,(w,h) = self.parts[name]
            a,b,c,d,x,y = m
            det = a*d-b*c
            if abs(det)<1e-9 or color[3]<=0:
                continue
            # Map destination pixels back to crop coordinates (logical-size units).
            sx,sy = part.width/w,part.height/h
            inv = (d/det*sx,-c/det*sx,(c*y-d*x)/det*sx,
                   -b/det*sy,a/det*sy,(b*x-a*y)/det*sy)
            src = Image.merge('RGBA', tuple(ch.point(lambda value: round(value*factor)) for ch,factor in zip(part.split(),color)))
            canvas.alpha_composite(src.transform(canvas.size,Image.Transform.AFFINE,inv,Image.Resampling.BICUBIC))
        return canvas


def main():
    catalog = tomllib.loads((ROOT/'content/animations/original_combat.toml').read_text())['animation']
    out = ROOT/'render_reference'
    out.mkdir(exist_ok=True)
    for i,name in enumerate(('peashooter_original','zombie_tutorial')):
        ref=Reference(name,catalog[i]['hidden_sprites'])
        ref.render(0).save(out/f'idle_{name}.png')
        if i==1:
            # All frames in a complete authored walk cycle, both with/without cone.
            for cone in (False,True):
                if cone:ref.hidden.discard('zombie_armor_cone_norm')
                frames=[ref.render(n) for n in range(63,153)]
                # Fixed crop, preserves relative movement; no per-frame centering.
                bounds=[im.getbbox() for im in frames if im.getbbox()]
                box=(min(b[0] for b in bounds),min(b[1] for b in bounds),max(b[2] for b in bounds),max(b[3] for b in bounds))
                cropped=[im.crop(box) for im in frames]
                # Opaque background prevents GIF disposal/transparency artifacts.
                bgframes=[]
                for im in cropped:
                    bg=Image.new('RGBA',im.size,(45,74,43,255));bg.alpha_composite(im);bgframes.append(bg.convert('RGB'))
                label='conehead' if cone else 'browncoat'
                bgframes[0].save(out/f'{label}_walk.gif',save_all=True,append_images=bgframes[1:],duration=[33,33,34]*30,loop=0,disposal=2)
    print('Offline reference generated: both idle poses and two 90-frame walk cycles.')

if __name__=='__main__':
    main()
