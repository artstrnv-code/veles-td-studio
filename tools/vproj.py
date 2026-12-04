#!/usr/bin/env python3
"""VPROJ v1: editable project packages. No game scripts are executed."""
from __future__ import annotations
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import sys
import tomllib
import zipfile

MAX_FILE = 128 * 1024**2
MAX_TOTAL = 2 * 1024**3
MAX_FILES = 20000
MAX_MANIFEST = 8 * 1024**2
RESERVED = {'CON', 'PRN', 'AUX', 'NUL', 'CONIN$', 'CONOUT$'} | {f'{p}{i}' for p in ('COM', 'LPT') for i in '123456789¹²³'}


def safe_name(name: str) -> str:
    """Use portable relative paths; reject Windows aliases and traversal."""
    for part in name.split('/'):
        if (not part or part in ('.', '..') or part.endswith(('.', ' '))
                or part.split('.')[0].rstrip(' ').upper() in RESERVED
                or any(ord(c) < 32 or ord(c) == 127 or c in '\\:<>"|?*' for c in part)):
            raise ValueError(f'Unsafe path: {name!r}')
    return name


def unique_paths(names):
    seen = {}
    for name in names:
        safe_name(name)
        parts = name.split('/')
        for i in range(1, len(parts)+1):
            prefix = '/'.join(parts[:i]); key = prefix.casefold()
            kind = i == len(parts)
            old = seen.get(key)
            if old and (old != (prefix, kind) or kind):
                raise ValueError(f'Conflicting package path: {name}')
            seen[key] = (prefix, kind)


def read_limited(stream, limit):
    data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError('File exceeds size limit')
    return data


def project_info(data, names):
    project = tomllib.loads(data.decode('utf-8'))
    for key in ('id', 'name'):
        if not isinstance(project.get(key), str) or not project[key].strip():
            raise ValueError(f'Missing project {key}')
    if 'campaign.toml' in names:
        entry = ('campaign', 'campaign.toml')
    else:
        scene = project.get('entry_scene')
        if not isinstance(scene, str) or safe_name(scene) not in names:
            raise ValueError('Missing entry scene')
        entry = ('scene', scene)
    return project, entry


def quote(s):
    # JSON string escapes are compatible with TOML basic strings for these values.
    return json.dumps(s, ensure_ascii=False).replace('\x7f', '\\u007f')


def manifest_bytes(project, entry, records, version, min_engine):
    lines = ['[package]', 'format = "VPROJ"', 'format_version = 1', '', '[project]',
             f'id = {quote(project["id"])}', f'name = {quote(project["name"])}', f'version = {quote(version)}',
             '', '[engine]', 'name = "Veles TD Studio"', f'min_version = {quote(min_engine)}',
             '', '[entry]', f'type = {quote(entry[0])}', f'path = {quote(entry[1])}']
    for name, size, digest in records:
        lines += ['', '[[files]]', f'path = {quote(name)}', f'size = {size}', f'sha256 = {quote(digest)}']
    return ('\n'.join(lines)+'\n').encode('utf-8')


def collect(root):
    files = []
    for path in sorted(root.rglob('*')):
        relative = path.relative_to(root)
        if path.is_symlink() or getattr(path, 'is_junction', lambda: False)():
            raise ValueError(f'Links are not supported: {relative}')
        if any(p in {'.git', 'target', 'builds', 'saves', '__pycache__'} for p in relative.parts):
            continue
        if path.is_dir():
            continue
        if not path.is_file():
            raise ValueError(f'Not a regular file: {relative}')
        if path.name.startswith('campaign-progress-') or path.suffix == '.log':
            continue
        name = safe_name(relative.as_posix())
        if name == 'manifest.toml':
            raise ValueError('Root manifest.toml is reserved by VPROJ')
        files.append((name, path))
    unique_paths(['manifest.toml', *(n for n, _ in files)])
    if len(files) + 1 > MAX_FILES:
        raise ValueError('Too many files')
    return files


def pack(root, output, version='0.1.0-alpha.1', min_engine='0.1.0-alpha.1'):
    root = Path(root).resolve(strict=True); output = Path(output).resolve()
    if output.is_relative_to(root):
        raise ValueError('Output must be outside the project')
    if output.suffix.lower() != '.vproj':
        raise ValueError('Output must end in .vproj')
    files = collect(root)
    names = {n for n, _ in files}
    with (root/'project.toml').open('rb') as stream:
        project, entry = project_info(read_limited(stream, MAX_MANIFEST), names)
    records = []; total = 0
    # Exclusive creation prevents accidentally overwriting an existing package.
    with output.open('xb') as out:
        try:
            with zipfile.ZipFile(out, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=6) as archive:
                for name, path in files:
                    with path.open('rb') as stream:
                        data = read_limited(stream, MAX_FILE)
                    total += len(data)
                    if total > MAX_TOTAL:
                        raise ValueError('Project exceeds size limit')
                    records.append((name, len(data), hashlib.sha256(data).hexdigest()))
                    archive.writestr(name, data)
                manifest = manifest_bytes(project, entry, records, version, min_engine)
                if len(manifest) > MAX_MANIFEST or total + len(manifest) > MAX_TOTAL:
                    raise ValueError('Manifest or project exceeds size limit')
                archive.writestr('manifest.toml', manifest)
        except BaseException:
            out.close(); output.unlink(); raise
    return len(records)


def check_archive(archive):
    infos = archive.infolist()
    if len(infos) > MAX_FILES:
        raise ValueError('Too many entries')
    unique_paths([i.filename for i in infos])
    for i in infos:
        mode = stat.S_IFMT(i.external_attr >> 16)
        if i.is_dir() or mode not in (0, stat.S_IFREG) or i.flag_bits & 1 or i.file_size > MAX_FILE:
            raise ValueError(f'Unsupported archive entry: {i.filename}')
    if sum(i.file_size for i in infos) > MAX_TOTAL:
        raise ValueError('Package exceeds size limit')
    with archive.open('manifest.toml') as stream:
        manifest = tomllib.loads(read_limited(stream, MAX_MANIFEST).decode('utf-8'))
    if manifest.get('package') != {'format': 'VPROJ', 'format_version': 1}:
        raise ValueError('Unsupported VPROJ format')
    records = manifest['files']; names = [r['path'] for r in records]
    unique_paths(['manifest.toml', *names])
    if set(names) != {i.filename for i in infos} - {'manifest.toml'}:
        raise ValueError('Manifest file list does not match ZIP')
    for r in records:
        if type(r['size']) is not int or r['size'] != archive.getinfo(r['path']).file_size or not re.fullmatch('[0-9a-f]{64}', r['sha256']):
            raise ValueError(f'Invalid file record: {r["path"]}')
    with archive.open('project.toml') as stream:
        project, entry = project_info(read_limited(stream, MAX_MANIFEST), set(names))
    if manifest['entry'] != dict(zip(('type','path'), entry)) or any(manifest['project'][k] != project[k] for k in ('id','name')):
        raise ValueError('Manifest and project disagree')
    return manifest


def verify(package, destination=None):
    """Validate every file; optionally extract into a new directory only."""
    with zipfile.ZipFile(package) as archive:
        manifest = check_archive(archive)
        dest = Path(destination) if destination is not None else None
        if dest is not None:
            dest.mkdir()  # Never merge with or overwrite existing files.
        try:
            for r in manifest['files']:
                with archive.open(r['path']) as stream:
                    data = read_limited(stream, MAX_FILE)
                if len(data) != r['size'] or hashlib.sha256(data).hexdigest() != r['sha256']:
                    raise ValueError(f'Checksum mismatch: {r["path"]}')
                if dest is not None:
                    target = dest / r['path']; target.parent.mkdir(parents=True, exist_ok=True)
                    with target.open('xb') as out:
                        out.write(data)
        except BaseException:
            if dest is not None:
                shutil.rmtree(dest)
            raise
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    p = sub.add_parser('pack'); p.add_argument('project'); p.add_argument('output'); p.add_argument('--version', default='0.1.0-alpha.1'); p.add_argument('--min-engine', default='0.1.0-alpha.1')
    p = sub.add_parser('unpack'); p.add_argument('package'); p.add_argument('destination')
    p = sub.add_parser('verify'); p.add_argument('package')
    args = parser.parse_args()
    try:
        if args.command == 'pack':
            print(f'Packed {pack(args.project,args.output,args.version,args.min_engine)} files: {args.output}')
        else:
            m = verify(args.package, getattr(args,'destination',None))
            print(f'Verified {len(m["files"])} files: {m["project"]["name"]} | requires engine {m["engine"]["min_version"]}')
    except (OSError, ValueError, KeyError, TypeError, zipfile.BadZipFile, NotImplementedError, RuntimeError) as exc:
        print(f'VPROJ error: {exc}', file=sys.stderr); return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
