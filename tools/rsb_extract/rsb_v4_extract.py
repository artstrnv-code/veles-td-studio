"""Extract selected RSG groups from an original RSB v4 or its ordered chunks.
Example: python rsb_v4_extract.py --out extracted --group PlantSunflower_Common
         --group PlantSunflower_1536 --group __MANIFESTGROUP__ xaa xab xac ...
Only extracts raw resources; PAM conversion and texture decode are separate.
"""
from pathlib import Path, PureWindowsPath
import argparse
import bisect
import struct
import zlib


def words(data, offset=0):
    return struct.unpack_from('<' + 'I' * ((len(data)-offset)//4), data, offset)


class SplitRSB:
    """Random access across byte-exact split parts without joining a large file."""
    def __init__(self, paths):
        self.files = [Path(p).open('rb') for p in paths]
        self.ends = [0]
        for f in self.files:
            self.ends.append(self.ends[-1] + f.seek(0, 2))
        header = words(self.read(0, 112))
        if header[:2] != (0x72736231, 4):
            raise ValueError('Expected little-endian RSB v4 (1bsr)')
        count, start, stride = header[10:13]
        table = self.read(start, count*stride)
        self.groups = {}
        for i in range(count):
            row = table[i*stride:(i+1)*stride]
            name = row[:128].split(b'\0',1)[0].decode('utf8')
            offset, length = words(row,128)[:2]
            if offset+length > self.ends[-1]:
                raise ValueError(f'Incomplete source: {name} exceeds supplied parts')
            self.groups[name] = offset, length

    def read(self, offset, length):
        if not 0 <= offset <= offset+length <= self.ends[-1]:
            raise ValueError('Read outside supplied parts')
        result = bytearray()
        while length:
            i = bisect.bisect_right(self.ends,offset)-1
            n = min(length,self.ends[i+1]-offset)
            self.files[i].seek(offset-self.ends[i])
            chunk = self.files[i].read(n)
            if len(chunk)!=n:
                raise EOFError('Truncated RSB part')
            result.extend(chunk)
            length -= n
            offset += n
        return bytes(result)

    def close(self):
        for f in self.files:
            f.close()

    def extract(self, group):
        """Yield (path, raw bytes, PTX metadata) from one packet."""
        packet = self.read(*self.groups[group]); h = words(packet[:80])
        if h[0] != 0x72736770:
            raise ValueError(f'Invalid RSG packet: {group}')
        table = words(packet[h[19]:h[19]+h[18]])
        prefix = ''; branches = {}; i = 0; buffers = {}
        while i < len(table):
            if i in branches:
                prefix = branches.pop(i)
            value = table[i]; i += 1
            char, branch = value & 255, value >> 8
            if branch:
                branches[branch] = prefix
            if char:
                prefix += chr(char); continue
            kind, offset, size = table[i:i+3]; i += 3
            if kind not in (0,1):
                raise ValueError(f'Unknown RSG resource kind: {kind}')
            extra = table[i:i+5] if kind else (); i += len(extra)
            if kind not in buffers:
                at,packed,raw = h[10:13] if kind else h[6:9]
                data = packet[at:at+packed]
                data = zlib.decompress(data) if raw and h[4]&(1 if kind else 2) else data
                if raw and len(data)!=raw:
                    raise ValueError('RSG payload size mismatch')
                buffers[kind]=data
            payload = buffers[kind][offset:offset+size]
            if len(payload)!=size:
                raise ValueError('RSG resource exceeds packet payload')
            yield prefix,payload,extra
            prefix=''


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('parts',nargs='+',type=Path,help='All parts in original byte order')
    parser.add_argument('--group',action='append',default=[],help='Exact group name (repeatable)')
    parser.add_argument('--list',action='store_true',help='List group names')
    parser.add_argument('--out',type=Path,default=Path('extracted'))
    args=parser.parse_args(); rsb=SplitRSB(args.parts)
    try:
        if args.list:
            print('\n'.join(rsb.groups))
        for group in args.group:
            for name,data,extra in rsb.extract(group):
                rel=PureWindowsPath(name)
                if rel.anchor or '..' in rel.parts:
                    raise ValueError(f'Unsafe resource path: {name}')
                target=args.out/group/Path(*rel.parts)
                target.parent.mkdir(parents=True,exist_ok=True); target.write_bytes(data)
                print(f'{group}/{name}: {len(data)} bytes', f'PTX metadata={extra}' if extra else '')
    finally:
        rsb.close()

if __name__=='__main__':
    main()
