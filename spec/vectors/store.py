"""Public empty and populated snapshot fixtures for the first, unreleased SRV2MSG format.
Only the canonical layout is consumed; no Rust encoder or build output is read.
"""
from pathlib import Path
import hashlib
import struct
import sys
ROOT=Path(__file__).resolve().parents[2]
DEST=ROOT/'test-vectors'/'store-v1.tsv'
def populated(version,env):
 """SRV2MSG v1 field order; synthetic data, no Rust encoder/output."""
 def u16(n): return struct.pack('>H',n)
 def u32(n): return struct.pack('>I',n)
 def u64(n): return struct.pack('>Q',n)
 def ident(n): return bytes([n])*32
 def blob(b): return u32(len(b))+b
 def frame(kind,schema,body): return b'SRB1'+u16(1)+u16(kind)+u16(kind)+u16(schema)+u32(len(body))+body
 t=struct.pack('>4H',1,version,0x8003,1)
 content=frame(0x8012,0x8001,t+u16(0x8000)+ident(8)+u64(1)+u32(1)+u16(0x8700)+blob(b'p'+bytes(255)))
 header=t+ident(1)+u16(0x8300)+bytes([9])*48+u16(0)+ident(10)+u64(11)+u64(12)+u64(1)+ident(7)+ident(13)+u64(2000)+u16(0x8001)+u16(0x8700)
 envelope=frame(0x8106,0x8000,header+bytes([14])*1120+blob(bytes([15])*348)+bytes(48))
 envelope=envelope[:-48]+hashlib.sha384(envelope[:-48]).digest()
 result=b'SRV2MSG\0'+u16(1)+t+env+u64(17)+ident(1)+u16(0x8300)+u64(100)+u64(7)+u64(6)+u64(5)+u64(4)
 result+=u32(1)+ident(2)+ident(3)+u16(0x8000)+bytes([4])*48+u64(1000)
 result+=u32(1)+ident(5)+ident(6)+u64(1000)
 result+=u32(1)+ident(7)+ident(8)+u64(2000)+blob(content)+u32(2)+ident(16)+ident(13)+blob(envelope)
 result+=u32(1)+ident(3)+u16(0x8000)+blob(b'public history fixture')
 result+=u32(1)+u64(9)+u64(8)+u16(2)+blob(b'malformed public envelope')
 return result

def vectors():
 rows=[]
 for name,v in [('V2_DEV_2',3),('V2_DEV_2_PROTO',0x8004)]:
  env=b'sigrelay-dev-2-main-------------' if v==3 else b'sigrelay-dev-2-proto------------'
  value=b'SRV2MSG\0'+struct.pack('>H4H',1,1,v,0x8003,1)+env+bytes(8)+bytes([1])*32+struct.pack('>H',0x8300)+bytes(8+32+5*4)
  assert len(value)==152
  rows.append(name+'\t'+value.hex()+'\n')
  rows.append(name+'_populated\t'+populated(v,env).hex()+'\n')
 return ''.join(rows).encode()
if __name__=='__main__':
 value=vectors()
 if sys.argv[1:]==['--check']:raise SystemExit(0 if DEST.read_bytes()==value else 1)
 if sys.argv[1:]:raise SystemExit('usage: store.py [--check]')
 DEST.write_bytes(value)
