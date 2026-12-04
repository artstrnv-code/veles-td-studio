"""Offline research tool: infer candidate PAM-to-atlas regions.

Requirements (only for running this research tool): pillow, numpy, scipy, opencv-python.
This tool does NOT claim to recover authoritative original texture metadata.
It uses alpha connected components and a global minimum-cost assignment by
PAM image dimensions, which is reliable for isolated sprites but ambiguous
when several image sizes are similar. Review the generated contact sheet.

Example:
  python tools/analyze_atlas.py \
    --pam projects/pvz_demo/content/animations/peashooter.pam.json \
    --low projects/pvz_demo/assets/atlases/PlantPeashooter_768_00.png \
    --high projects/pvz_demo/assets/atlases/PlantPeashooter_1536_00.png \
    --output projects/pvz_demo/content/atlas_manifest.toml \
    --audit projects/pvz_demo/content/atlas_debug
"""
import argparse
import csv
import json
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.optimize import linear_sum_assignment


def components(image_path):
    rgba = np.array(Image.open(image_path).convert('RGBA'))
    _, _, stats, _ = cv2.connectedComponentsWithStats(
        (rgba[:, :, 3] > 0).astype('uint8'), 8
    )
    # Keep all actual alpha islands, including the tiny 3x3 and 3x8 fragments.
    entries = []
    for x, y, w, h, area in stats[1:]:
        if area > 0:
            entries.append((int(x), int(y), int(w), int(h), int(area)))
    return entries


def assign_sizes(images, low_components):
    dimensions = np.array([im['size'] for im in images], dtype=float)
    measured = np.array([[c[2], c[3]] for c in low_components], dtype=float)
    # The archival PNG is scaled relative to the PAM's logical image size.
    # Search the best global scaling factor rather than hard-coding one.
    best = None
    for scale in np.arange(0.45, 0.85, 0.001):
        errors = np.square(dimensions[:, None, :] * scale - measured[None, :, :]).sum(axis=-1)
        row, column = linear_sum_assignment(errors)
        loss = float(np.sum(errors[row, column]))
        if best is None or loss < best[0]:
            best = (loss, float(scale), row, column, errors)
    _, scale, row, column, errors = best
    return scale, dict(zip(map(int, row), map(int, column))), errors


def high_matches(low_path, high_path, low_components, high_components):
    """Identify same artwork after independently repacked 768/1536 sheets.

    Compare color/alpha sprites in normalized local bounding boxes, not atlas
    coordinates (the packer rearranges sprites between resolutions).
    """
    low_rgba = np.array(Image.open(low_path).convert('RGBA'))
    high_rgba = np.array(Image.open(high_path).convert('RGBA'))

    def feature(image, c):
        x, y, w, h, _ = c
        crop = image[y:y+h, x:x+w]
        return cv2.resize(crop, (32, 32), interpolation=cv2.INTER_AREA).astype(float) / 255.0

    low_features = [feature(low_rgba, c) for c in low_components]
    high_features = [feature(high_rgba, c) for c in high_components]
    cost = np.zeros((len(low_components), len(high_components)))
    for i, a in enumerate(low_components):
        for j, b in enumerate(high_components):
            # Aspect ratio and RGBA differences are complementary signals.
            expected = np.array(a[2:4], float) * 2
            actual = np.array(b[2:4], float)
            size_error = np.sum(np.square((expected - actual) / np.maximum(expected, 4)))
            color_error = np.mean(np.square(low_features[i] - high_features[j]))
            cost[i, j] = color_error * 40 + size_error * 5
    r, c = linear_sum_assignment(cost)
    return dict(zip(map(int, r), map(int, c))), float(cost[r, c].max())


def main():
    parser = argparse.ArgumentParser()
    for name in ('pam', 'low', 'high', 'output', 'audit'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    pam = json.loads(args.pam.read_text(encoding='utf-8'))
    images = pam['image']
    low = components(args.low)
    high = components(args.high)
    if len(images) != len(low) or len(low) != len(high):
        raise ValueError(f'Component count differs: PAM={len(images)}, low={len(low)}, high={len(high)}. Manual review required.')
    scale, mapping, costs = assign_sizes(images, low)
    high_map, max_pair_error = high_matches(args.low, args.high, low, high)
    if max_pair_error > 2.0:
        raise ValueError(f'High-resolution visual matching is uncertain: max cost={max_pair_error:.2f}')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.audit.mkdir(parents=True, exist_ok=True)
    lines = [
        '# EXPERIMENTAL: PAM image ID -> alpha-tight region inferred by assignment.',
        '# Pixel bounds are measured; image-ID matching is NOT independently verified.',
        '# Original atlas packer metadata and transparent margins are not recovered.',
        f'# PAM images: {len(images)}; inferred low-resolution scale: {scale:.3f}',
        '# Rendering may contain misplaced or incorrectly sized parts.',
        ''
    ]
    audit_rows = []
    visual = Image.open(args.high).convert('RGBA')
    sheet = Image.new('RGB', visual.size, '#222222')
    sheet.paste(visual, mask=visual.getchannel('A'))
    draw = ImageDraw.Draw(sheet)
    for image_index, low_index in sorted(mapping.items()):
        high_index = high_map[low_index]
        x, y, w, h, area = high[high_index]
        name = images[image_index]['name']
        error = float(np.sqrt(costs[image_index, low_index]))
        # Global assignment may be unstable among similar small sprites.
        alternatives = sorted(float(a) for a in costs[image_index])
        margin = float(np.sqrt(alternatives[1]) - np.sqrt(alternatives[0])) if len(alternatives) > 1 else 0
        lines.extend([
            '[[region]]',
            f'id = {json.dumps(name)}',
            f'texture = {json.dumps("atlases/PlantPeashooter_1536_00.png")}',
            f'rect = [{x}, {y}, {w}, {h}]',
            f'logical_size = [{images[image_index]["size"][0]}, {images[image_index]["size"][1]}]',
            ''
        ])
        audit_rows.append(dict(pam_index=image_index, resource_id=name,
            pam_width=images[image_index]['size'][0],pam_height=images[image_index]['size'][1],
            atlas_x=x,atlas_y=y,atlas_width=w,atlas_height=h,
            low_width=low[low_index][2],low_height=low[low_index][3],
            match_error_low_px=f'{error:.2f}',nearest_margin_px=f'{margin:.2f}',
            review_required='YES'))
        draw.rectangle((x, y, x+w-1, y+h-1), outline='#ffef29', width=1)
        draw.text((x+1, y+1), str(image_index), fill='#ffffff', stroke_width=1, stroke_fill='#000000')
    args.output.write_text('\n'.join(lines),encoding='utf-8')
    with (args.audit / 'peashooter_region_candidates.csv').open('w',newline='',encoding='utf-8-sig') as f:
        writer = csv.DictWriter(f,fieldnames=list(audit_rows[0]))
        writer.writeheader();writer.writerows(audit_rows)
    sheet.save(args.audit / 'peashooter_atlas_numbered.png')
    print(f'Candidate mappings: {len(mapping)}, inferred scale: {scale:.3f}, high atlas visual-pairing max cost: {max_pair_error:.3f}')
    print('Reminder: candidates are not authoritative PAM-to-atlas metadata.')

if __name__ == '__main__':
    main()
