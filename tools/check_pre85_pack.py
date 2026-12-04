"""Static checks for the Jurassic pack. Does not substitute for a Rust build."""
import contextlib
import io
import json
import tomllib
from pathlib import Path
from PIL import Image
from check_pre84_1_graphics import validate_pam, labels_and_stops, convert

ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT / 'projects/pvz_playtest'
ANIM = PROJECT / 'assets/animations'
KEYS = ('dino_raptor', 'dino_stegosaurus', 'dino_pterodactyl', 'dino_rex',
        'dino_ankylosaurus', 'perfume_shroom', 'perfume_cloud')

def read(path):
    return tomllib.loads(path.read_text(encoding='utf-8'))


def main():
    regions = read(ANIM / 'atlas.toml')['region']
    atlas = {r['id']: r for r in regions}
    assert len(atlas) == len(regions)
    profiles = read(ANIM / 'catalog.toml')['animation']
    catalog = {p['definition']: p for p in profiles}
    assert len(profiles) == len(catalog)
    entities = {p.stem: read(p) for p in (PROJECT / 'entities').glob('*.toml')}
    assert len(entities) >= 144
    sizes = {}
    for key in KEYS:
        profile = catalog[key]
        path = PROJECT / profile['pam']
        pam = json.loads(path.read_text())
        source = PROJECT / 'source_pam' / (path.name.removesuffix('_original.pam.json').upper() + '.PAM')
        with contextlib.redirect_stdout(io.StringIO()):
            assert convert(source) == pam, source
        validate_pam(pam, atlas)
        for clip in [profile['initial_clip'], *profile['states'].values()]:
            start, end = labels_and_stops(pam['main_sprite']['frame'], clip)
            assert end > start, (key, clip)
        for image in pam['image']:
            r = atlas[image['name']]
            if r['texture'] not in sizes:
                with Image.open(PROJECT / 'assets' / r['texture']) as texture:
                    sizes[r['texture']] = texture.size
            x, y, w, h = r['rect'];tw, th = sizes[r['texture']]
            assert x >= 0 and y >= 0 and w > 0 and h > 0 and x+w <= tw and y+h <= th
        entity = entities[key]
        for component in entity.get('components', {}):
            assert (PROJECT / 'components' / f'{component}.lua').is_file()
        if key.startswith('dino_'):
            assert entity['faction'] == 'neutral' and not entity['metadata']['inventory']
            assert {'idle', 'charmed', 'action', 'action_charmed', 'enter', 'exit', 'exit_charmed', 'charm'} <= profile['states'].keys()
    assert entities['perfume_shroom']['inventory']['cost'] == 150
    assert (PROJECT / entities['perfume_shroom']['inventory']['icon']).is_file()
    assert entities['perfume_shroom']['components']['lane_charm']['effect'] in entities
    for path in PROJECT.rglob('*.toml'):
        read(path)
    for path in sorted((PROJECT / 'scenes').glob('level_*.toml')):
        scene = read(path)
        for entry in scene.get('objects', []):
            assert entry['definition'] in entities, (path, entry)
        for wave in scene.get('waves', []):
            for entry in wave.get('spawns', []):
                assert entry['definition'] in entities, (path, entry)
        for item in scene.get('inventory', {}).get('entities', []):
            assert 'inventory' in entities[item], (path, item)
        if int(path.stem.split('_')[-1]) >= 25:
            assert 'perfume_shroom' in scene['inventory']['entities']
            assert 'hypnoshroom' in scene['inventory']['entities']
            assert scene['inventory']['slots'] == len(scene['inventory']['entities'])
    print(f"Validated {len(KEYS)} original PAMs/profiles, {len(sizes)} new atlas textures, all {len(entities)} entities and {len(list((PROJECT / 'scenes').glob('level_*.toml')))} scenes.")

if __name__ == '__main__':
    main()
