"""Validate original PAM integration without Rust or the interactive Creator.

Usage: python tools/check_pre84_1_graphics.py
Optional: --preview path.png renders sample frames with the offline affine
reference (requires Pillow). Does not execute the Rust animation runtime.
"""
from pathlib import Path
import argparse
import contextlib
import io
import json
import math
import sys
import tomllib

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT / 'projects/pvz_playtest'
sys.path.insert(0, str(ROOT / 'tools/rsb_extract'))
from pam_convert import convert
from render_pam_reference import Reference, bake, IDENTITY

# Only new profiles: previous content is validated for file and atlas integrity
# but older hand-authored animation adaptations need not match raw binary PAM.
PROFILES = (
    'discotron', 'disco_jetpack', 'disco_jetpack_ally', 'bug_zombie',
    'bug_passenger', 'bug_passenger_ally', 'zcorp_consultant',
    'zcorp_helpdesk', 'zcorp_helpdesk_ally', 'zcorp_helpdesk_drop',
    'chicken_wrangler', 'weasel_hoarder', 'zombie_chicken',
    'zombie_chicken_ally', 'ice_weasel', 'ice_weasel_ally', 'hypnoshroom',
)
EFFECTS = (
    'HYPNO_ZOMBIE_EFFECT', 'ZOMBIE_CHICKEN_SHOCK',
    'ZOMBIE_CORPORATE_CONSULTANT_EFFECT',
    'ZOMBIE_CORPORATE_HELPDESK_PROJECTILE',
    'ZOMBIE_CORPORATE_HELPDESK_LAPTOP_EXPLODE',
)


def read_toml(path):
    return tomllib.loads(path.read_text(encoding='utf-8'))


def labels_and_stops(frames, name):
    labels = {f['label']: i for i, f in enumerate(frames) if 'label' in f}
    start = labels[name]
    end = min([i for i in labels.values() if i > start] + [len(frames)])
    return start, next((i + 1 for i in range(start, end) if frames[i].get('stop')), end)


def validate_pam(j, atlas):
    # Check the exact invariants expected by Rust's PAM import/bake path.
    for image in j['image']:
        assert image['name'] in atlas, image['name']
        assert len(image['transform']) in (2, 3, 6)
        assert all(math.isfinite(x) for x in image['transform'])
    for timeline in [*j['sprite'], j['main_sprite']]:
        assert timeline['frame_rate'] > 0 and timeline['frame'], timeline['name']
        active = set()
        for f in timeline['frame']:
            for item in f['remove']:
                assert item['index'] >= 0
                active.discard(item['index'])
            for item in f['append']:
                assert item['index'] >= 0
                limit = len(j['sprite']) if item['sprite'] else len(j['image'])
                assert 0 <= item['resource'] < limit
                assert item.get('time_scale', 1) >= 0
                active.add(item['index'])
            for item in f['change']:
                assert item['index'] in active, (timeline['name'], item['index'])
                assert item.get('sprite_frame_number', 0) >= 0
                if 'transform' in item:
                    assert len(item['transform']) == 6
                    assert all(math.isfinite(x) for x in item['transform'])
                if 'color' in item:
                    assert len(item['color']) == 4
                    assert all(math.isfinite(x) for x in item['color'])


def reference_for(j, profile, atlas, images):
    ref = Reference.__new__(Reference)
    ref.data, ref.main = j, j['main_sprite']
    ref.frames = bake(ref.main)
    ref.children = [bake(s) for s in j['sprite']]
    ref.hidden = set(profile.get('hidden_sprites', []))
    ref.parts = {}
    for image in j['image']:
        r = atlas[image['name']]
        x, y, w, h = r['rect']
        part = images[r['texture']].crop((x, y, x + w, y + h))
        ref.parts[image['name']] = part, r['logical_size']
    return ref


def render_frame(ref, n):
    # Use an expanded, translated canvas: large flyers can extend beyond the
    # nominal 390-unit stage. Do not clip the artwork at y=0.
    canvas = Image.new('RGBA', (760, 760))
    for name, m, color in ref.collect(
        n, ref.frames[n], matrix=(1, 0, 0, 1, 180, 180),
        fps=ref.main['frame_rate'],
    ):
        part, (w, h) = ref.parts[name]
        a, b, c, d, x, y = m
        det = a*d - b*c
        if abs(det) < 1e-9 or color[3] <= 0:
            continue
        sx, sy = part.width/w, part.height/h
        inv = (d/det*sx, -c/det*sx, (c*y-d*x)/det*sx,
               -b/det*sy, a/det*sy, (b*x-a*y)/det*sy)
        src = Image.merge('RGBA', tuple(
            ch.point(lambda value, factor=factor: max(0, min(255, round(value*factor))))
            for ch, factor in zip(part.split(), color)
        ))
        canvas.alpha_composite(src.transform(canvas.size, Image.Transform.AFFINE, inv,
                                            Image.Resampling.BICUBIC))
    return canvas


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--preview', type=Path)
    args = parser.parse_args()
    manifest = read_toml(PROJECT/'assets/animations/atlas.toml')['region']
    atlas = {r['id']: r for r in manifest}
    assert len(atlas) == len(manifest), 'duplicate region IDs'
    images = {}
    for r in manifest:
        path = PROJECT/'assets'/r['texture']
        if r['texture'] not in images:
            images[r['texture']] = Image.open(path).convert('RGBA')
        w, h = images[r['texture']].size
        x, y, rw, rh = r['rect']
        assert min(x, y) >= 0 and min(rw, rh) > 0 and x+rw <= w and y+rh <= h, r
        assert min(r.get('logical_size', [rw, rh])) > 0
    all_profiles = read_toml(PROJECT/'assets/animations/catalog.toml')['animation']
    catalog = {p['definition']: p for p in all_profiles}
    assert len(catalog) == len(all_profiles), 'duplicate animation definition IDs'
    for path in PROJECT.rglob('*.toml'):
        read_toml(path)
    assets = {}
    for k in PROFILES:
        profile = catalog[k]
        path = PROJECT/profile['pam']
        if path not in assets:
            j = json.loads(path.read_text())
            validate_pam(j, atlas)
            raw = PROJECT/'source_pam'/(path.name.removesuffix('_original.pam.json').upper()+'.PAM')
            with contextlib.redirect_stdout(io.StringIO()):
                assert convert(raw) == j, raw
            assets[path] = j
        j = assets[path]
        sprites = {s['name'] for s in j['sprite']}
        assert set(profile.get('hidden_sprites', [])) <= sprites, k
        frames = j['main_sprite']['frame']
        for label in [profile['initial_clip'], *profile['states'].values()]:
            labels_and_stops(frames, label)
        entity = read_toml(PROJECT/'entities'/f'{k}.toml')
        special = entity.get('components', {}).get('special_zombie', {})
        assert set(special.get('hide_after_release', [])) <= sprites
        if 'melee_attack' in entity.get('components', {}):
            start, end = labels_and_stops(frames, profile['states']['attack'])
            marker_frames = [m['frame'] for m in profile['frame_events'] if m['name'] == 'bite']
            assert marker_frames and len(marker_frames) == len(set(marker_frames))
            assert all(start <= f < end for f in marker_frames)
        if 'inventory' in entity:
            assert (PROJECT/entity['inventory']['icon']).is_file()
    for name in EFFECTS:
        path = PROJECT/'assets/animations'/f'{name.lower()}_original.pam.json'
        j = json.loads(path.read_text())
        validate_pam(j, atlas)
        with contextlib.redirect_stdout(io.StringIO()):
            assert convert(PROJECT/'source_pam'/f'{name}.PAM') == j
        assets[path] = j
    print(f'Validated {len(PROFILES)} profiles, {len(assets)} original PAMs, '
          f'{len(atlas)} atlas regions, {len(images)} texture files, all project TOML.')

    if args.preview:
        # The sheet is an offline reference, not a screenshot of the game.
        keys = ('discotron', 'disco_jetpack', 'bug_zombie', 'bug_passenger',
                'zcorp_consultant', 'zcorp_helpdesk', 'zcorp_helpdesk_drop',
                'chicken_wrangler', 'weasel_hoarder', 'zombie_chicken',
                'ice_weasel', 'hypnoshroom')
        sheet = Image.new('RGB', (1040, 820), '#e8e9e2')
        draw = ImageDraw.Draw(sheet)
        draw.text((16, 12), 'VelesTDstudio pre84.1 | original PAM reference frames', fill='#202620')
        for i, k in enumerate(keys):
            profile = catalog[k]
            j = assets[PROJECT/profile['pam']]
            ref = reference_for(j, profile, atlas, images)
            start, end = labels_and_stops(ref.main['frame'], profile['initial_clip'])
            n = min(start+8, end-1)
            frame = render_frame(ref, n)
            box = frame.getbbox()
            assert box, (k, n, 'empty representative frame')
            cropped = frame.crop(box)
            cropped.thumbnail((236, 218))
            x, y = (i%4)*260, 30+(i//4)*260
            draw.rectangle((x+6,y+4,x+254,y+250), outline='#c4c7bc', width=1)
            draw.text((x+12,y+10), k, fill='#202620')
            sheet.paste(cropped,(x+(260-cropped.width)//2,y+27+(218-cropped.height)//2),cropped)
        args.preview.parent.mkdir(parents=True, exist_ok=True)
        sheet.save(args.preview)
        print('Rendered 12 representative frames:', args.preview)


if __name__ == '__main__':
    main()
