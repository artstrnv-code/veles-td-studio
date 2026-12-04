"""Offline PvZ2 PAM v6 decoder. Extended layer flags are parsed explicitly.
The decoded JSON is consumed by the existing animation importer.
"""
import struct,json,sys
from pathlib import Path

class Reader:
 def __init__(self,a):self.a=a;self.p=0
 def read(self,n):
  if n<0 or self.p+n>len(self.a):raise ValueError(f'EOF at 0x{self.p:x} for {n} bytes')
  v=self.a[self.p:self.p+n];self.p+=n;return v
 def u8(self):return self.read(1)[0]
 def u16(self):return struct.unpack('<H',self.read(2))[0]
 def i16(self):return struct.unpack('<h',self.read(2))[0]
 def i32(self):return struct.unpack('<i',self.read(4))[0]
 def str(self):
  n=self.u16()
  if n>4096:raise ValueError(f'unreasonable string length {n} at 0x{self.p:x}')
  return self.read(n).decode('utf-8')
 def count(self):
  n=self.u8();return self.u16() if n==255 else n

def frame(reader):
    # V6 uses packed layer indexes and flags. Extended values follow escape codes.
    import math
    flag=reader.u8()
    if flag & ~0x3f: raise ValueError(f'bad frame flag {flag:x}')
    f={'remove':[],'append':[],'change':[],'command':[]}
    def index(word,mask):
        i=word&mask
        return reader.i32() if i==mask else i
    if flag&1:
        for _ in range(reader.count()): f['remove'].append({'index':index(reader.u16(),0x7ff)})
    if flag&2:
        for _ in range(reader.count()):
            word=reader.u16(); idx=index(word,0x7ff)
            res=reader.u8(); res=reader.u16() if res==255 else res
            item={'index':idx,'resource':res,'sprite':bool(word&0x8000),'additive':bool(word&0x4000)}
            if word&0x2000: item['preload_frame']=reader.i16()
            if word&0x1000: item['name']=reader.str()
            if word&0x0800: item['time_scale']=reader.i32()/65536.
            f['append'].append(item)
    if flag&4:
        for _ in range(reader.count()):
            word=reader.u16(); c={'index':index(word,0x3ff)}
            if word&0x1000:
                a,b,cross,d=[reader.i32()/65536. for _ in range(4)]; m=[a,cross,b,d]
            elif word&0x4000:
                rot=reader.i16()/1000.; m=[math.cos(rot),math.sin(rot),-math.sin(rot),math.cos(rot)]
            else: m=[1.,0.,0.,1.]
            coord=reader.i32 if word&0x0800 else reader.i16
            c['transform']=m+[coord()/20.,coord()/20.]
            if word&0x8000: c['source_rectangle']=[reader.i16()/20. for _ in range(4)]
            if word&0x2000: c['color']=[v/255. for v in reader.read(4)]
            if word&0x0400: c['sprite_frame_number']=reader.i16()
            f['change'].append(c)
    if flag&8: f['label']=reader.str()
    if flag&16: f['stop']=True
    if flag&32:
        for _ in range(reader.count()): f['command'].append([reader.str(),reader.str()])
    return f

def sprite(r):
 name=r.str();reserved=r.str();fps=r.i32()/65536.;num=r.u16();start=r.u16();end=r.u16()
 if not 1<=num<=10000 or fps>200 or start>num or end>num:raise ValueError(f'Bad sprite header at {r.p:x}: {name=} {fps=} {num=} {start=} {end=} reserved={reserved!r}')
 frames=[]
 for k in range(num):
  try:frames.append(frame(r))
  except Exception as e:raise ValueError(f'sprite {name} frame {k}/{num} at 0x{r.p:x}: {e}') from e
 return {'name':name,'frame_rate':fps,'work_area':[start,end],'frame':frames}

def convert(p):
 r=Reader(Path(p).read_bytes())
 assert r.read(4)==bytes.fromhex('5419f0ba')
 version=r.u32() if False else struct.unpack('<I',r.read(4))[0]
 fps=r.u8()
 position=[r.i16()/20. for _ in range(2)]
 size=[r.u16()/20. for _ in range(2)]
 count=r.u16();print('PAM version',version,'fps',fps,'stage',position,size,'images',count)
 images=[]
 for _ in range(count):
  name=r.str();w=r.u16();h=r.u16()
  a,cross_x,cross_y,d=[r.i32()/1310720. for j in range(4)]
  m=[a,cross_y,cross_x,d]
  x,y=r.i16()/20.,r.i16()/20.
  images.append({'name':name,'size':[w,h],'transform':m+[x,y]})
 n=r.u16();print('sprites',n,'at',hex(r.p))
 sprites=[]
 for i in range(n):
  sprites.append(sprite(r));print(i,sprites[-1]['name'],len(sprites[-1]['frame']),'next',hex(r.p))
 present=r.u8();print('main present',present,'at',hex(r.p))
 main=sprite(r) if present else None
 print('main',len(main['frame']) if main else None,'position',r.p,'of',len(r.a))
 if r.p != len(r.a):raise ValueError(f'unconsumed PAM bytes: {len(r.a)-r.p}')
 return {'version':version,'frame_rate':fps,'position':position,'size':size,'image':images,'sprite':sprites,'main_sprite':main}

if __name__=='__main__':
 result=convert(sys.argv[1]);Path(sys.argv[2]).write_text(json.dumps(result,ensure_ascii=False,separators=(',',':')))
