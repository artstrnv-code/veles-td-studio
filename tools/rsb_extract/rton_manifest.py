"""Decode the RTON v1 resource-manifest subset (not a general RTON codec)."""
import struct
class Rton:
 def __init__(self,a):self.a=a;self.p=8;self.s=[];self.u=[]
 def b(self):v=self.a[self.p];self.p+=1;return v
 def v(self):
  n=0;s=0
  while True:
   a=self.b();n|=(a&127)<<s;s+=7
   if a<128:return n
 def raw(self,n):a=self.a[self.p:self.p+n];self.p+=n;return a
 def string(self):return self.raw(self.v()).decode('utf8')
 def obj(self):
  d={}
  while True:
   t=self.b()
   if t==255:return d
   k=self.val(t);d[k]=self.val(self.b())
 def val(self,t):
  if t==0:return False
  if t==1:return True
  if t==0x84:return None
  # Named and numeric runtime IDs found in the original property sheets.
  if t==0x83:
   kind=self.b()
   if kind==0:return 'RTID(0)'
   if kind==3:
    self.v();namespace=self.string();self.v();name=self.string()
    return f'RTID({name}@{namespace})'
   if kind==2:
    self.v();namespace=self.string();a=self.v();b=self.v();c=self.raw(4).hex()
    return f'RTID({a}.{b}.{c}@{namespace})'
   raise ValueError(('unsupported RTID kind',kind,self.p))
  if t==0x85:return self.obj()
  if t==0x86:
   assert self.b()==0xfd
   a=[self.val(self.b()) for _ in range(self.v())];assert self.b()==0xfe;return a
  if t==0x90:
   s=self.string();self.s.append(s);return s
  if t==0x91:return self.s[self.v()]
  if t==0x92:
   self.v();s=self.string();self.u.append(s);return s
  if t==0x93:return self.u[self.v()]
  if t==0x81:return self.string()
  if t==0x82:self.v();return self.string()
  if t in (0x24,0x44):return self.v()
  if t in (0x25,0x45):v=self.v();return (v>>1)^-(v&1)
  if t in (0x09,0x0b,0x11,0x13,0x21,0x23,0x27,0x41,0x43,0x47):return 0
  fmt={0x08:'b',0x0a:'B',0x10:'h',0x12:'H',0x20:'i',0x22:'f',0x26:'I',0x40:'q',0x42:'d',0x46:'Q'}.get(t)
  if fmt:return struct.unpack('<'+fmt,self.raw(struct.calcsize(fmt)))[0]
  raise ValueError((hex(t),self.p,repr(self.a[self.p-40:self.p+40]),self.s[-10:]))
if __name__ == '__main__':
 import argparse,json
 from pathlib import Path
 parser=argparse.ArgumentParser(description='Decode the resource manifest RTON v1 subset used by this archive.')
 parser.add_argument('source',type=Path)
 parser.add_argument('output',type=Path)
 args=parser.parse_args()
 raw=args.source.read_bytes()
 if raw[:8]!=b'RTON\x01\x00\x00\x00':raise ValueError('Expected RTON v1')
 reader=Rton(raw);data=reader.obj()
 if raw[reader.p:reader.p+4]!=b'DONE':raise ValueError('Missing RTON terminator')
 args.output.write_text(json.dumps(data,ensure_ascii=False,separators=(',',':')),encoding='utf-8')
